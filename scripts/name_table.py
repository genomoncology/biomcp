"""ask PROGRAM RUN [--like OLD_RUN] [--only NAME_OR_PLACE] with the fixed names.
table RUN [--trials] reports counts. compare OLD NEW [--only NAME_OR_PLACE] returns
0 for agreement, 1 for any change or 2 for unanswered questions. Repeat --only to select
names and places. Keep runs outside the repository. Resume by repeating ask.
--like reuses stored HTTP replies and source counts. Missing downloads still go live.
"""
import argparse
from collections import Counter
from datetime import datetime, timezone
from difflib import SequenceMatcher
import fcntl
import hashlib
import json
from os import environ
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.parse

import name_table_counts as counts
from name_table_counts import PAUSE, ROOT, TRIES, norm, save, squeezed

NAMES = json.loads((ROOT / 'scripts/name_table_names.json').read_text())
PASSED = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY', 'no_proxy', 'NO_PROXY')
STORED = ('ddinter', 'hgnc', 'fda-cdx', 'who-pq', 'ema')
# Reasons that a second try doesn't change: the program or the source refuses the question itself.
LASTING = {'rejected', 'unsupported', 'no-key'}


def refuse(why):
    print(why, file=sys.stderr)
    sys.exit(2)


def total(reply):
    result = reply.get('result') or {}
    page = reply.get('page') or result.get('page') or {}
    if 'references' in result:
        return page['total'] + len(result['references'])
    return page.get('total', 0 if reply['status'] == 'absent' else None)


def interactions(reply):
    data = ((reply.get('result') or {}).get('interactions') or {}).get('data') or {}
    return data.get('total', 0 if reply['status'] == 'absent' else None)


def first(reply):
    return [item.get('hgnc_id') or item['concept']['id'] for item in (reply.get('result') or {}).get('items', [])[:1]]


def opened(reply):
    """The gene that opened, or the genes that the reply offers when the name fits several."""
    answers = (item.get('answer') or {} for item in (reply.get('result') or {}).get('items', []))
    return sorted(g['hgnc_id'] for a in answers for g in [a.get('gene') or {}, *a.get('candidates', [])] if g.get('hgnc_id'))


def alleles(reply):
    return len((reply.get('result') or {}).get('candidates', []))


def populations(reply):
    return sum(c['sections']['population']['state'] == 'data' for c in (reply.get('result') or {}).get('candidates', []))


def assertions(reply):
    records = (a['record'] for c in (reply.get('result') or {}).get('candidates', [])
               for a in c['sections']['clinvar'].get('data', {}).get('assertions', []))
    return sorted({f'clinvar:{int(r[3:].split(".")[0])}' for r in records if r.startswith('VCV')})


def trials(reply):
    return sorted(i['nct_id'] for i in reply['result']['items']) if reply.get('result') else 0


# Place → groups, command, program total, source count
PLACES = {
    'faers': (('drug',), ['search', 'adverse-event', '--drug', '{}', '--limit', '1'], total, counts.openfda('faers')),
    **{source: (('drug',), ['search', 'drug', '{}', '--source', source, '--limit', '50'], total, counter)
       for source, counter in [
           *((s, counts.openfda(s)) for s in counts.OPENFDA_FIELDS if s != 'faers'),
           ('ema', counts.ema), ('who-pq', counts.who_pq), ('who-eml', counts.who_eml),
           ('purple-book', counts.purple_book), ('fda-safety-signals', counts.safety_signals),
           ('chembl', counts.chembl), ('opentargets', counts.opentargets), ('mychem', counts.mychem), ('civic', counts.civic)]},
    'ddinter': (('drug',), ['get', 'drug', '{}', 'interactions'], interactions, counts.ddinter),
    'fda-cdx': (('drug',), ['search', 'diagnostic', '--source', 'fda-cdx', '--name', '{}', '--limit', '50'],
                total, counts.companion),
    'fda-cdx marker': (('gene', 'marker'),
                       ['search', 'diagnostic', '--source', 'fda-cdx', '--biomarker', '{}', '--limit', '50'],
                       total, counts.companion),
    'trials': (('drug',), ['search', 'trial', '--intervention', '{}', '--limit', '100'], trials,
               counts.registry('query.intr')),
    'trials condition': (('disease',), ['search', 'trial', '--condition', '{}', '--limit', '10'], total,
                         counts.registry('query.cond')),
    'pubmed': (('drug',), ['search', 'article', '--drug', '{}', '--limit', '10'], total, counts.pubmed),
    'pubmed gene': (('gene',), ['search', 'article', '--gene', '{}', '--limit', '10'], total, counts.pubmed),
    'pubmed disease': (('disease',), ['search', 'article', '--disease', '{}', '--limit', '10'], total, counts.pubmed),
    'clinvar': (('variant',), ['get', 'variant', '{}', 'clinvar', '--clinvar-kind', 'vcv'], assertions, counts.clinvar),
    'clinvar gene': (('gene',), ['search', 'variant', '--gene', '{}', '--source', 'clinvar'], total, counts.clinvar),
    'gnomad': (('variant',), ['get', 'variant', '{}', 'population'], populations, None),
    'myvariant': (('variant',), ['get', 'variant', '{}'], alleles, counts.myvariant),
    'mondo': (('disease',), ['search', 'disease', '{}'], first, counts.ols),
    'hgnc search': (('gene',), ['search', 'gene', '{}'], first, counts.hgnc),
    'hgnc': (('gene',), ['get', 'gene', '{}'], opened, counts.hgnc),
}


