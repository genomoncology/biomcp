"""Ask the same MCP calls alone and then together against live sources, and print what each settled.

Usage: python3 scripts/parallel_probe.py BINARY ROUNDS CALL...

Each CALL is one typed MCP call as JSON, such as
'{"name":"drug","arguments":{"action":"search","search":{"query":"Pepaxto","source":"openfda-label"}}}'.
Each round asks every call alone, each in its own server and empty home, then all of them at once
through one server in one empty home, as an agent sends parallel calls, then all of them at once
each through its own server and home ("apart"), which tells contention inside one server from
load on the machine or the provider. One `PP <json>` line per
reply gives the round, the mode, the call, wall seconds, status, the source rows, and every
drug-name notice. A last `PP-SUMMARY` line per call lists its statuses alone and together, and
the source rows any reply listed twice. With PROBE_WIRE=1 in the environment, each server also
writes its request observations, and one `PP-WIRE` line per server gives, for each source, the
requests, the cached reads, and the summed and largest wire milliseconds, and the server's CPU
seconds, so time spent waiting on a provider can be told from time spent inside BioMCP. Only public, keyless sources are reached.
"""
import json
import os
import subprocess
import sys
import tempfile
import threading
import time

PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')


def summary(reply):
    sources = [(row.get('source'), row.get('state'), row.get('reason'))
               for row in reply.get('sources', [])]
    named = [row[0] for row in sources]
    return {
        'status': reply.get('status'),
        'total': (reply.get('page') or {}).get('total'),
        'sources': sources,
        'twice': sorted({name for name in named if named.count(name) > 1}),
        'notices': [notice.get('message') for row in reply.get('sources', [])
                    for notice in row.get('notices', []) if 'names' in notice],
        'incomplete': reply.get('incomplete'),
    }


def serve(binary, home, calls):
    """Send every call to one server at once; return (reply, seconds) per call, in call order."""
    env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
    env['HOME'] = home
    wire = os.path.join(home, 'wire.jsonl') if os.environ.get('PROBE_WIRE') == '1' else None
    command = [binary, *(['--observe', wire] if wire else []), 'serve', '--catalog', 'full']
    server = subprocess.Popen(command, env=env, text=True,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    send = lambda message: (server.stdin.write(json.dumps(message) + '\n'), server.stdin.flush())
    send({'jsonrpc': '2.0', 'id': 0, 'method': 'initialize',
          'params': {'protocolVersion': '2025-06-18', 'capabilities': {},
                     'clientInfo': {'name': 'parallel-probe', 'version': '0'}}})
    json.loads(server.stdout.readline())
    send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
    started, replies = {}, {}
    done = threading.Event()

    def read():
        for line in server.stdout:
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if message.get('id') in started:
                begun = started[message['id']]
                replies[message['id']] = (message, round(time.monotonic() - begun, 2))
                if len(replies) == len(calls):
                    break
        done.set()

    reader = threading.Thread(target=read, daemon=True)
    reader.start()
    for index, call in enumerate(calls, start=1):
        started[index] = time.monotonic()
        send({'jsonrpc': '2.0', 'id': index, 'method': 'tools/call', 'params': call})
    done.wait(300)
    server.stdin.close()
    _, status, usage = os.wait4(server.pid, 0)
    server.returncode = status
    cpu = round(usage.ru_utime + usage.ru_stime, 2)
    summary = wire_summary(wire)
    if summary is not None:
        summary['cpu_seconds'] = cpu
    return [replies.get(index, ({}, None)) for index in range(1, len(calls) + 1)], summary


def wire_summary(path):
    """Per source: requests, cached reads, summed and largest wire milliseconds."""
    if not path or not os.path.exists(path):
        return None
    sources = {}
    for line in open(path, encoding='utf-8'):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if not isinstance(row, dict) or 'source' not in row:
            continue
        entry = sources.setdefault(row['source'], {'requests': 0, 'cached': 0, 'wire_ms': 0, 'max_ms': 0})
        entry['requests'] += 1
        entry['cached'] += bool(row.get('cached'))
        entry['wire_ms'] += row.get('elapsed_ms') or 0
        entry['max_ms'] = max(entry['max_ms'], row.get('elapsed_ms') or 0)
    return sources


def parsed(message):
    result = message.get('result') or {}
    if 'structuredContent' in result:
        return result['structuredContent']
    return {'status': 'unreadable', 'raw': json.dumps(message)[:400]}


def run_batches(binary, batches, at_once):
    """Each batch through its own server and home, one after another or all at once."""
    def one(batch):
        with tempfile.TemporaryDirectory() as home:
            return serve(binary, home, batch)
    if not at_once:
        return [(only, batch, one(batch)) for only, batch in batches]
    results = [None] * len(batches)
    def run(position):
        results[position] = one(batches[position][1])
    threads = [threading.Thread(target=run, args=(position,)) for position in range(len(batches))]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    return [(only, batch, result) for (only, batch), result in zip(batches, results)]


def main():
    binary, rounds, *calls = sys.argv[1:]
    calls = [json.loads(call) for call in calls]
    seen = {index: {'alone': [], 'together': [], 'apart': [], 'twice': set()} for index in range(len(calls))}
    for round_ in range(int(rounds)):
        alone = [(index, [call]) for index, call in enumerate(calls)]
        modes = [('alone', alone, False), ('together', [(None, calls)], False), ('apart', alone, True)]
        for mode, batches, at_once in modes:
            for only, batch, (answers, wire) in run_batches(binary, batches, at_once):
                if wire is not None:
                    print('PP-WIRE ' + json.dumps({'round': round_, 'mode': mode, 'calls': len(batch),
                                                   'sources': wire}, separators=(',', ':')), flush=True)
                for offset, (message, seconds) in enumerate(answers):
                    index = only if only is not None else offset
                    line = summary(parsed(message))
                    seen[index][mode].append(line['status'])
                    seen[index]['twice'].update(line['twice'])
                    print('PP ' + json.dumps({'round': round_, 'mode': mode, 'call': calls[index]['arguments'],
                                              'seconds': seconds, **line}, separators=(',', ':')), flush=True)
    for index, call in enumerate(calls):
        row = seen[index]
        print('PP-SUMMARY ' + json.dumps({'call': call['arguments'], 'alone': row['alone'],
                                          'together': row['together'], 'apart': row['apart'],
                                          'twice': sorted(row['twice'])},
                                         separators=(',', ':')), flush=True)


if __name__ == '__main__':
    main()
