"""Record the live replies behind the label-choice cases and print them as one archive.

Usage: python3 scripts/label_choice_fixtures.py BIOMCP PLAN.json

PLAN maps a replay folder under tests/replies to {"commands": [ARGS, ...], "keep": "all",
"reference" or "fill"}. Each command runs once as `BIOMCP --record DIR ARGS` against live public
sources, with no key in its environment. "all" keeps every recorded reply, with openFDA label
name pages cut to the fields a label choice and its reply read; "reference" keeps only the
Drugs@FDA reference-drug lookups, to add to a folder whose other replies stay as they were
recorded. "fill" instead replays the command from the folder as it stands, and fetches live only
the openFDA reference-drug lookups the replay asks for and the folder lacks (and any other missing
openFDA request of a source the entry lists under "sources"), so a folder recorded before
the lookup existed gains exactly the request its own label pages lead to. A recording is keyed by
SHA-256 of "GET", a zero byte and the URL.
Each folder gets a provenance.json naming every reply it holds and the SHA-256 of its body as
received. The folders print as a base64 tar between BEGIN-FIXTURE and END-FIXTURE lines.
"""
import base64
import datetime
import urllib.error
import urllib.request
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

# The fields a name page keeps: identity, harmonized names, product data and indications.
NAME_PAGE_FIELDS = ('effective_time', 'id', 'openfda', 'set_id', 'spl_product_data_elements',
                    'version', 'indications_and_usage')
# The only host "fill" fetches from: openFDA's keyless public API.
OPENFDA = 'https://api.fda.gov/'
# The environment a recording run keeps; no source key enters it.
PASSED = ('PATH', 'TMPDIR', 'LANG', 'LC_ALL')


def name_page(url):
    return 'openfda.brand_name%3A' in url or 'openfda.generic_name%3A' in url


def reference(url):
    return 'products.reference_drug' in url


def body_hash(reply):
    body = json.dumps(reply.get('body', {}).get('value'), sort_keys=True, separators=(',', ':'))
    return hashlib.sha256(body.encode()).hexdigest()


def project(reply):
    for exchange in reply.get('exchanges', ()):
        value = (exchange.get('body') or {}).get('value')
        if isinstance(value, dict) and isinstance(value.get('results'), list):
            value['results'] = [{key: row[key] for key in NAME_PAGE_FIELDS if key in row}
                                for row in value['results']]


def record(biomcp, folder, step, scratch):
    home = os.path.join(scratch, 'home')
    os.makedirs(home, exist_ok=True)
    target = os.path.join(scratch, 'runs', folder.replace('/', '_'), str(step[0]))
    os.makedirs(target)
    env = {key: os.environ[key] for key in PASSED if key in os.environ}
    env['HOME'] = home
    done = subprocess.run([biomcp, '--record', target, *step[1]], env=env, capture_output=True,
                          text=True)
    print(f'RECORDED {folder} #{step[0]} exit {done.returncode}: {" ".join(step[1])}', flush=True)
    return target