def questions(only=()):
    found = [(p, {'group': g, **a}) for p, (groups, *_) in PLACES.items() for g in groups for a in NAMES[g]]
    if unknown := set(only) - set(PLACES) - {a['name'] for _, a in found}:
        refuse(f'not a name or a place of the table: {sorted(unknown)}')
    names, places = set(only) - set(PLACES), set(only) & set(PLACES)
    selected = [(p, a) for p, a in found if (not names or a['name'] in names) and (not places or p in places)]
    return selected or refuse('no matching questions')


def path_of(run, place, asked):
    return run / 'answers' / place / (urllib.parse.quote(asked['name'], safe=' ') + '.json')


def call(program, run, args, capture=None):
    """Keep raw exchanges for sync, deadline-limited checks and uncached empty replies."""
    env = {k: environ[k] for k in PASSED if k in environ} | {'HOME': str(run / 'home')}
    for attempt in range(TRIES):
        with tempfile.TemporaryDirectory(dir=run) as folder:
            requests, raw = Path(folder) / 'requests.jsonl', Path(folder) / 'raw'
            flags = [] if not capture else ['--replay', capture] if capture.exists() else ['--record', raw]
            # Empty openFDA searches otherwise read a date from a different cached response, outside the recording.
            if '--record' in flags and args[0] != 'sync':
                env['HOME'] = folder
            done = subprocess.run([program, '--observe', requests, *flags, *args], env=env, capture_output=True, timeout=900)
            sent = sum(not json.loads(line)['cached'] for line in requests.read_text().splitlines()) if requests.exists() else 0
            if sent:
                time.sleep(PAUSE)
            try:
                reply = json.loads(done.stdout)
            except ValueError:
                reply = {'status': 'no JSON'}
            ours = {'args': args, 'exit': done.returncode, 'requests': sent, 'reply': reply}
            if not unanswered({'ours': ours}):
                if raw.exists():
                    capture.parent.mkdir(parents=True, exist_ok=True)
                    raw.replace(capture)
                return ours
            if attempt + 1 == TRIES or reply['status'] == 'no JSON':
                return ours
            time.sleep(5)


