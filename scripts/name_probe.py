"""Run biomcp commands live and print what each reply settled, one line each, for name probes.

Usage: python3 scripts/name_probe.py BINARY COMMAND...

Each COMMAND is a JSON argument list, such as '["get","drug","Plavix"]'. One `NP <json>` line
per command gives its status, wall seconds, record ID and name, page total, every drug-name
notice's names and message, and the reply's problems. With NAME_PROBE_READS=1 in the environment,
each command runs in its own empty home, so no command reads another's cached replies, and
writes its request observations, and its line adds `reads`: per source, the
requests sent over the wire, the distinct requests among them, the repeats (a request this
command already sent), the cached reads, and each repeated request's address; with
NAME_PROBE_READS=order it also lists every request in the order sent, cached ones marked. With
NAME_PROBE_CONFIG=PATH, every command reads that configuration file. Only public, keyless
sources are reached.
"""
import json
import os
import subprocess
import sys
import tempfile
import time

PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')


def summary(reply):
    result = reply.get('result') or {}
    header = result.get('header') or {}
    notices = [notice for source in reply.get('sources', [])
               for notice in source.get('notices', []) if 'names' in notice]
    return {
        'status': reply.get('status'),
        'id': header.get('id'),
        'name': header.get('name'),
        'resolution': header.get('name_resolution'),
        'total': (reply.get('page') or {}).get('total'),
        'names': [{'names': notice.get('names'), 'message': notice.get('message')}
                  for notice in notices],
        'incomplete': reply.get('incomplete'),
        'problems': [problem.get('message') or problem for problem in reply.get('problems', [])],
        'sources': [(source.get('source'), source.get('state'), source.get('reason'))
                    for source in reply.get('sources', [])],
    }


def reads(path, order=False):
    """Per source: wire requests, distinct ones, repeats of one already sent, and cached reads."""
    counts = {}
    sent = []
    try:
        lines = open(path, encoding='utf-8').read().splitlines()
    except OSError:
        return counts
    for line in lines:
        row = json.loads(line)
        if 'source' not in row:
            continue
        source = counts.setdefault(row['source'], {'wire': 0, 'cached': 0, 'sent': {}})
        sent.append(('cached ' if row.get('cached') else '') + row['source'] + ' '
                     + (row.get('url') or row.get('identity')))
        if row.get('cached'):
            source['cached'] += 1
            continue
        source['wire'] += 1
        url = row.get('url') or row.get('identity')
        source['sent'][url] = source['sent'].get(url, 0) + 1
    found = {name: {'wire': value['wire'], 'distinct': len(value['sent']),
                    'repeats': value['wire'] - len(value['sent']), 'cached': value['cached'],
                    'repeated': sorted(url for url, times in value['sent'].items() if times > 1)}
             for name, value in counts.items()}
    if order:
        found['order'] = sent
    return found


def main():
    binary, *commands = sys.argv[1:]
    with tempfile.TemporaryDirectory() as home:
        env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
        env['HOME'] = home
        config = os.environ.get('NAME_PROBE_CONFIG')
        counted = os.environ.get('NAME_PROBE_READS') in ('1', 'order')
        for number, command in enumerate(commands):
            args = json.loads(command)
            extra = ['--config', config] if config else []
            observed = os.path.join(home, f'observed-{number}.jsonl')
            if counted:
                extra += ['--observe', observed]
                env['HOME'] = os.path.join(home, f'home-{number}')
                os.mkdir(env['HOME'])
            started = time.monotonic()
            done = subprocess.run([binary, *extra, *args], env=env, capture_output=True,
                                  text=True)
            seconds = round(time.monotonic() - started, 2)
            try:
                line = summary(json.loads(done.stdout))
            except ValueError:
                line = {'stdout': done.stdout[:400], 'stderr': done.stderr[:400]}
            if counted:
                line['reads'] = reads(observed, os.environ['NAME_PROBE_READS'] == 'order')
            print('NP ' + json.dumps({'run': args, 'exit': done.returncode, 'seconds': seconds,
                                      **line}, separators=(',', ':')), flush=True)


if __name__ == '__main__':
    main()