def fill(biomcp, folder, plan, out, scratch):
    """Fetch live the reference-drug lookups a replay of the folder asks for and lacks."""
    dest = os.path.join(out, folder)
    # Replay from a copy that gains each filled reply, since a lookup paged in several requests
    # asks for the next only after the one before it answers.
    source = os.path.join(scratch, 'fill', folder)
    shutil.copytree(os.path.join('tests', 'replies', folder), source)
    originals = {}
    runs = [(index, args) for index, args in enumerate(plan['commands']) for _ in range(5)]
    for attempt, (index, args) in enumerate(runs):
        observed = os.path.join(scratch, f'{folder.replace("/", "_")}-{attempt}.jsonl')
        env = {key: os.environ[key] for key in PASSED if key in os.environ}
        env['HOME'] = os.path.join(scratch, 'home')
        subprocess.run([biomcp, '--replay', source, '--case-cache',
                        os.path.join(scratch, f'cache-{folder.replace("/", "_")}-{attempt}'),
                        '--observe', observed, *args], env=env, capture_output=True)
        urls = []
        if os.path.exists(observed):
            with open(observed) as handle:
                for line in handle:
                    seen = json.loads(line)
                    url, kind = seen.get('url', ''), seen.get('source', '')
                    wanted = reference(url) or kind in plan.get('sources', ())
                    if wanted and url.startswith(OPENFDA) and (kind, url) not in urls:
                        urls.append((kind, url))
        for kind, url in urls:
            key = hashlib.sha256(b'GET\0' + url.encode()).hexdigest()
            relative = os.path.join(kind, key + '.json')
            if os.path.exists(os.path.join(source, relative)):
                continue
            try:
                with urllib.request.urlopen(url) as reply:
                    status, data, media = reply.status, reply.read(), reply.headers.get('Content-Type')
            except urllib.error.HTTPError as error:
                status, data, media = error.code, error.read(), error.headers.get('Content-Type')
            value = json.loads(data)
            recording = {'method': 'GET', 'source': kind, 'url': url, 'exchanges': [{
                'status': status, 'content_type': media, 'delay_ms': 0, 'retry_after_ms': None,
                'body': {'kind': 'json', 'value': value}}]}
            originals[relative] = {'url': url, 'status': status,
                                   'sha256': body_hash(recording['exchanges'][0])}
            for root in (dest, source):
                os.makedirs(os.path.join(root, kind), exist_ok=True)
                with open(os.path.join(root, relative), 'w') as handle:
                    json.dump(recording, handle, indent=2)
                    handle.write('\n')
            print(f'FILLED {folder} #{index}: {url}', flush=True)
    os.makedirs(dest, exist_ok=True)
    with open(os.path.join(dest, 'provenance-1422.json'), 'w') as handle:
        json.dump({'retrieved': datetime.date.today().isoformat(),
                   'originals': [dict(file=file, **facts)
                                 for file, facts in sorted(originals.items())]}, handle, indent=1)
        handle.write('\n')


def build(biomcp, folder, plan, out, scratch):
    keep = plan.get('keep', 'all')
    if keep == 'fill':
        return fill(biomcp, folder, plan, out, scratch)
    dest = os.path.join(out, folder)
    originals = {}
    for step in enumerate(plan['commands']):
        run = record(biomcp, folder, step, scratch)
        for root, _, files in os.walk(run):
            for name in sorted(files):
                if not name.endswith('.json'):
                    continue
                path = os.path.join(root, name)
                with open(path) as handle:
                    reply = json.load(handle)
                url = reply.get('url', '')
                if keep == 'reference' and not reference(url):
                    continue
                relative = os.path.relpath(path, run)
                if relative in originals:
                    continue
                exchange = (reply.get('exchanges') or [{}])[0]
                originals[relative] = {'url': url, 'sha256': body_hash(exchange),
                                       'status': exchange.get('status')}
                if reply.get('source') == 'openfda-label' and name_page(url):
                    project(reply)
                os.makedirs(os.path.dirname(os.path.join(dest, relative)), exist_ok=True)
                with open(os.path.join(dest, relative), 'w') as handle:
                    json.dump(reply, handle, indent=2)
                    handle.write('\n')
    provenance = {
        'projection': 'openFDA label name pages keep only ' + ', '.join(NAME_PAGE_FIELDS)
                      + ' of each label; every other reply, meta and request identity are the '
                        'original live reply\'s. sha256 is of the original body as canonical JSON.',
        'job': os.environ.get('PM_JOB_ID', ''),
        'retrieved': datetime.date.today().isoformat(),
        'keep': keep,
        'originals': [dict(file=file, **facts) for file, facts in sorted(originals.items())],
    }
    with open(os.path.join(dest, 'provenance-1422.json' if keep == 'reference'
                           else 'provenance.json'), 'w') as handle:
        json.dump(provenance, handle, indent=1)
        handle.write('\n')


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    biomcp, plan_path = sys.argv[1:]
    with open(plan_path) as handle:
        plan = json.load(handle)
    scratch = tempfile.mkdtemp()
    out = os.path.join(scratch, 'replies')
    try:
        for folder, entry in plan.items():
            build(biomcp, folder, entry, out, scratch)
        buffer = io.BytesIO()
        with tarfile.open(fileobj=buffer, mode='w:gz') as tar:
            tar.add(out, arcname='replies')
        print('BEGIN-FIXTURE')
        encoded = base64.b64encode(buffer.getvalue()).decode()
        for at in range(0, len(encoded), 120):
            print(encoded[at:at + 120])
        print('END-FIXTURE')
    finally:
        shutil.rmtree(scratch)


if __name__ == '__main__':
    main()