def answer(program, run, place, asked, with_counts, old=None):
    _, args, _, count = PLACES[place]
    path = path_of(run, place, asked)
    kept = json.loads(path.read_text()) if path.exists() else {}
    if 'ours' not in kept or unanswered(kept):
        args = [a.replace('{}', asked['name']) for a in args]
        # DailyMed checks run against a deadline. Empty FAERS replies have no reusable body in SQLite.
        capture = run / 'files' / place / path.stem
        saved = capture.exists() or place == 'openfda-label'
        ours = call(program, run, args, capture if saved else None)
        if not saved and place == 'faers' and total(ours['reply']) == 0:
            ours = call(program, run, args, capture)
        kept = {'ours': ours}
        page = kept['ours']['reply']
        while place == 'trials' and (more := next((n for n in page.get('next', []) if n['kind'] == 'page'), None)):
            page = call(program, run, more['args'])['reply']
            kept.setdefault('pages', []).append(page)
            if page['status'] != 'complete':
                break
            kept['ours']['reply']['result']['items'].extend(page['result'].pop('items'))
    if with_counts and count and ('count' not in kept or 'count_error' in kept):
        try:
            prior = path_of(old, place, asked) if old else None
            if prior and prior.exists() and count not in counts.FILE_COUNTS:
                source = json.loads(prior.read_text())
                kept.update({k: source[k] for k in ('count', 'with_code') if k in source})
            if 'count' not in kept:
                kept['count'] = count(asked, run)
                if count not in counts.FILE_COUNTS:
                    time.sleep(PAUSE)
            if place == 'trials' and asked.get('code'):
                if 'with_code' not in kept:
                    kept['with_code'] = count({**asked, 'name': f'{asked["name"]} OR {asked["code"]}'}, run)
                    time.sleep(PAUSE)
                if asked.get('trials') and not unanswered(kept):
                    extra = sorted(set(says(place, kept) or []) - set(kept['count']))
                    kept['roles'] = roles(run, asked, kept['ours']['reply'], extra)
                    if set(kept['roles']) != set(extra):
                        raise ValueError('registry omitted extra trials')
            kept.pop('count_error', None)
        except (OSError, ValueError, KeyError) as error:
            kept['count_error'] = f'{type(error).__name__}: {error}'[:200]
    path.parent.mkdir(parents=True, exist_ok=True)
    save(path, json.dumps(kept, ensure_ascii=False))
    return unanswered(kept) or kept.get('count_error')


def roles(run, asked, reply, extra):
    """What the drug does in each trial that only we found, from the registry's own arms."""
    names = {squeezed(n) for n in [asked['name'], asked['code'], *searched(reply)]}
    names = {n for n in names if len(n) > 4 or n in ('tdxd',)}

    def hit(text):
        return any(n in squeezed(text) for n in names)
    found = {}
    for start in range(0, len(extra), 50):
        ids = ','.join(extra[start:start + 50])
        query = urllib.parse.urlencode({'pageSize': 50, 'filter.ids': ids,
                                        'fields': 'NCTId,BriefTitle,StudyType,ArmsInterventionsModule'})
        file = hashlib.sha256(ids.encode()).hexdigest() + '.json'
        reply = json.loads(counts.published(run, file, 'https://clinicaltrials.gov/api/v2/studies?' + query))
        for study in reply['studies']:
            parts = study['protocolSection']
            arms = parts.get('armsInterventionsModule', {})
            groups = arms.get('armGroups', [])
            mine = [i['name'] for i in arms.get('interventions', [])
                    if hit(i['name'] + ' ' + ' '.join(i.get('otherNames', [])))]
            kinds = {a.get('type') for a in groups if hit(a.get('label', ''))
                     or any(norm(m) in norm(i) for m in mine for i in a.get('interventionNames', []))}
            if parts.get('designModule', {}).get('studyType') != 'INTERVENTIONAL':
                role = 'observational'
            elif kinds or mine:
                role = 'tested' if 'EXPERIMENTAL' in kinds else 'in another arm'
            else:  # an arm's text can also say that the patients took the drug before
                role = "named in an arm's text" if any(hit(a.get('description', '')) for a in groups) else 'only mentioned'
            found[parts['identificationModule']['nctId']] = [role, parts['identificationModule']['briefTitle']]
        time.sleep(PAUSE)
    return found


def searched(reply):
    """Every name that the reply says it searched."""
    return [n for s in reply.get('sources', []) for notice in s.get('notices', [])
            if notice.get('kind') == 'drug-name-search' for n in notice.get('names', [])]


def unanswered(kept):
    """Why our program gave no answer or only a part, for a passing reason, or None."""
    reply = kept['ours']['reply']
    for page in kept.get('pages', []):
        if page['status'] != 'complete':
            return ', '.join(s['reason'] for s in page.get('sources', []) if 'reason' in s) or page['status']
    if reply['status'] == 'no JSON':
        return 'no JSON'
    lost = {s.get('reason') for s in reply.get('sources', []) if s.get('state') in ('failed', 'skipped')} - LASTING
    lost |= {'a lookup did not finish' for s in reply.get('sources', []) for n in s.get('notices', [])
             if re.search('did not finish|lookup unfinished', n.get('message', ''))}
    return ', '.join(sorted(map(str, lost))) or None


def says(place, kept):
    """What our reply answers; None when it gives no total or refuses the question."""
    reply = kept['ours']['reply']
    return None if unanswered(kept) or reply['status'] in ('failed', 'usage') else PLACES[place][2](reply)


