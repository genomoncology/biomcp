import base64, concurrent.futures, io, json, os, subprocess, sys, tarfile, tempfile, time
BIN = os.path.abspath(sys.argv[1]); SWEEP = json.load(open(sys.argv[2])); WORKERS = int(sys.argv[3]) if len(sys.argv) > 3 else 4
OUT = tempfile.mkdtemp(prefix='probe-out-'); HOME = tempfile.mkdtemp(prefix='probe-home-')
KEEP = ('PATH', 'LANG')
def mcp_input(call):
    msgs = ({'jsonrpc': '2.0', 'id': 1, 'method': 'initialize', 'params': {'protocolVersion': '2025-06-18', 'capabilities': {}, 'clientInfo': {'name': 'probe', 'version': '0'}}},
            {'jsonrpc': '2.0', 'method': 'notifications/initialized'}, {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': call})
    return ''.join(json.dumps(m) + '\n' for m in msgs)
def mcp_reply(out):
    for line in out.splitlines():
        try: m = json.loads(line)
        except ValueError: continue
        if m.get('id') != 2: continue
        r = m.get('result') or {}
        if 'structuredContent' in r: return json.dumps(r['structuredContent'])
        texts = [p.get('text', '') for p in r.get('content', [])]
        return texts[-1] if texts else json.dumps(m)
    return out
def pick(node, out, depth=0):
    if len(out) >= 8 or depth > 6: return
    if isinstance(node, dict):
        for k in ('id', 'symbol', 'hgnc_id', 'name', 'nct_id', 'pmid', 'accession', 'label', 'title', 'brand_name', 'set_id'):
            v = node.get(k)
            if isinstance(v, (str, int)) and len(out) < 8: out.append(f'{k}={str(v)[:60]}')
        for k, v in node.items():
            if isinstance(v, (dict, list)): pick(v, out, depth + 1)
    elif isinstance(node, list):
        for v in node[:4]: pick(v, out, depth + 1)
def digest(reply):
    if not isinstance(reply, dict): return 'RAW ' + str(reply)[:200].replace('\n', ' ')
    page = reply.get('page') or {}
    srcs = ','.join(f"{s.get('source') or s.get('name')}:{s.get('status') or s.get('outcome')}" for s in (reply.get('sources') or []) if isinstance(s, dict))[:260]
    probs = reply.get('problems') or reply.get('error') or ''
    probs = json.dumps(probs, separators=(',', ':'))[:260] if probs else ''
    ids = []; pick(reply.get('result'), ids)
    return f"st={reply.get('status')} page={page.get('total')}/{page.get('returned')} src=[{srcs}] prob={probs} ids={ids}"
def run_group(item):
    name, ways = item; lines = []
    for i, way in enumerate(ways):
        spec = way if isinstance(way, dict) else {'args': way}
        env = {k: os.environ[k] for k in KEEP if k in os.environ}
        env['HOME'] = tempfile.mkdtemp(prefix='probe-fresh-') if spec.get('fresh_home') else HOME
        env.update(spec.get('env') or {})
        if 'mcp' in spec: cmd, given = [BIN, 'serve', '--tool-mode', spec.get('mode', 'typed')], mcp_input(spec['mcp'])
        else: cmd, given = [BIN, *spec['args']], None
        t = time.time()
        try:
            done = subprocess.run(cmd, env=env, capture_output=True, text=True, input=given, timeout=240)
            code, out, err = done.returncode, done.stdout, done.stderr[-300:]
        except subprocess.TimeoutExpired:
            code, out, err = -9, '', 'TIMEOUT'
        if given is not None: out = mcp_reply(out)
        try: reply = json.loads(out)
        except ValueError: reply = out[:4000]
        rec = {'g': name, 'i': i, 'way': spec, 'exit': code, 'secs': round(time.time() - t, 1), 'stderr': err, 'reply': reply}
        json.dump(rec, open(os.path.join(OUT, f'{name}.{i}.json'), 'w'), separators=(',', ':'))
        shown = ' '.join(spec['args']) if 'args' in spec else 'MCP ' + json.dumps(spec['mcp'], separators=(',', ':'))
        tag = ('[down=' + ','.join(spec.get('down') or ['?']) + '] ') if spec.get('env') else ('[up] ' if spec.get('fresh_home') else '')
        lines.append(f"D {name}#{i} exit={code} {rec['secs']}s :: {tag}{shown} :: {digest(reply)}")
    return lines
with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
    for lines in pool.map(run_group, list(SWEEP.items())):
        for line in lines: print(line, flush=True)
data = io.BytesIO()
with tarfile.open(fileobj=data, mode='w:gz') as tar: tar.add(OUT, arcname='replies')
print('BEGIN-REPLIES'); enc = base64.b64encode(data.getvalue()).decode()
for k in range(0, len(enc), 4000): print(enc[k:k + 4000])
print('END-REPLIES')
