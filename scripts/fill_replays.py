"""Record the replies a recorded case's replay lacks, without replacing any it holds.

Usage: python3 scripts/fill_replays.py [--replace | --expect] BINARY CASE.yaml...

For a case recorded from public sources, each `run` step runs live with --record into an empty
folder, with a fresh cache, and every reply file the case's replay folder lacks is kept. For a
synthetic case, nothing is recorded: each step replays its folder with --observe and the requests
no reply answers are printed, for a person to write. Kept files go to stdout as one base64
tar.gz between BEGIN and END lines, paths relative to tests/replies, so the branch that asked
can unpack them: base64 -d | tar xz -C tests/replies. Only public, keyless sources are reached.

With --replace, a recorded live case is recorded whole, as the case runner runs it: one home with
the case's configuration and one cache for all its steps, every reply kept, so the branch
replaces the case's replay folder rather than mixing two days' replies. Each expected value the
live reply no longer holds is printed as `differs POINTER expected -> actual`.

With --expect, nothing is recorded: each case replays its folder as the case runner does, and
each expected value the reply no longer holds is printed whole, one JSON line per value after
`DIFF `, for a person to review before the case takes it.
"""
import base64
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait

ROOT = Path(__file__).resolve().parents[1]
REPLIES = ROOT / 'tests' / 'replies'
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')


def environment(home):
    env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
    env['HOME'] = str(home)
    env['XDG_CACHE_HOME'] = str(home / 'cache')
    env['XDG_CONFIG_HOME'] = str(home / 'config')
    return env


# Replies these sources' terms keep out of the repository are never kept.
UNKEPT = ('semantic-scholar', 'clinpgx')


def load(path):
    text = Path(path).read_text()
    try:
        return json.loads(text)
    except ValueError:
        import yaml
        return yaml.safe_load(text)


def live(case):
    check = str(case.get('live_check') or '').lower()
    return 'synthetic' not in check or 'recorded live' in check


def record(binary, replay, steps, work, kept):
    for at, args in enumerate(steps):
        folder = work / f'record-{at}'
        home = work / f'home-{at}'
        home.mkdir()
        done = subprocess.run([binary, '--record', str(folder), *args], capture_output=True,
                              env=environment(home), timeout=machine_wait(600))
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        for path in sorted(folder.rglob('*.json')) if folder.is_dir() else ():
            relative = path.relative_to(folder)
            target = replay / relative
            if target.exists() or (str(replay), relative) in kept or relative.parts[0] in UNKEPT:
                continue
            kept[(str(replay), relative)] = (replay.relative_to(REPLIES) / relative, path)
            url = json.loads(path.read_text()).get('url', '')
            print(f'   kept {relative.parts[0]} {url[:300]}', flush=True)


def pointer(value, path):
    """The values at a case pointer, `*` standing for every item of a list."""
    parts = [part.replace('~1', '/').replace('~0', '~') for part in path.split('/')[1:]]
    def walk(node, rest):
        if not rest:
            return node
        head, *tail = rest
        if head == '*':
            return [walk(item, tail) for item in node] if isinstance(node, list) else None
        if isinstance(node, list):
            return walk(node[int(head)], tail) if head.isdigit() and int(head) < len(node) else None
        return walk(node.get(head), tail) if isinstance(node, dict) else None
    return walk(value, parts)


def home_for(case, work):
    home = work / 'home'
    (home / 'config' / 'biomcp').mkdir(parents=True)
    config = dict(case.get('config') or {})
    config.setdefault('source_data_max_age_days', 1_000_000)
    # A slow provider can be given more time to record; a replay answers at once either way.
    config.update(json.loads(os.environ.get('FILL_REPLAYS_CONFIG') or '{}'))
    (home / 'config' / 'biomcp' / 'config.json').write_text(json.dumps(config))
    return home


def differences(step, reply, size=None):
    if size is not None and step.get('max_bytes') is not None and size > step['max_bytes']:
        yield 'max_bytes', step['max_bytes'], size
    for key, expected in (step.get('expect') or {}).items():
        if not key.startswith('/') or reply is None:
            continue
        actual = pointer(reply, key)
        if isinstance(expected, dict) and 'equals' in expected:
            expected = expected['equals']
        if not isinstance(expected, dict) and actual != expected:
            yield key, expected, actual


def summary(reply):
    """What a person checks before a case takes a new value: status, totals, sources and names."""
    sources = reply.get('sources') or []
    return {
        'status': reply.get('status'),
        'total': pointer(reply, '/page/total'),
        'local_error': reply.get('local_error'),
        'sources': [[s.get('source'), s.get('state'), s.get('reason'), s.get('count')] for s in sources],
        'names': [n.get('names') for s in sources for n in s.get('notices') or []
                  if n.get('kind') == 'drug-name-search'],
        'messages': [n.get('message') for s in sources for n in s.get('notices') or []
                     if n.get('kind') == 'drug-name-search'],
        'other_notices': [n.get('message') for s in sources for n in s.get('notices') or []
                          if n.get('kind') != 'drug-name-search'],
        'items': [{k: item.get(k) for k in ('id', 'version', 'currency_notice') if k in item}
                  for item in (pointer(reply, '/result/items') or [])][:10],
    }