def seed(old, run):
    """Sync initializes the new schema. Only reply holds HTTP responses, never copy indexes or query stores."""
    cache = Path('home/.cache/biomcp')
    prior, = (old / cache).glob('*.sqlite')
    # --case-cache contains only the indexes just built by this program.
    case = run / 'case/replay.sqlite'
    if case.exists():
        (run / cache).mkdir(parents=True, exist_ok=True)
        case.replace(run / cache / prior.name)
    db, = (run / cache).glob('*.sqlite')
    with sqlite3.connect(db, uri=True) as conn:
        conn.execute('ATTACH ? AS prior', (prior.as_uri() + '?mode=ro&immutable=1',))
        conn.execute('INSERT OR IGNORE INTO reply SELECT * FROM prior.reply')
    if (old / 'files').exists():
        shutil.copytree(old / 'files', run / 'files', dirs_exist_ok=True)


def ask(options):
    run, program = Path(options.run).resolve(), str(Path(options.program).absolute())
    if run.is_relative_to(ROOT):
        refuse('keep a run outside the repository')
    todo = questions(options.only)
    version = subprocess.run([program, '--version'], capture_output=True, text=True, check=True).stdout.strip()
    program_is = {'version': version, 'sha256': hashlib.sha256(Path(program).read_bytes()).hexdigest()}
    run.mkdir(parents=True, exist_ok=True)
    with open(run / 'lock', 'w') as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            refuse('another ask is writing to this run')
        about = run / 'run.json'
        meta = json.loads(about.read_text()) if about.exists() else {
            'program': program_is, 'started': datetime.now(timezone.utc).isoformat(),
            'like': str(Path(options.like).resolve()) if options.like else None, 'questions': []}
        if meta['program'] != program_is:
            refuse('this run belongs to another program')
        old = Path(meta['like']).resolve() if meta['like'] else None
        meta['questions'] = sorted(set(map(tuple, meta['questions'])) | {(p, a['name']) for p, a in todo})
        save(about, json.dumps(meta))
        started = time.monotonic()
        synced = run / 'home' / 'synced'
        if not synced.exists():
            synced.parent.mkdir(exist_ok=True)
            downloads = run / 'downloads'
            replay = old and (old / 'downloads').exists()
            if replay:
                shutil.copytree(old / 'downloads', downloads, dirs_exist_ok=True)
            for source in STORED:
                path = downloads / source
                if not replay and path.exists():
                    continue
                flags = ['--case-cache', str(run / 'case')] if replay else []
                done = call(program, run, [*flags, 'sync', source], path)
                if done['exit']:
                    refuse(f'{source} sync failed: {done["reply"]["status"]}')
            if old:
                seed(old, run)
            synced.touch()
        lost = 0
        for place, asked in todo:
            if reason := answer(program, run, place, asked, not options.no_counts, old):
                print(f'  {place}: {asked["name"]}: {reason}')
                lost += 1
        print(f'{len(todo)} questions, {lost} not answered, {time.monotonic() - started:.0f} s: {run}')
        return 2 if lost else 0


def load(run):
    run = Path(run)
    if not (run / 'run.json').exists():
        refuse(f'no run in {run}')
    meta = json.loads((run / 'run.json').read_text())
    kept = {}
    for place, asked in questions():
        path = path_of(run, place, asked)
        if path.exists() and 'ours' in (one := json.loads(path.read_text())):
            kept[place, asked['name']] = (asked, one)
    return set(map(tuple, meta.get('questions', kept))), kept, meta


def short(value):
    if value is None:
        return 'none'
    if isinstance(value, list):
        return ', '.join(value) if 0 < len(value) <= 2 else str(len(value))
    return f'{value:,}'


def content(one):
    reply = one['ours']['reply']
    # A fresh article pool assigns its own handle and clock times. Keep size and all commands.
    pool = (reply.get('page') or {}).get('pool')
    if pool:
        for command in reply.get('next', []):
            args = command.get('args', [])
            if args[-2:] == ['--pool', pool['id']]:
                args[-1] = None
        for key in {'created', 'expires', 'id'} & pool.keys():
            pool[key] = None
    return {k: one[k] for k in ('count', 'with_code', 'pages', 'roles') if k in one} | {'reply': reply}


