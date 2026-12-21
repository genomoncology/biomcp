"""Trim the whole-bundle downloads in the saved help-example replies to the rows they use.

`make help-examples-record` saves every reply the published help examples receive. Two of them
are whole bundles: the HGNC complete set (about 20 MB) and GTR's release (a 176 MiB XML file and
two tables). The examples read a handful of their rows, so this keeps each file's header and only
the rows that the examples' words, or the other saved replies, name, as the case fixtures do.
Each archived FDA label PDF is replaced, as in the label-history cases, by a small synthetic PDF
of the text BioMCP's own reader took from it (tests/replies/drug/label-history-README.md).

Usage: python3 scripts/help_examples_trim.py [FOLDER]
"""
import gzip
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, 'scripts'))
from label_history_fixtures import pdf  # noqa: E402
from same_question_sweep import trim_hgnc  # noqa: E402

EMA = 'https://www.ema.europa.eu/en/documents/report/'

FOLDER = os.path.join(ROOT, 'tests', 'replies', 'help-examples')
CATALOG = os.path.join(ROOT, 'site', 'src', 'data', 'help.json')
GTR = 'https://ftp.ncbi.nlm.nih.gov/pub/GTR/data/'
TOKEN = re.compile(r'[A-Za-z0-9][A-Za-z0-9._-]*')
ACCESSION = re.compile(r'^(gtr\d+)(\.\d+)?$')
CHUNK = 1 << 20
# Tests kept for each gene or condition a GTR example searches.
TESTS_PER_WORD = 10


def tokens(text):
    """Lower-case words, also split at dots, so GTR000006692.3 names GTR000006692."""
    found = set()
    for word in TOKEN.findall(text):
        word = word.lower()
        found.add(word)
        found.update(part for part in word.split('.') if part)
    return found


def recordings(folder):
    for directory, _, names in os.walk(folder):
        for name in sorted(names):
            if name.endswith('.json'):
                path = os.path.join(directory, name)
                with open(path) as handle:
                    yield path, json.load(handle)


def is_bundle(url):
    return 'hgnc_complete_set' in url or url.startswith(GTR)


def examples():
    """Every published example's arguments."""
    with open(CATALOG) as handle:
        catalog = json.load(handle)
    return [example for command in catalog['commands'] for example in command.get('examples') or ()]


def words_of(folder):
    """The words the examples and every saved reply other than a whole bundle carry."""
    words = set()
    for example in examples():
        words |= tokens(' '.join(example))
    for path, reply in recordings(folder):
        if is_bundle(reply['url']):
            continue
        with open(path) as handle:
            words |= tokens(handle.read())
    return words


def sidecar(path, exchange):
    body = exchange['body']
    return os.path.join(os.path.dirname(path), body['value']) if body['kind'] == 'sidecar' else None


def body_text(path, exchange):
    """The exchange's text and a writer that stores new text in the same form."""
    binary = sidecar(path, exchange)
    if binary is None:
        def write(text):
            exchange['body']['value'] = text
        return exchange['body']['value'], write
    with open(binary, 'rb') as handle:
        data = handle.read()
    zipped = data[:2] == b'\x1f\x8b'
    text = (gzip.decompress(data) if zipped else data).decode('utf-8')

    def write_binary(text):
        data = text.encode('utf-8')
        with open(binary, 'wb') as handle:
            handle.write(gzip.compress(data, mtime=0) if zipped else data)
    return text, write_binary


def keep_rows(text, keep):
    """The header (lines starting with #, or the first line) and rows with a kept cell."""
    lines = text.split('\n')
    kept = [lines[0]]
    for line in lines[1:]:
        if line.startswith('#') or tokens(line.replace('\t', ' ')) & keep:
            kept.append(line)
    return '\n'.join(line for line in kept if line) + '\n'


def trim_xml(path, exchange, keep):
    """Keep each GTRLabData block's lab and only the GTRLabTest elements of kept tests."""
    binary = sidecar(path, exchange)
    out = binary + '.trimmed'
    test = re.compile(r'<GTRLabTest\b.*?</GTRLabTest>', re.S)
    accession = re.compile(r'GTRAccession="([^"]+)"')
    with gzip.open(binary, 'rt', encoding='utf-8') as source, \
            gzip.open(out, 'wt', encoding='utf-8', compresslevel=9) as target:
        buffer, header = '', True
        while True:
            chunk = source.read(CHUNK)
            buffer += chunk
            if header:
                start = buffer.find('<GTRLabData')
                if start < 0 and chunk:
                    continue
                start = len(buffer) if start < 0 else start
                target.write(buffer[:start])
                buffer, header = buffer[start:], False
            while True:
                end = buffer.find('</GTRLabData>')
                if end < 0:
                    break
                end += len('</GTRLabData>')
                block, buffer = buffer[:end], buffer[end:]
                tests = [match for match in test.finditer(block)
                         if (accession.search(match.group(0)) or [None, ''])[1].lower() in keep]
                if tests:
                    first = block.find('<GTRLabTest')
                    last = block.rfind('</GTRLabTest>') + len('</GTRLabTest>')
                    target.write(block[:first] + ''.join(m.group(0) for m in tests) + block[last:])
            if not chunk:
                target.write(buffer)
                break
    os.replace(out, binary)