def expect(binary, name, replay, case, work):
    home = home_for(case, work)
    copy = work / 'replay'
    shutil.copytree(replay, copy)
    for at, step in enumerate(case.get('steps', [])):
        if not step.get('run'):
            continue
        args = [str(arg) for arg in step['run']]
        done = subprocess.run([binary, '--replay', str(copy), '--case-cache', str(home / 'case-cache'),
                               *args], capture_output=True, env=environment(home), timeout=machine_wait(600))
        try:
            reply = json.loads(done.stdout)
        except ValueError:
            reply = None
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        if reply is None:
            print(f'   stderr {done.stderr.decode()[:300]}')
        else:
            print('   reply ' + json.dumps(summary(reply))[:3000], flush=True)
        for key, expected, actual in differences(step, reply, len(done.stdout)):
            print('DIFF ' + json.dumps({'case': name, 'step': at, 'pointer': key,
                                        'expected': expected, 'actual': actual}), flush=True)


def rerecord(binary, replay, case, work, kept):
    home = home_for(case, work)
    seen = set()
    for at, step in enumerate(case.get('steps', [])):
        if not step.get('run'):
            continue
        args = [str(arg) for arg in step['run']]
        # A provider slow on a request it has not seen, as Europe PMC was on a new name group,
        # is asked once more; the try that answered is the one kept.
        for attempt in range(2):
            folder = work / f'record-{at}-{attempt}'
            done = subprocess.run([binary, '--record', str(folder), *args],
                                  capture_output=True, env=environment(home), timeout=machine_wait(600))
            try:
                reply = json.loads(done.stdout)
            except ValueError:
                reply = None
            timed_out = reply is not None and any(
                source.get('reason') == 'deadline-exceeded' for source in reply.get('sources') or [])
            if not timed_out:
                break
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        if reply is not None and done.returncode != 0:
            print('   reply ' + json.dumps(summary(reply))[:3000], flush=True)
        for key, expected, actual in differences(step, reply):
            print(f'   differs {key} {json.dumps(expected)[:400]} -> {json.dumps(actual)[:400]}')
        # The answering try first; an earlier try's replies stand for what the cache then served.
        for tried in sorted(work.glob(f'record-{at}-*'), reverse=True):
            for path in sorted(tried.rglob('*.json')):
                relative = path.relative_to(tried)
                if relative in seen or relative.parts[0] in UNKEPT:
                    continue
                seen.add(relative)
                kept[(str(replay), relative)] = (replay.relative_to(REPLIES) / relative, path)
    print(f'   replace {replay.relative_to(REPLIES)} {len(seen)} replies', flush=True)


def observe(binary, replay, steps, work):
    copy = work / 'replay'
    shutil.copytree(replay, copy)
    for at, args in enumerate(steps):
        home = work / f'home-{at}'
        home.mkdir()
        log = work / f'observe-{at}.jsonl'
        done = subprocess.run([binary, '--replay', str(copy), '--observe', str(log), *args],
                              capture_output=True, env=environment(home), timeout=machine_wait(600))
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        for line in log.read_text().splitlines() if log.exists() else ():
            item = json.loads(line)
            if item.get('status') is None and not item.get('cached'):
                print(f'   miss {item.get("source")} {item.get("url")}', flush=True)


def main():
    mode = sys.argv[1] if sys.argv[1:2] in (['--replace'], ['--expect']) else None
    binary, *cases = sys.argv[2:] if mode else sys.argv[1:]
    replace = mode == '--replace'
    kept = {}
    with tempfile.TemporaryDirectory() as scratch:
        for number, name in enumerate(cases):
            case = load(name)
            replay = REPLIES / case['replay']
            steps = [[str(arg) for arg in step['run']] for step in case.get('steps', []) if step.get('run')]
            work = Path(scratch) / str(number)
            work.mkdir()
            print(f'# {name} {"live" if live(case) else "synthetic"} {case["replay"]}', flush=True)
            if mode == '--expect':
                expect(binary, name, replay, case, work)
            elif live(case) and replace:
                rerecord(binary, replay, case, work, kept)
            elif live(case):
                record(binary, replay, steps, work, kept)
            else:
                observe(binary, replay, steps, work)
        archive = io.BytesIO()
        with tarfile.open(fileobj=archive, mode='w:gz') as tar:
            for relative, path in kept.values():
                tar.add(path, arcname=str(relative))
        print('BEGIN replies')
        print(base64.b64encode(archive.getvalue()).decode())
        print('END replies')


if __name__ == '__main__':
    main()