def identity(row):
    # Alignment only. Even when keys agree, compare every field of every occurrence.
    if isinstance(row, dict):
        for k in ('nct_id', 'id', 'bla', 'pmid', 'hgnc_id', 'record', 'recall_number', 'partner', 'identity', 'key', 'source'):
            if k in row:
                v = row[k]
                return str(v.get('id', v) if isinstance(v, dict) else v)
    return json.dumps(row, sort_keys=True)


def changes(a, b, path=''):
    if a == b and json.dumps(a) == json.dumps(b):
        return
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(a.keys() | b.keys()):
            field = f'{path}/{k}'
            if k not in a:
                yield 2, f'{field}: {str(b[k])[:70]}'
            elif k not in b:
                yield group(field), field + ' removed'
            else:
                yield from changes(a[k], b[k], field)
    elif isinstance(a, list) and isinstance(b, list):
        left, right = ([identity(row) for row in rows] for rows in (a, b))
        for op, i, j, m, n in SequenceMatcher(None, left, right, autojunk=False).get_opcodes():
            if op == 'equal' or (op == 'replace' and j - i == n - m):
                for x, y in zip(range(i, j), range(m, n)):
                    yield from changes(a[x], b[y], f'{path}/{left[x][:45]}')
            else:
                for word, rows in [('lost', left[i:j]), ('gained', right[m:n])]:
                    if rows:
                        yield group(path), f'{path} {word}: {few([r[:70] for r in rows])}'
    else:
        yield group(path), f'{path}: {str(a)[:70]} → {str(b)[:70]}'


def group(path):
    return int(bool(re.search(r'/(notices|status|state|next|problems|incomplete|reason|currency_notice)(/|$)', path)))


def few(rows):
    return ', '.join(rows[:6]) + (f' and {len(rows) - 6} more' if len(rows) > 6 else '')


def failures(one):
    return sorted((s['source'], s['state'], s.get('reason', '')) for r in [one['ours']['reply'], *one.get('pages', [])]
                  for s in r.get('sources', []) if s['state'] in ('failed', 'skipped'))


def compare(old_run, new_run, only=()):
    left, old, _ = load(old_run)
    right, new, _ = load(new_run)
    keys = {(p, a['name']) for p, a in questions(only)} if only else left | right
    print('Only ' + ', '.join(only) if only else 'All requested questions')
    groups = [[], [], [], []]
    changed = 0
    for key in sorted(keys):
        label = f'- {key[1]}, {key[0]}'
        a, b = (run.get(key, (None, None))[1] for run in (old, new))
        why = [f'{side}: {reason}' for side, one in [('old', a), ('new', b)]
               if (reason := (unanswered(one) or one.get('count_error')) if one else 'missing')]
        if not why and failures(a) != failures(b):
            why.append(f'{failures(a)} → {failures(b)}')
        if why:
            groups[3].append(f'{label}: {"; ".join(why)}')
            continue
        details = [[], [], []]
        for i, change in changes(content(a), content(b)):
            details[i].append(change)
        changed += any(details)
        for rows, found in zip(groups, details):
            if found:
                rows.append(f'{label}: {few(found)}')
    print(f'{len(keys)} questions, {changed} answers changed, {len(groups[3])} not answered')
    for title, rows in zip(('Records or numbers changed', 'Notices, statuses or choices changed',
                            'Fields only added', 'Not answered'), groups):
        if rows:
            print(f'\n## {title}\n\n' + '\n'.join(rows))
    return 2 if groups[3] or not keys else int(bool(changed))


KINDS = ('same', 'more', 'fewer', 'not found', 'other record', 'refused', 'no count', 'no answer')


def judge(kept):
    """How our answer stands to the source's own: one of KINDS, and a word on why."""
    ours, theirs, reply = kept['says'], kept.get('count'), kept['ours']['reply']
    if error := unanswered(kept) or kept.get('count_error'):
        return 'no answer', error
    if reply['status'] in ('failed', 'usage'):
        return 'refused', 'refused'
    if theirs is None:
        return 'no count', ''
    if ours == theirs or (not ours and not theirs):
        return 'same', ''
    if isinstance(ours, list) and isinstance(theirs, list) and len(ours) == len(theirs):
        return 'other record', 'another record'
    ours, theirs = (len(v) if isinstance(v, list) else v or 0 for v in (ours, theirs))
    if not ours:
        return 'not found', '**not found**'
    if ours < theirs:
        return 'fewer', 'fewer'
    names = len(set(map(str.lower, searched(reply))))
    return 'more', f'{names} names searched' if names > 1 else 'more'


