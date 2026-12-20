"""Capture missing drug-name commands once, serially, outside the checkout."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

from name_probe import PASSED_ENVIRONMENT

BUILD = 'ec787ad5a6f337e5f0cae8709cf78a4eaf77240c'
ROOT = Path.home() / '.local/share/agent-runs/biomcp-drug-names'
TABLE = Path('crates/biomcp/tests/runner/drug_names.jsonl')


def capture(binary, args, folder, env):
    folder.mkdir()
    (folder / 'command.json').write_text(json.dumps(args))
    wire = folder / 'requests.jsonl'
    replies = folder / 'replies'
    result = subprocess.run([binary, '--record', replies, '--observe', wire, *args],
                            env=env, capture_output=True)
    (folder / 'stdout.json').write_bytes(result.stdout)
    (folder / 'stderr').write_bytes(result.stderr)
    events = [json.loads(line) for line in wire.read_text().splitlines()]
    # Link shared cache hits back to the command that recorded them. Cold
    # replay needs those exchanges even when live acquisition reused a read.
    for event in events:
        if 'source' not in event:
            continue
        relative = Path(event['source']) / (event['identity'] + '.json')
        local = replies / relative
        shared = ROOT / 'shared' / relative
        if local.exists():
            shared.parent.mkdir(exist_ok=True, parents=True)
            if shared.exists():
                shared.unlink()
            os.link(local, shared)
        elif event.get('cached') and shared.exists():
            local.parent.mkdir(exist_ok=True, parents=True)
            os.link(shared, local)
    reply = json.loads(result.stdout)
    (folder / 'exit').write_text(str(result.returncode))
    delay = max((event.get('interval_ms', 0) for event in events), default=0) / 1000
    return reply.get('status'), len(events), max(1, delay)


def local_ddinter(binary, folder, env):
    # This source serves local files. Record the sync once, then let the
    # table read the installed bundle in an isolated replay home.
    replies = folder / 'replies'
    with (folder / 'sync.json').open('xb') as output:
        subprocess.run([binary, '--record', replies, 'sync', 'ddinter'],
                       env=env, stdout=output, check=True)


def main():
    os.umask(0o077)
    binary = ROOT / 'biomcp-ec787ad5'
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    home = ROOT / 'home'
    home.mkdir(exist_ok=True)
    env = {k: os.environ[k] for k in PASSED_ENVIRONMENT if k in os.environ}
    env['HOME'] = str(home)
    readme = ROOT / 'README.md'
    if not readme.exists():
        readme.write_text(f"""# Private drug name recordings

Captured starting {datetime.datetime.now(datetime.timezone.utc).isoformat()}.
Build {BUILD}, debug CLI from the cases build with Rust 1.95.0.
Executable SHA-256 {digest}.

Run `python3 scripts/record_drug_names.py` from this checkout.
Each numbered directory matches a table line. command.json holds its argv.
The CLI uses `--record replies --observe requests.jsonl` with a shared,
initially empty home. Keep this directory private, including source replies.
""")
    if digest not in readme.read_text():
        raise SystemExit('Baseline binary changed')
    seen = {}
    for line, raw in enumerate(TABLE.read_text().splitlines(), 1):
        row = json.loads(raw)
        if 'private_recording' not in row:
            continue
        args = row['run']
        folder = ROOT / str(line)
        if tuple(args) in seen:
            if not folder.exists():
                folder.symlink_to(seen[tuple(args)], target_is_directory=True)
        seen[tuple(args)] = folder
        if 'ddinter' in args:
            folder.mkdir(exist_ok=True)
            if not (folder / 'command.json').exists():
                (folder / 'command.json').write_text(json.dumps(args))
            if not (folder / 'sync.json').exists():
                local_ddinter(binary, folder, env)
            if json.loads((folder / 'sync.json').read_text())['status'] != 'complete':
                raise SystemExit('Inspect incomplete DDInter sync')
            continue
        if (folder / 'exit').exists():
            if json.loads((folder / 'command.json').read_text()) != args:
                raise SystemExit(f'Command changed at {line}')
            continue
        if folder.exists():
            raise SystemExit(f'Inspect interrupted recording at {line}')
        status, count, delay = capture(binary, args, folder, env)
        print(line, status, count, flush=True)
        if not count or status == 'failed':
            raise SystemExit(f'Inspect source availability at {line}')
        # Each process has its own limiter. Leave a full second between them.
        time.sleep(delay)


if __name__ == '__main__':
    main()
