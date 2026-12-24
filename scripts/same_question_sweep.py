"""Ask each question of a sweep file several ways against live sources, and fail when the answers differ.

Usage: python3 scripts/same_question_sweep.py [--release] [--pace JSON] [--record | --log LOG]
       SWEEP.json [GROUP_PREFIX...]   (flags in any order)

SWEEP.json maps a group name to a list of ways to ask one question: an argument list for the
CLI, or {"mcp": {"name": TOOL, "arguments": {...}}} for one typed MCP call ("mode": "single"
asks through the single biomcp tool instead). Each reply prints as one line, `SQ <json>`, with
the group, the way's index, the arguments, the exit code and the parsed reply, so the log can be
judged again offline with --log. Only public, keyless sources are reached: no key enters the
product's environment.

Each group is then judged and prints one `SQ-GROUP` line. A reply that is `complete` or `absent`
settles the question: a page settles it by its total, a count by its counted terms, a card by
the records it names, and `absent` by naming none. A `partial` reply that names records is
compared by them in a record group, since it still says which record it opened; its total is not
compared (1415 review: Humira opened a biosimilar under a partial reply). Such a reply also
offers its name lookup's alternatives: another way agrees with it when that way's record is one
it opened or offers, and two such replies agree only when each one's opened record is among the
other's, so one shared alternative hides no disagreement (1422). A partial reply that opens
nothing and offers records in its own next steps, as a disease's synonym does (1665), must offer
the record another way opened, or the one another way's total is for. A record is the same in
two replies when they share any of its IDs other than an rsID, which names a position shared by
several alleles (KRAS G12V and G12D share rs121913529); a record known only by rsIDs is matched
by them. A failed reply, or a partial one that names no record, states why the question was not
settled, so it is listed but not compared. A `usage` reply fails its group unless the group lists
that way under "refused" with the reason the command refuses it, and a way that should find
nothing is listed under "absent" with its reason; a listed way that answers fails too, until it
leaves the list. The group disagrees when two settled ways give different totals or
different records; a reply that offers candidates instead of one record agrees with any way it
shares a record with. A way with no readable reply, or a complete reply that names no record the
sweep can read, also fails its group. When ways differ only from one whose reply says that a
source failed or ran out of time, and agreement with other ways still links them all, the group is
unsettled, not failed; a way that agrees with none of the others opened another record, and fails
(1668). The last line names the disagreeing groups, and the exit is 1 when any group disagrees. A
group on the allow list that agrees is stale, and fails, only when every way settled; a way that
failed, was rate-limited or timed out leaves it unsettled.

Several ways run at once, each its own process, and the product paces each source only within
one process, so a provider that limits requests per address sees their sum. PACE names, for each
such provider, the commands that reach it and how many of their ways may run at once: by default
one way of an article command at a time, as one process at the product's own pace stays within
NCBI E-utilities' keyless limit. (Twenty-six PubMed groups run four at a time lost nine to eleven
of their 52 ways to the rate limit; slowing each process instead ran article searches past their
deadlines.) A way's command is its entity: the word after get or search, the first word of
another command, or the MCP tool's name; research search of plain text is an article search.
--pace JSON replaces PACE; '{}' runs every way at once. ClinVar's variant and gene reads share
NCBI's limit but stay ungated: a full nightly run drew no rate limit from them (j58248), and a way
that does draw one leaves its group unsettled, not failed.

A group that reads a local catalog names it, as "sync": ["gtr"]; before any way runs, the sweep
syncs each named catalog once, with default settings, into the home every way shares, and prints
one `SQ-SYNC` line with its exit and seconds, and for a failed sync its reason. A failed sync leaves its groups' ways failed, so
they stay unsettled (1429: without the sync, GTR's ways only offered `sync gtr`). --record gives
each group its own home and records no sync, so it skips them.

With --release, as release qualification runs it, every selected group on the allow list fails
unless its entry carries "release": {"accepted_by": WHO, "reason": WHY}.

With --record, each CLI way also records its source replies, and the folder of each group, the
union of its ways' replies, prints at the end as a base64 tar between BEGIN-FIXTURE and
END-FIXTURE lines, so the log hands back fixtures.
"""
import base64
import concurrent.futures
import contextlib
import io
import shutil
import tarfile
import json
import time
import os
import subprocess
import sys
import tempfile
import threading

from same_question_compare import judge

