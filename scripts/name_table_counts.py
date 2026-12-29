"""The sources' own counts for scripts/name_table.py, from their public interface or published file."""
import csv
import html
import io
import json
from pathlib import Path
import re
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
PAUSE = 0.4
TRIES = 3
FDA_TESTS = ('https://www.fda.gov/medical-devices/in-vitro-diagnostics/'
             'list-fda-authorized-companion-diagnostic-devices-in-vitro-and-imaging-tools')
WHO_PQ = ('https://extranet.who.int/prequal/medicines/prequalified/finished-pharmaceutical-products/'
          'export?page&_format=csv')
EMA = 'https://www.ema.europa.eu/en/documents/report/medicines-output-medicines_json-report_en.json'
DDINTER = 'https://ddinter.scbdd.com/static/media/download/ddinter_downloads_code_{}.csv'
OPENFDA_FIELDS = {
    'drugsfda': ('drugsfda', ('products.brand_name', 'products.active_ingredients.name')),
    'openfda-label': ('label', ('openfda.brand_name', 'openfda.generic_name', 'openfda.substance_name')),
    'faers': ('event', ('patient.drug.medicinalproduct', 'patient.drug.openfda.brand_name',
                        'patient.drug.openfda.generic_name')),
    'fda-drug-recall': ('enforcement', ('product_description', 'openfda.brand_name', 'openfda.generic_name')),
}


def norm(text):
    return re.sub(r'[\W_]+', ' ', text.lower()).strip()


def squeezed(text):
    return norm(text).replace(' ', '')


def holds(text, words):
    return f' {norm(words)} ' in f' {norm(text)} '


def save(path, text):
    """Write whole or not at all, so that a stopped run leaves no half answer."""
    part = path.with_name(path.name + '.part')
    part.write_text(text)
    part.replace(path)


# Each count takes (asked, run) and returns a number, a list of record IDs, or None for no count.

def fetch(url, body=None):
    headers = {'User-Agent': 'Mozilla/5.0 (name-table)', 'Accept': 'application/json, text/html, */*'}
    if body is not None:
        headers['Content-Type'] = 'application/json'
        body = json.dumps(body).encode()
    for left in range(TRIES - 1, -1, -1):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, body, headers), timeout=60) as reply:
                return reply.read().decode()
        except urllib.error.HTTPError as error:
            if error.code == 404 and 'api.fda.gov' in url:  # openFDA's way to say that nothing matches
                return '{"meta": {"results": {"total": 0}}}'
            if not left or error.code in (400, 401, 403):
                raise
        except (urllib.error.URLError, TimeoutError):
            if not left:
                raise
        time.sleep(5)


def get(url, **query):
    return json.loads(fetch(url + ('?' + urllib.parse.urlencode(query) if query else '')))


FILES = threading.Lock()


def published(run, name, url):
    """A source's published file, kept in the run."""
    path = run / 'files' / name
    with FILES:
        if not path.exists():
            path.parent.mkdir(exist_ok=True)
            save(path, fetch(url))
    return path.read_text()


def registry(field):
    def count(asked, run):
        found, page = [], {}
        while True:
            reply = get('https://clinicaltrials.gov/api/v2/studies', fields='NCTId', pageSize=1000,
                        countTotal='true', **{field: asked['name']}, **page)
            if field != 'query.intr':
                return reply['totalCount']
            found += [s['protocolSection']['identificationModule']['nctId'] for s in reply['studies']]
            if not reply.get('nextPageToken'):
                return sorted(found)
            page = {'pageToken': reply['nextPageToken']}
            time.sleep(PAUSE)
    return count


def pubmed(asked, run):
    return int(get('https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi', db='pubmed', retmode='json',
                   retmax=0, term=asked['name'])['esearchresult']['count'])


def clinvar(asked, run):
    parts = asked.get('means')
    term = f'{parts[0]}[gene] AND {parts[1]}' if parts else asked['name']
    if asked['group'] == 'gene':
        symbols = list(gene_records(asked).values())
        if len(symbols) != 1:
            return None  # no gene, or several, so no one count
        term = f'{symbols[0]}[gene]'
    reply = get('https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi', db='clinvar', retmode='json',
                retmax=0 if asked['group'] == 'gene' else 500, term=term)['esearchresult']
    return int(reply['count']) if asked['group'] == 'gene' else sorted(f'clinvar:{i}' for i in reply['idlist'])


def openfda(place):
    endpoint, fields = OPENFDA_FIELDS[place]

    def count(asked, run):
        if place == 'faers' and len(asked.get('means', ())) > 1:
            return None  # a report that names both drugs doesn't say that they were one product

        def named(name):
            return '(' + ' OR '.join(f'{field}:"{norm(name)}"' for field in fields) + ')'
        ways = [named(asked['name'])] if asked['name'].isascii() else []  # openFDA refuses a Greek letter
        if asked.get('means'):
            ways.append('(' + ' AND '.join(named(m) for m in asked['means']) + ')')
        search = ' OR '.join(ways)
        return get(f'https://api.fda.gov/drug/{endpoint}.json', search=search, limit=1)['meta']['results']['total']
    return count


def ddinter(asked, run):
    names = asked.get('means') or [asked['name']]
    if len(names) > 1:
        return None
    pairs = set()
    for code in 'ABCDGHJLMNPRSUV':
        for row in csv.DictReader(io.StringIO(published(run, f'ddinter-{code}.csv', DDINTER.format(code)))):
            if names[0].lower() in (row['Drug_A'].lower(), row['Drug_B'].lower()):
                pairs.add(frozenset((row['DDInterID_A'], row['DDInterID_B'])))
    return len(pairs)