def table(run, each_trial=False):
    keys, kept, about = load(run)
    if not keys or keys - kept.keys():
        refuse(f'missing answers: {sorted(keys - kept.keys())}')
    print(f'# Which names are found\n\n{about["program"]["version"]}, asked {about["started"][:10]}. Each pair is our total '
          'and the source\'s own. Count the drug (brand and ingredient), once per record. ClinVar uses `BRAF[gene] AND V600E` and `CFTR[gene] AND F508del`.\n')
    print('| Place | Asked | ' + ' | '.join(k.capitalize() for k in KINDS) + ' |\n|' + ' --- |' * (len(KINDS) + 2))
    lines, tally = {}, {p: Counter() for p in PLACES}
    for (place, name), (asked, one) in kept.items():
        same, differ = lines.setdefault((asked['group'], name, asked['kind']), ([], []))
        one['says'] = says(place, one)
        kind, why = judge(one)
        if place in asked.get('right', {}):
            right, checked = asked['right'][place]
            why = f'{why} (hand {right}, checked against {checked}' + (')' if one.get('count') == checked else ', check by hand again)')
        tally[place][kind] += 1
        if place == 'gnomad' and kind == 'no count':
            differ.append(f'gnomad {one["says"]} retrieved, {alleles(one["ours"]["reply"]) - one["says"]} unavailable')
        elif kind == 'same':
            same.append(f'{place} {short(one["says"] or 0)} {why}'.rstrip())
        elif kind == 'no count':
            same.append(f'{place} {short(one["says"])}/–')
        elif kind in ('refused', 'no answer'):
            differ.append(f'{place}: {why}')
        else:
            differ.append(f'{place} {short(one["says"])}/{short(one["count"])} {why}')
    for place, row in tally.items():
        if row:
            print(f'| {place} | {sum(row.values())} | ' + ' | '.join(str(row[k]) for k in KINDS) + ' |')
    print('\n| Name | Kind | Same | Different: ours/theirs |\n| --- | --- | --- | --- |')
    for (_, name, kind), (same, differ) in lines.items():
        print(f'| {name} | {kind} | {", ".join(same) or "–"} | {"; ".join(differ) or "–"} |')
    drugs = [(asked, one) for (place, _), (asked, one) in kept.items()
             if place == 'trials' and asked.get('trials') and 'roles' in one and 'with_code' in one and one['says'] is not None]
    if drugs:
        print('\n## Trials of a drug by its other names\n\n| Drug | Registry, name | Registry, name or other name | Ours | '
              'Extra trials | Missing trials |\n|' + ' --- |' * 6)
    for asked, one in drugs:
        extras = set(one['says'] or []) - set(one['count'])
        one['roles'] = {i: one['roles'][i] for i in sorted(extras)}
        roles_of = Counter(r for r, _ in one['roles'].values())
        extra = ', '.join(f'{n} {r}' for r, n in roles_of.most_common())
        missing = sorted(set(one['count']) - set(one['says'] or []))
        print(f'| {asked["name"]}, {asked["code"]} | {len(one["count"])} | {len(one["with_code"])} | {len(one["says"] or [])} | '
              f'{extra or "none"} | {few(missing) or "none"} |')
    for asked, one in drugs if each_trial else []:
        print(f'\n### Extra trials: {asked["name"]}\n')
        print('\n'.join(f'- {trial}, {role}: {title}' for trial, (role, title) in sorted(one['roles'].items())) or 'None.')
    return 2 if any(row['no answer'] for row in tally.values()) else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    modes = parser.add_subparsers(dest='mode', required=True)
    for mode, fields in [('ask', ['program', 'run', '--like']), ('table', ['run']), ('compare', ['old', 'new'])]:
        command = modes.add_parser(mode)
        for field in fields:
            command.add_argument(field)
        if mode != 'table':
            command.add_argument('--only', action='append', default=[])
        if mode != 'compare':
            command.add_argument('--trials' if mode == 'table' else '--no-counts', action='store_true')
    options = parser.parse_args()
    if options.mode == 'ask':
        return ask(options)
    return table(options.run, options.trials) if options.mode == 'table' else compare(options.old, options.new, options.only)


if __name__ == '__main__':
    sys.exit(main())