BUILD = ('cargo', 'build', '--locked', '-p', 'biomcp', '--bin', 'biomcp')
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')
RAW_LIMIT = 60000
WORKERS = 4
# For each provider that limits requests per address, the commands that reach it and how many of
# their ways may run at once.
PACE = {'ncbi-eutils': {'commands': ['article'], 'at_once': 1}}
VERBS = ('get', 'search')
# The entities `search ENTITY ...` names, which research search passes on as a CLI search.
ENTITIES = ('adverse-event', 'article', 'cell-line', 'diagnostic', 'disease', 'drug', 'gene',
            'pathway', 'phenotype', 'protein', 'study', 'trial', 'variant')
# What a group's ways must agree on.
RULES = ('record', 'total', 'both')
# The ways a group expects no answer from, each with its reason: refused, or finding nothing.
LISTS = ('refused', 'absent')
# The allow list of known disagreements, beside the sweep file.
KNOWN = 'same-question-known.json'


def mcp_input(call):
    messages = (
        {'jsonrpc': '2.0', 'id': 1, 'method': 'initialize',
         'params': {'protocolVersion': '2025-06-18', 'capabilities': {},
                    'clientInfo': {'name': 'sweep', 'version': '0'}}},
        {'jsonrpc': '2.0', 'method': 'notifications/initialized'},
        {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': call},
    )
    return ''.join(json.dumps(message) + '\n' for message in messages)


def mcp_reply(out):
    for line in out.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get('id') != 2:
            continue
        result = message.get('result') or {}
        if 'structuredContent' in result:
            return json.dumps(result['structuredContent'])
        texts = [part.get('text', '') for part in result.get('content', [])]
        return texts[-1] if texts else json.dumps(message)
    return out


def command_of(way):
    """The entity a way asks about: the word after get or search, the first word of another
    command, or the MCP tool's name, with _ read as -. The single tool's arguments hold a command;
    research fetch reads `get ID`, and research search reads `search QUERY` when the query starts
    with an entity and searches articles otherwise."""
    if isinstance(way, dict):
        call, arguments = way['mcp'], way['mcp'].get('arguments', {})
        if call['name'] == 'biomcp':
            way = arguments.get('args') or []
        elif call['name'] == 'fetch':
            way = ['get', *str(arguments.get('id', '')).split()]
        elif call['name'] == 'search':
            first = (str(arguments.get('query', '')).split() or [''])[0].replace('_', '-')
            return first if first in ENTITIES else 'article'
        else:
            return call['name'].replace('_', '-')
    words = [word for word in way if not word.startswith('-')]
    found = words[1] if len(words) > 1 and words[0] in VERBS else words[0] if words else ''
    return found.replace('_', '-')


def lanes(pace):
    """For each command, the gates its ways pass through, one per provider that limits it."""
    found = {}
    for provider, entry in sorted(pace.items()):
        if not (isinstance(entry, dict) and isinstance(entry.get('at_once'), int) and entry['at_once'] > 0
                and isinstance(entry.get('commands'), list)
                and all(isinstance(command, str) for command in entry['commands'])):
            raise SystemExit(f'--pace: {provider} needs "commands" (a list of words) and "at_once" (a count)')
        gate = threading.BoundedSemaphore(entry['at_once'])
        for command in entry['commands']:
            found.setdefault(command, []).append(gate)
    return found


def spread(sweep, gates):
    """The groups in an order that spreads the gated ones among the rest, so workers waiting at a
    gate do not hold up the others."""
    gated = [name for name, group in sweep.items() if any(command_of(way) in gates for way in group['ways'])]
    others = [name for name in sweep if name not in set(gated)]
    keyed = [((index + 0.5) / len(names), name) for names in (gated, others)
             for index, name in enumerate(names)]
    return [name for _, name in sorted(keyed, key=lambda pair: pair[0])]


def environment(home):
    env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
    env['HOME'] = home
    os.makedirs(home, exist_ok=True)
    return env


def sync_catalogs(binary, home, sweep):
    """Sync each catalog the groups name, once, into the shared home; return the SQ-SYNC lines."""
    lines = []
    for bundle in sorted({name for group in sweep.values() for name in group.get('sync', ())}):
        started = time.monotonic()
        done = subprocess.run([binary, 'sync', bundle], env=environment(home), capture_output=True, text=True)
        line = {'sync': bundle, 'exit': done.returncode, 'seconds': round(time.monotonic() - started, 1)}
        if done.returncode:
            line['why'] = sync_failure(done.stdout, done.stderr)
        lines.append('SQ-SYNC ' + json.dumps(line))
    return lines


def sync_failure(stdout, stderr):
    """A failed sync's reason and first notice, or the start of its output when it has none."""
    try:
        source = (json.loads(stdout).get('sources') or [{}])[0]
        notices = source.get('notices') or [{}]
        return ' '.join(str(part) for part in (source.get('reason'), notices[0].get('message')) if part)
    except (ValueError, AttributeError, TypeError, IndexError):
        return (stdout or stderr).strip()[:300]


def run_group(binary, home, name, ways, record=None, gates=None):
    lines = []
    for index, args in enumerate(ways):
        env = environment(os.path.join(home, name) if record else home)
        if isinstance(args, dict):
            command = [binary, 'serve', '--tool-mode', args.get('mode', 'typed'), '--catalog', 'full']
            given = mcp_input(args['mcp'])
        elif record:
            folder = os.path.join(record, name, str(index))
            os.makedirs(folder)
            command, given = [binary, '--record', folder, *args], None
        else:
            command, given = [binary, *args], None
        # Each command keeps its own source deadlines; the pm job bounds the whole sweep.
        with contextlib.ExitStack() as held:
            for gate in (gates or {}).get(command_of(args), ()):
                held.enter_context(gate)
            done = subprocess.run(command, env=env, capture_output=True, text=True, input=given)
        code, out = done.returncode, done.stdout
        if given is not None:
            out = mcp_reply(out)
        try:
            reply = json.loads(out)
        except ValueError:
            reply = out[:RAW_LIMIT]
        lines.append('SQ ' + json.dumps({'g': name, 'i': index, 'args': args, 'exit': code,
                                         'reply': reply}, separators=(',', ':')))
    return lines


def read_log(path):
    """The replies of each group in a saved sweep log, in way order."""
    groups = {}
    for line in open(path, encoding='utf-8'):
        if line.startswith('SQ {'):
            row = json.loads(line[3:])
            groups.setdefault(row['g'], []).append((row['i'], row['reply']))
    return {name: sorted(replies, key=lambda pair: pair[0]) for name, replies in groups.items()}


def report(sweep, groups, known, release=False):
    """Print each group's verdict and, last, the groups that fail; return the exit code.

    A group that disagrees fails unless the allow list names it with its open ticket; then it
    prints as known. A listed group that agrees fails too, so its entry leaves the list when its
    ticket lands, but only when every way settled: a way that failed, was rate-limited or timed out
    leaves the listed group unsettled, since the way that disagreed may be the one that did not
    answer. With release, a listed group fails unless its entry was accepted for release."""
    failed, listed, unsettled = [], 0, 0
    for name, group in sweep.items():
        replies = groups.get(name, [])
        if len(replies) != len(group['ways']):
            verdict, shown_ways, whole = 'disagree', f'{len(replies)} of {len(group["ways"])} ways replied', False
        else:
            refused, absent = ({int(index) for index in group.get(key, {})} for key in LISTS)
            verdict, shown_ways, whole = judge(name, group['agree'], replies, refused, absent)
        if name in known and verdict == 'agree' and not whole:
            verdict = 'unsettled'
        unsettled += verdict == 'unsettled'
        if name in known:
            listed += 1
            ticket = known[name]['ticket']
            if verdict == 'disagree':
                verdict = f'known-{ticket}'
            elif verdict == 'unsettled':
                verdict = f'unsettled-{ticket}'
            elif verdict == 'agree':
                verdict = f'stale-{ticket}'
                failed.append(name)
            if release and 'release' not in known[name] and name not in failed:
                verdict += '-unaccepted'
                failed.append(name)
        elif verdict == 'disagree':
            failed.append(name)
        print(f'SQ-GROUP {verdict} {name} ({group["agree"]}): {shown_ways}', flush=True)
    named = ': ' + ', '.join(failed) if failed else ''
    print(f'same-question sweep: {len(failed)} of {len(sweep)} groups fail, {listed} on the allow list, '
          f'{unsettled} unsettled{named}', flush=True)
    return int(bool(failed))


def load(path, prefixes):
    """The sweep's groups, and its allow list of known disagreements beside it."""
    sweep = json.load(open(path))
    for name, group in sweep.items():
        if group.get('agree') not in RULES or len(group.get('ways') or ()) < 2:
            raise SystemExit(f'{path}: {name} needs "agree" ({", ".join(RULES)}) and two or more ways')
        syncs = group.get('sync', [])
        if not (isinstance(syncs, list) and all(isinstance(bundle, str) and bundle for bundle in syncs)):
            raise SystemExit(f'{path}: {name} sync needs a list of catalog names')
        for key in LISTS:
            for index, why in group.get(key, {}).items():
                if not index.isdigit() or int(index) >= len(group['ways']) or not why:
                    raise SystemExit(f'{path}: {name} {key} {index} needs a way index and a reason')
    known_path = os.path.join(os.path.dirname(path), KNOWN)
    known = json.load(open(known_path)) if os.path.exists(known_path) else {}
    for name, entry in known.items():
        if name not in sweep or not str(entry.get('ticket', '')).isdigit() or not entry.get('why'):
            raise SystemExit(f'{known_path}: {name} needs a sweep group, a ticket number and a why')
        accepted = entry.get('release', {})
        if 'release' in entry and not (isinstance(accepted, dict) and accepted.get('accepted_by')
                                       and accepted.get('reason')):
            raise SystemExit(f'{known_path}: {name} release needs "accepted_by" and "reason"')
    sweep = {name: group for name, group in sweep.items()
             if not prefixes or any(name.startswith(prefix) for prefix in prefixes)}
    return sweep, known


def trim_hgnc(path, words):
    """Keep the HGNC set's header and the rows a group's words name, as the case fixtures do."""
    reply = json.load(open(path))
    if 'hgnc_complete_set' not in reply['url']:
        return
    for exchange in reply['exchanges']:
        lines = exchange['body']['value'].split('\n')
        header = lines[0].split('\t')
        columns = [header.index(name) for name in ('symbol', 'alias_symbol', 'prev_symbol')]
        kept = [lines[0]]
        for line in lines[1:]:
            cells = line.split('\t')
            names = {name.strip('"').lower() for column in columns if column < len(cells)
                     for name in cells[column].split('|')}
            if names & words:
                kept.append(line)
        exchange['body']['value'] = '\n'.join(kept) + '\n'
    json.dump(reply, open(path, 'w'), indent=2)


def merged(record, sweep):
    """One folder per group holding every way's recorded replies."""
    out = os.path.join(record, 'merged')
    for group in os.listdir(record):
        if group == 'merged':
            continue
        for way in os.listdir(os.path.join(record, group)):
            shutil.copytree(os.path.join(record, group, way), os.path.join(out, group),
                            dirs_exist_ok=True)
        words = {word.lower() for way in sweep[group] if isinstance(way, list)
                 for arg in way for word in arg.replace(',', ' ').split()}
        hgnc = os.path.join(out, group, 'hgnc')
        for reply in os.listdir(hgnc) if os.path.isdir(hgnc) else ():
            trim_hgnc(os.path.join(hgnc, reply), words)
    return out


def main():
    arguments = sys.argv[1:]
    release = record = False
    pace, log = PACE, None
    # The flags come first, in any order, so SWEEP_FLAGS may hold several.
    while arguments[:1] in (['--release'], ['--record'], ['--pace'], ['--log']):
        flag, arguments = arguments[0], arguments[1:]
        if flag in ('--pace', '--log') and not arguments:
            raise SystemExit(f'{flag} needs a value')
        if flag == '--release':
            release = True
        elif flag == '--record':
            record = True
        elif flag == '--log':
            log, arguments = arguments[0], arguments[1:]
        else:
            try:
                pace = json.loads(arguments[0])
            except ValueError:
                pace = None
            if not isinstance(pace, dict):
                raise SystemExit('--pace needs a JSON map, such as ' + json.dumps(PACE))
            arguments = arguments[1:]
    if record and log:
        raise SystemExit('--record and --log do not go together')
    if not arguments:
        raise SystemExit(__doc__.split('\n\n')[1])
    gates = lanes(pace)
    sweep, known = load(arguments[0], arguments[1:])
    if log:
        return report(sweep, read_log(log), known, release)
    subprocess.run(BUILD, check=True)
    binary = os.path.join(os.environ.get('CARGO_TARGET_DIR', 'target'), 'debug', 'biomcp')
    binary = os.path.abspath(binary)
    groups = {}
    with tempfile.TemporaryDirectory() as home, tempfile.TemporaryDirectory() as folder:
        target = folder if record else None
        for line in () if record else sync_catalogs(binary, home, sweep):
            print(line, flush=True)
        with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
            def ask(item):
                return run_group(binary, home, item[0], item[1]['ways'], target, gates)
            for lines in pool.map(ask, [(name, sweep[name]) for name in spread(sweep, gates)]):
                for line in lines:
                    print(line, flush=True)
                    row = json.loads(line[3:])
                    groups.setdefault(row['g'], []).append((row['i'], row['reply']))
        if record and os.listdir(folder):
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode='w:gz') as tar:
                tar.add(merged(folder, {name: group['ways'] for name, group in sweep.items()}),
                        arcname='.')
            print('BEGIN-FIXTURE')
            print(base64.b64encode(data.getvalue()).decode())
            print('END-FIXTURE')
    return report(sweep, groups, known, release)

if __name__ == '__main__':
    raise SystemExit(main())