def listed(asked, texts):
    """How many of a list's texts name what was asked, or else all the ingredients it stands for."""
    ingredients = asked.get("means") or [asked["name"]]
    return sum(holds(t, asked["name"]) or all(holds(t, m) for m in ingredients) for t in texts)


def ema(asked, run):
    rows = json.loads(published(run, 'ema.json', EMA))['data']
    return listed(asked, (' ; '.join((row['name_of_medicine'], row['active_substance'],
                                      row['international_non_proprietary_name_common_name']))
                          for row in rows if row['category'] == 'Human'))


def who_pq(asked, run):
    rows = csv.DictReader(io.StringIO(published(run, 'who-pq.csv', WHO_PQ)))
    return listed(asked, (row['INN, Dosage Form and Strength'] for row in rows))


def who_eml(asked, run):
    rows = (ROOT / 'crates/biomcp-adapters/src/who_eml/medicine-names.tsv').read_text().splitlines()
    return listed(asked, (row.split('\t', 1)[1] for row in rows))


def purple_book(asked, run):
    text = (ROOT / 'crates/biomcp-adapters/src/purple_book/seed.csv').read_text(encoding='utf-8-sig')
    rows = list(csv.reader(io.StringIO(text)))
    blas = set()
    for row in rows:
        if len(row) < 4 or not re.fullmatch(r'[0-9]{5,6}', row[1].strip()):
            continue
        parts = [re.sub(r'^(ado|fam)-|-[a-z]{4}$', '', part.strip().lower())
                 for part in re.split(r',| and ', row[3])]
        means = [m.lower() for m in asked.get('means') or [asked['name']]]
        if sorted(parts) == sorted(means) or asked['name'].lower() in [b.strip().lower() for b in row[2].split(',')]:
            blas.add(row[1].strip())
    return len(blas)


def safety_signals(asked, run):
    reports = json.loads((ROOT / 'crates/biomcp-adapters/src/fda_signals/seed.json').read_text())['reports']
    products = [re.sub(r'<[^>]+>', ' ', cell) for report in reports
                for cell in re.findall(r'<tr>\s*<td[^>]*>(.*?)</td>', report['table'], re.S)]
    return listed(asked, map(html.unescape, products))


def companion(asked, run):
    page = published(run, 'fda-tests.html', FDA_TESTS)
    drugs, markers = [], []
    for number, table in enumerate(re.findall(r'<table.*?</table>', page, re.S)[:2]):
        for row in re.findall(r'<tr.*?</tr>', table, re.S):
            cells = [html.unescape(re.sub(r'<[^>]+>', ' ', c)) for c in re.findall(r'<td.*?</td>', row, re.S)]
            if len(cells) >= 4:
                drug = cells[2] if number == 0 else cells[3]
                if asked.get('means', [asked['name']]) == ['trastuzumab']:  # its two conjugates are other drugs
                    drug = re.sub(r'(?i)trastuzumab (emtansine|deruxtecan)', '', drug)
                drugs.append(drug)
                markers += [squeezed(cells[3])] if number == 0 else []  # only this table has a marker's cell
    if asked['group'] == 'drug':
        return listed(asked, drugs)
    return sum(any(squeezed(m) in cell for m in asked.get('means') or [asked['name']]) for cell in markers)


def chembl(asked, run):
    return get('https://www.ebi.ac.uk/chembl/api/data/molecule.json', limit=1, only='molecule_chembl_id',
               molecule_synonyms__molecule_synonym__iexact=asked['name'])['page_meta']['total_count']


def mychem(asked, run):
    return get('https://mychem.info/v1/query', q=f'"{asked["name"]}"', size=0)['total']


def myvariant(asked, run):
    if asked.get('means'):
        return None
    return get('https://myvariant.info/v1/query', q=asked['name'], size=0, assembly='hg38')['total']


def opentargets(asked, run):
    reply = json.loads(fetch('https://api.platform.opentargets.org/api/v4/graphql', {
        'query': 'query($q:String!){search(queryString:$q,entityNames:["drug"]){total}}',
        'variables': {'q': asked['name']}}))
    return reply['data']['search']['total']


def civic(asked, run):
    reply = json.loads(fetch('https://civicdb.org/api/graphql', {
        'query': 'query($q:String!){therapies(name:$q){totalCount}}', 'variables': {'q': asked['name']}}))
    return reply['data']['therapies']['totalCount']


def gene_records(asked):
    """HGNC's own records: the approved symbol, or else every gene that has or had the name."""
    found = {}
    for field in ('symbol', 'prev_symbol', 'alias_symbol'):
        docs = get(f'https://rest.genenames.org/fetch/{field}/{urllib.parse.quote(asked["name"])}')['response']['docs']
        found.update((d['hgnc_id'], d['symbol']) for d in docs)
        if field == 'symbol' and docs:
            break
        time.sleep(PAUSE)
    return found


def hgnc(asked, run):
    return sorted(gene_records(asked))


def ols(asked, run):
    docs = get('https://www.ebi.ac.uk/ols4/api/search', q=asked['name'], ontology='mondo', rows=1,
               fieldList='obo_id')['response']['docs']
    return [d['obo_id'] for d in docs]


FILE_COUNTS = (who_eml, who_pq, ema, ddinter, safety_signals, companion, purple_book)