def trim_gtr(folder):
    """Keep every row of the GTR tests the examples name by accession, and for each gene or
    condition the examples search, the first tests that carry it and only their matching rows.
    A search then still answers from real rows, though with fewer tests than live."""
    words = set()
    for example in examples():
        if 'gtr' in tokens(' '.join(example)):
            words |= tokens(' '.join(example))
    replies = {reply['url'][len(GTR):]: (path, reply) for path, reply in recordings(folder)
               if reply['url'].startswith(GTR)}
    if not replies:
        return
    named = {match.group(1) for word in words for match in [ACCESSION.match(word)] if match}
    found = {}
    relations = replies.get('test_condition_gene.txt')
    if relations:
        path, reply = relations
        for exchange in reply['exchanges']:
            text, write = body_text(path, exchange)
            lines = text.split('\n')
            header = lines[0].lstrip('#').split('\t')
            columns = [header.index(name) for name in ('GTR_identifier', 'gene_symbol')]
            kept = [lines[0]]
            for line in lines[1:]:
                cells = line.split('\t')
                test = cells[0].split('.')[0].lower()
                hits = {cells[index].lower() for index in columns if index < len(cells)} & words
                for hit in hits:
                    tests = found.setdefault(hit, [])
                    if test not in tests and len(tests) < TESTS_PER_WORD:
                        tests.append(test)
                if test in named or any(test in found.get(hit, ()) for hit in hits):
                    kept.append(line)
            write('\n'.join(kept) + '\n')
        with open(path, 'w') as handle:
            json.dump(reply, handle, indent=2)
    keep = named | {test for tests in found.values() for test in tests}
    if 'test_version.gz' in replies:
        path, reply = replies['test_version.gz']
        for exchange in reply['exchanges']:
            text, write = body_text(path, exchange)
            write(keep_rows(text, keep))
        with open(path, 'w') as handle:
            json.dump(reply, handle, indent=2)
    if 'gtr_ftp.xml.gz' in replies:
        path, reply = replies['gtr_ftp.xml.gz']
        for exchange in reply['exchanges']:
            if sidecar(path, exchange):
                trim_xml(path, exchange, keep)


def trim_ema(folder):
    """Keep the EMA report rows that the drug examples name by medicine, substance or number."""
    drug = [example for example in examples() if example[1:2] == ['drug']]
    args = {arg.lower() for example in drug for arg in example}
    # Names come from the arguments after `get drug` or `search drug` that are not options; a
    # product number such as EMEA/H/C/000406 matches whole, in a number field.
    words = set()
    for example in drug:
        for arg in example[2:]:
            if not arg.startswith('-') and '/' not in arg:
                words |= {word for word in tokens(arg) if len(word) > 3 and not word.isdigit()}

    def named(row):
        for key, value in row.items():
            if not isinstance(value, str):
                continue
            if 'number' in key and '/' in value and value.lower() in args:
                return True
            if re.search('name|substance', key) and set(TOKEN.findall(value.lower())) & words:
                return True
        return False
    for path, reply in recordings(folder):
        if not reply['url'].startswith(EMA):
            continue
        for exchange in reply['exchanges']:
            text, write = body_text(path, exchange)
            report = json.loads(text)
            report['data'] = [row for row in report.get('data') or [] if named(row)]
            if isinstance(report.get('meta'), dict) and 'total_records' in report['meta']:
                report['meta']['total_records'] = len(report['data'])
            write(json.dumps(report, indent=1) + '\n')
        with open(path, 'w') as handle:
            json.dump(reply, handle, indent=2)


# What label_history_fixtures.pdf writes first; an archived FDA label never starts so.
SYNTHETIC_PDF = b'%PDF-1.4\n%\xe2\xe3\xcf\xd3\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>'
# The reader's page bound, memory cap and CPU seconds, as label_history_record.sh passes them.
PDF_READ = ('400', '1073741824', '21')


def biomcp():
    """The biomcp that `make help-examples-record` just built."""
    target = os.environ.get('CARGO_TARGET_DIR') or os.path.join(ROOT, 'target')
    return os.environ.get('BIOMCP_BIN') or os.path.join(target, 'debug', 'biomcp')


def synthesize_labels(folder):
    """Replace each recorded Drugs@FDA label PDF with a synthetic PDF of its reader's text."""
    for path, reply in recordings(folder):
        if reply.get('source') != 'drugsfda':
            continue
        for exchange in reply['exchanges']:
            binary = sidecar(path, exchange)
            if binary is None or not (exchange.get('content_type') or '').startswith('application/pdf'):
                continue
            with open(binary, 'rb') as handle:
                original = handle.read()
            if original.startswith(SYNTHETIC_PDF):
                continue
            pages, memory, seconds = PDF_READ
            read = subprocess.run([biomcp(), '__pdf-read', memory, seconds, str(os.getpid())],
                                  input=pages.encode() + b'\n' + original, capture_output=True,
                                  check=True)
            # The reader prints one header line before the text.
            text = read.stdout.decode('utf-8').split('\n', 1)[1]
            with open(binary, 'wb') as handle:
                handle.write(pdf(text))


def main():
    folder = sys.argv[1] if len(sys.argv) > 1 else FOLDER
    words = words_of(folder)
    for path, reply in recordings(folder):
        if 'hgnc_complete_set' in reply['url']:
            trim_hgnc(path, words)
    trim_gtr(folder)
    trim_ema(folder)
    synthesize_labels(folder)
    return 0


if __name__ == '__main__':
    sys.exit(main())
