"""Replay the public and private drug table and reject increased request counts."""
import argparse
import json
import os
from pathlib import Path
import subprocess

from record_drug_names import ROOT, TABLE


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', action='store_true',
                        help='use the saved pre-refactor executable and establish counts')
    args = parser.parse_args()
    os.umask(0o077)
    baseline = ROOT / 'baseline.json'
    counts = ROOT / 'counts.json'
    env = dict(os.environ, BIOMCP_DRUG_RECORDINGS=str(ROOT))
    env.pop('BIOMCP_TEST_EXECUTABLE', None)
    if args.baseline:
        env['BIOMCP_TEST_EXECUTABLE'] = str(ROOT / 'biomcp-ec787ad5')
    elif not baseline.is_file():
        raise SystemExit('Missing baseline.json. Run with --baseline first.')
    previous = json.loads(baseline.read_text()) if baseline.exists() else []
    counts.unlink(missing_ok=True)
    result = subprocess.run(['make', 'cases', 'CASE_FILTERS=drug-name-get/resolution-table'],
                            env=env)
    if not counts.exists():
        raise SystemExit('Table did not produce request counts')
    current = json.loads(counts.read_text())
    rows = TABLE.read_text().splitlines()
    failures = []
    if len(current) != len(rows) or (previous and len(previous) != len(rows)):
        failures.append('Incomplete request counts')
    for item in current:
        line = item['line']
        requests = item['requests']
        total = sum(requests.values())
        print(line, total, json.dumps(requests, sort_keys=True), *item['run'])
        if previous:
            old = previous[line - 1]
            if old['run'] != item['run'] or old['line'] != line:
                failures.append(f'Line {line} changed command')
            for source, n in requests.items():
                limit = old['requests'].get(source, 0)
                if n > limit:
                    failures.append(f'Line {line} {source} requests increased from {limit} to {n}')
    print(len(current), 'rows,', sum(item['wrong'] for item in current), 'marked wrong')
    if failures:
        raise SystemExit('\n'.join(failures))
    if result.returncode:
        raise SystemExit(result.returncode)
    if args.baseline and not previous:
        with baseline.open('x') as report:
            json.dump(current, report, indent=2)


if __name__ == '__main__':
    main()
