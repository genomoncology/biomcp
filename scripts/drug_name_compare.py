"""Open each drug name with two builds against live sources and print which record each opens.

Usage: python3 scripts/drug_name_compare.py BASE_REF NAMES.txt

NAMES.txt holds one drug name per line; lines starting with # are headings. The script builds
biomcp at BASE_REF in a temporary worktree and at the current checkout, runs `get drug NAME`
with both, and prints one line per name, `DN <json>`, with the record each build opened, how
the reply says it chose and how many MyChem rows it read. Names whose record differs print
again at the end as `CHANGED` lines. Only public, keyless sources are reached.
"""
import concurrent.futures
import json
import os
import shutil
import subprocess
import sys
import tempfile

BUILD = ('cargo', 'build', '--locked', '-p', 'biomcp', '--bin', 'biomcp')
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')
WORKERS = 4
TRIES = 3


def build(folder, out):
    subprocess.run(BUILD, check=True, cwd=folder)
    target = os.environ.get('CARGO_TARGET_DIR', os.path.join(folder, 'target'))
    shutil.copy(os.path.join(target, 'debug', 'biomcp'), out)
    return out


def opened(binary, home, name):
    env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
    env['HOME'] = home
    # A try whose MyChem read failed says nothing about the ranking, so it is asked again.
    for _ in range(TRIES):
        done = subprocess.run([binary, 'get', 'drug', name], env=env, capture_output=True,
                              text=True)
        try:
            reply = json.loads(done.stdout)
        except ValueError:
            return {'exit': done.returncode}
        mychem = next((source for source in reply.get('sources', [])
                       if source.get('source') == 'mychem'), {})
        if mychem.get('state') == 'ok' or reply.get('status') not in ('partial', 'failed'):
            break
    header = (reply.get('result') or {}).get('header') or {}
    resolution = header.get('name_resolution') or {}
    return {'exit': done.returncode, 'status': reply.get('status'), 'id': header.get('id'),
            'name': header.get('name'), 'total': resolution.get('total'),
            'reason': resolution.get('reason'), 'read': mychem.get('retrieved_count'),
            'mychem': mychem.get('state'),
            'bytes': len(done.stdout)}


def main():
    base_ref, names_path = sys.argv[1:]
    names = [line.strip() for line in open(names_path)
             if line.strip() and not line.startswith('#')]
    with tempfile.TemporaryDirectory() as work:
        tree = os.path.join(work, 'base')
        subprocess.run(('git', 'worktree', 'add', '--detach', tree, base_ref), check=True)
        try:
            base = build(tree, os.path.join(work, 'biomcp-base'))
        finally:
            subprocess.run(('git', 'worktree', 'remove', '--force', tree), check=True)
        head = build(os.getcwd(), os.path.join(work, 'biomcp-head'))

        def compare(name):
            # Separate homes, so neither build reads the other's cached replies.
            return name, *(opened(binary, os.path.join(work, side), name)
                           for side, binary in (('home-base', base), ('home-head', head)))

        changed = []
        with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
            for name, before, after in pool.map(compare, names):
                print('DN ' + json.dumps({'q': name, 'base': before, 'head': after},
                                         separators=(',', ':')), flush=True)
                if (before.get('id'), before.get('status')) != (after.get('id'),
                                                                after.get('status')):
                    changed.append((name, before, after))
        for name, before, after in changed:
            print('CHANGED ' + json.dumps([name, before.get('status'), before.get('id'),
                                           before.get('name'), after.get('status'),
                                           after.get('id'), after.get('name')]), flush=True)
        print(f'names {len(names)} changed {len(changed)}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
