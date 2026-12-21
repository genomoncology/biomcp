import json, shlex
G = {}
def g(name, *ways):
    G[name] = [shlex.split(w) if isinstance(w, str) else w for w in ways]
def mcp(tool, action, **obj): return {'mcp': {'name': tool, 'arguments': {'action': action, action: obj}}}
DOMAINS = {
 'mychem': ['.mychem.info'], 'mygene': ['.mygene.info'], 'myvariant': ['.myvariant.info'], 'mydisease': ['.mydisease.info'],
 'fda': ['.fda.gov'], 'ncbi': ['.ncbi.nlm.nih.gov'], 'nlm': ['dailymed.nlm.nih.gov', 'www.nlm.nih.gov', 'clinicaltables.nlm.nih.gov', 'rxnav.nlm.nih.gov'],
 'nih': ['icite.od.nih.gov', 'api.reporter.nih.gov', 'evs.nci.nih.gov'], 'ebi': ['.ebi.ac.uk', '.europepmc.org'],
 'ctgov': ['.clinicaltrials.gov'], 'cancergov': ['.cancer.gov'], 'monarch': ['.monarchinitiative.org'], 'jax': ['.jax.org'],
 'clingen': ['.clinicalgenome.org', '.genome.network'], 'gencc': ['.thegencc.org'], 'reactome': ['.reactome.org'], 'wikipathways': ['.wikipathways.org'],
 'uniprot': ['.uniprot.org'], 'hgnc': ['.genenames.org', '.googleapis.com'], 'civic': ['.civicdb.org'], 'gnomad': ['.broadinstitute.org'],
 'opentargets': ['.opentargets.org'], 'cpic': ['.cpicpgx.org'], 'clinpgx': ['.clinpgx.org'], 'cellosaurus': ['.cellosaurus.org'], 'cbioportal': ['.cbioportal.org'],
 'hotspots': ['.cancerhotspots.org'], 'orphadata': ['.orphadata.com'], 'ema': ['.europa.eu'], 'who': ['.who.int', '.essentialmeds.org'],
 'github': ['.github.com', '.githubusercontent.com'], 'obo': ['.obolibrary.org'], 'aws': ['.amazonaws.com'], 'semantic': ['.semanticscholar.org'],
 'string': ['.string-db.org'], 'hpa': ['.proteinatlas.org'], 'mutalyzer': ['.mutalyzer.nl'], 'vv': ['.variantvalidator.org'], 'archive': ['.archive-it.org', '.archive.org'],
 'cdc': ['.cdc.gov'], 'orcid': ['.orcid.org'], 'ddinter': ['.scbdd.com'],
}
def down(targets, cmd):
    allowed = [d for k, v in DOMAINS.items() if k not in targets for d in v]
    return {'args': shlex.split(cmd) if isinstance(cmd, str) else cmd, 'fresh_home': True,
            'env': {'https_proxy': 'http://127.0.0.1:1', 'http_proxy': 'http://127.0.0.1:1', 'no_proxy': ','.join(allowed)}, 'down': list(targets)}
def up(cmd): return {'args': shlex.split(cmd), 'fresh_home': True}
def outage(name, targets, *cmds):
    G[name] = [w for c in cmds for w in (up(c), down(targets, c))]
# ---- selective outages: each command once with everything up (fresh cache) and once with one source family unreachable
outage('out.mychem', ['mychem'], 'get drug imatinib', 'get drug Gleevec label --label-section boxed_warning', 'search adverse-event Keytruda --limit 1',
       'search trial --intervention Keytruda --count-only', 'search article --drug Keytruda --disease melanoma --limit 3', 'search drug Glucophage --source fda-drug-recall --limit 3',
       'search pgx --drug Plavix --source cpic', 'search drug Gleevec --source openfda-label --limit 3', 'get drug Gleevec approvals --source drugsfda --section-limit 2')
outage('out.ncbi', ['ncbi'], 'get variant rs113488022 clinvar', 'get gene BRCA1 clinvar', 'get article 21639808', 'get article 10.1056/NEJMoa1103782', 'search article "AKT1 E17K" --limit 3',
       'variant assertions rs113488022 --source clinvar', 'search variant --gene BRCA1 --source clinvar --limit 3', 'article text PMC3549296')
outage('out.myvariant', ['myvariant'], 'get variant "BRAF V600E"', 'get variant rs113488022', 'search variant --gene BRAF --protein V600E', 'variant population rs113488022', 'get variant rs113488022 clinvar')
outage('out.ebi', ['ebi'], 'get disease melanoma', 'search disease melanoma --limit 3', 'search trial --condition-id MONDO:0005105 --count-only', 'get phenotype HP:0001250',
       'get drug imatinib indications --source chembl --section-limit 3', 'get article 10.1056/NEJMoa1103782', 'search article "AKT1 E17K" --limit 3', 'get protein EGFR --section domains --section-limit 2')
outage('out.mydisease', ['mydisease'], 'get disease melanoma', 'get disease MONDO:0005105 genes --section-limit 3', 'search trial --condition-id MONDO:0005105 --count-only', 'get disease MONDO:0009061 prevalence')
outage('out.monarch', ['monarch'], 'get disease MONDO:0005105 genes --section-limit 3', 'get disease MONDO:0005105 phenotypes --section-limit 3', 'search phenotype seizure', 'get phenotype HP:0001250 diseases --section-limit 3')
outage('out.clingen', ['clingen'], 'get gene BRAF clingen', 'get disease MONDO:0009061 gene-validity', 'variant assertions CA123643 --source erepo', 'variant population rs113488022')
outage('out.hgnc', ['hgnc'], 'get gene BRAF', 'get protein EGFR', 'search trial --gene HER2 --count-only', 'get variant "BRAF V600E"', 'search article --gene HER2 --disease "breast cancer" --limit 3')
outage('out.ctgov', ['ctgov'], 'search trial --condition melanoma --count-only', 'get trial NCT04303780')
outage('out.fda', ['fda'], 'get drug Gleevec label --label-section boxed_warning', 'search adverse-event pembrolizumab --limit 1', 'get drug imatinib approvals --source drugsfda --section-limit 2',
       'get diagnostic P170019 --source fda-pma', 'search drug metformin --source fda-drug-recall --limit 3', 'get drug imatinib')
outage('out.uniprot', ['uniprot'], 'get protein EGFR', 'get gene BRAF protein', 'protein features P15056 --limit 3')
outage('out.gnomad', ['gnomad'], 'variant population rs113488022', 'get variant rs113488022 population')
outage('out.civic', ['civic'], 'get variant "BRAF V600E" civic --section-limit 2', 'get gene BRAF civic', 'get drug vemurafenib --source civic')
outage('out.mygene', ['mygene'], 'get gene BRAF', 'get gene BRAF pathways')
outage('out.cpic', ['cpic'], 'search pgx --gene DPYD --source cpic', 'search pgx --drug fluorouracil --source cpic')
outage('out.reactome', ['reactome'], 'get gene BRAF pathways', 'search pathway --gene EGFR', 'get pathway R-HSA-5673001')
G['out.all'] = [down(list(DOMAINS), c) for c in ('get gene BRAF', 'search trial --condition melanoma --count-only', 'get drug imatinib', 'get disease melanoma', 'search adverse-event pembrolizumab --limit 1', 'get article 21639808', 'get variant rs113488022')]
G['out.mcp'] = [dict(down(['clingen'], []), **mcp('gene', 'get', id='BRAF', section='clingen')), dict(down(['mychem'], []), **mcp('drug', 'get', id='imatinib')), dict(down(['ncbi'], []), **mcp('variant', 'get', id='rs113488022', section='clinvar'))]
for w in G['out.mcp']: w.pop('args', None)
# ---- sources turned off by the caller
g('off', 'get variant rs113488022 clinvar --disable-sources clinvar', 'get gene BRAF clingen --disable-sources clingen', 'get drug imatinib --disable-sources mychem',
  'search adverse-event Keytruda --limit 1 --disable-sources mychem', 'search adverse-event Keytruda --limit 1', 'search trial --intervention Keytruda --count-only --disable-sources mychem', 'search trial --intervention Keytruda --count-only',
  'search article --drug Keytruda --disease melanoma --limit 3 --disable-sources mychem', 'search pgx --drug Plavix --source cpic --disable-sources mychem', 'search drug Glucophage --source fda-drug-recall --limit 3 --disable-sources mychem',
  'get disease melanoma --disable-sources mydisease', 'get gene BRAF --disable-sources hgnc', 'search trial --gene HER2 --count-only --disable-sources hgnc')
# ---- suspicions from reading the resolvers
g('s.merged', 'get variant rs8175347', 'get variant rs3064744', 'get variant rs8175347 population', 'variant population rs8175347', 'variant population rs3064744', 'get variant rs8175347 clinvar', 'get variant rs3064744 clinvar')
g('s.wrongref', 'get variant 7-140753336-A-T', 'get variant 7-140753336-G-T', 'get variant 7-140753336-T-A', 'get variant chr7:g.140753336G>T', 'get variant 7-140453136-A-T', 'get variant 7-140453136-A-T --build GRCh37', 'get variant chr7:g.140453136A>T', 'variant population 7-140753336-G-T')
g('s.protacc', 'get protein P2RY12', 'get protein p2ry12', 'get protein Q9H244', 'get gene P2RY12 protein', 'get protein P2RY13', 'get protein B3GAT1', 'get protein H2AC11', 'search protein --gene P2RY12', 'protein features P2RY12 --limit 2', mcp('protein', 'get', id='P2RY12'))
g('s.genecase', 'get variant "braf V600E"', 'get variant "Braf V600E"', 'get variant "BRAF V600E"', 'search variant --gene braf --protein V600E', 'search variant --gene Braf --protein V600E', 'get variant "braf V600E" clinvar', 'get variant "BRAF V600E" clinvar', 'get variant "BRAF v600e"', 'get variant "Egfr T790M"', 'get variant "EGFR t790m"')
g('s.fakeid', 'get variant clinvar:999999999', 'get variant clinvar:999999999 clinvar', 'variant assertions clinvar:999999999 --source clinvar', 'get variant CA999999999999 erepo', 'get variant CA999999999999', 'get variant rs999999999', 'get variant rs999999999 gwas', 'get variant rs999999999 clinvar', 'get variant rs999999999 population',
  'get gene NOTAGENE1', 'get disease MONDO:9999999', 'get drug notadrugzzz', 'get trial NCT99999999', 'get article 999999999', 'get protein Q9ZZZ9', 'get phenotype HP:9999999', 'get pathway R-HSA-999999999', 'get cell-line CVCL_ZZZZ')
g('s.alias', 'get gene TF', 'get gene AR', 'get gene CRP', 'get gene APC', 'search variant --gene MLL2 --source clinvar --limit 3', 'search variant --gene KMT2D --source clinvar --limit 3', 'search variant --gene TAZ --source clinvar --limit 3', 'search variant --gene TAFAZZIN --source clinvar --limit 3',
  'search variant --gene HER2 --source clinvar --limit 3', 'search variant --gene ERBB2 --source clinvar --limit 3', 'search variant --gene p16 --protein A148T', 'search variant --gene CDKN2A --protein A148T', 'get variant "p16 A148T"', 'get variant "CDKN2A A148T"')
g('s.pmconly', 'get article PMC6711238', 'get article 10.3201/eid2509.ac2509', 'article text PMC6711238', 'get article PMC13831287', 'get article PMC6703886')
g('s.pgxcase', 'search pgx --drug Metformin --source clinpgx', 'search pgx --drug metformin --source clinpgx', 'search pgx --drug warfarin --source clinpgx', 'search pgx --drug Warfarin --source clinpgx', 'search pgx --drug Coumadin --source clinpgx', 'search pgx --drug WARFARIN --source clinpgx',
  'search pgx --drug warfarin --source cpic', 'search pgx --drug Coumadin --source cpic', 'search pgx --drug Jantoven --source cpic', 'search pgx --gene vkorc1 --source clinpgx', 'search pgx --gene VKORC1 --source clinpgx')
g('s.xref', 'get disease OMIM:114480', 'get disease OMIM:219700', 'get disease DOID:1612', 'get disease OMIM:600807', 'get disease "VEXAS syndrome"', 'get disease MONDO:0026777', 'search disease "VEXAS syndrome" --limit 3')
# ---- drug names the team's own comparison record flags
g('d.humira', 'get drug Humira', 'get drug adalimumab', 'get drug Abrilada', 'get drug adalimumab-afzb', 'get drug Herceptin', 'get drug trastuzumab', 'get drug Opdivo', 'get drug nivolumab', 'get drug CHEMBL1201580', 'get drug Humira --source drugsfda', 'get drug Humira label --label-section boxed_warning', 'get drug adalimumab label --label-section boxed_warning')
g('d.codes', 'get drug STI571', 'get drug STI-571', 'get drug "STI 571"', 'get drug RG7204', 'get drug JNJ-54767414', 'get drug BMS-936558', 'get drug PLX-4032', 'get drug PLX4032', 'get drug AZD-9291', 'get drug AZD9291', 'get drug MK3475', 'get drug MK-3475')
g('d.elements', 'get drug sodium', 'get drug fluoride', 'get drug glucose', 'get drug insulin', 'get drug oxygen', 'get drug water', 'get drug "sodium chloride"', 'get drug saline', 'get drug dextrose', 'get drug "sodium fluoride"', 'get drug heparin', 'get drug "heparin sodium"',
  'get drug estrogen', 'get drug penicillin', 'get drug cortisone', 'get drug cortisol', 'get drug "vitamin K"', 'get drug iron', 'get drug potassium', 'get drug "potassium chloride"', 'get drug lithium', 'get drug "lithium carbonate"', 'get drug nitroglycerin', 'get drug "glyceryl trinitrate"')
g('d.sections', 'get drug Glucophage targets', 'get drug metformin targets', 'get drug Coumadin indications --source chembl --section-limit 3', 'get drug warfarin indications --source chembl --section-limit 3', 'get drug Zofran targets', 'get drug ondansetron targets',
  'get drug Glucophage xrefs --section-limit 5', 'get drug metformin xrefs --section-limit 5', 'get drug hydrocortisone targets', 'get drug Cortef targets', 'get drug Solu-Cortef targets', 'get drug Glucophage label --label-section boxed_warning', 'get drug metformin label --label-section boxed_warning')
json.dump(G, open('groups2.json', 'w'))
print(len(G), 'groups', sum(len(v) for v in G.values()), 'ways')
# ---- earlier findings: do the fixes hold live
g('prior', 'search trial --condition "breast cancer" --exact-condition --count-only', 'search trial --condition "Breast Cancer" --exact-condition --count-only', 'search trial --condition "neuronal ceroid lipofuscinosis" --limit 1',
  'get drug lopinavir/ritonavir essential-medicines --source who-eml', 'get drug lopinavir/ritonavir essential-medicines --source who-eml --disable-sources mychem', 'get drug "lopinavir + ritonavir" essential-medicines --source who-eml',
  'article citation-evidence 33123537 21639808', 'article citation-evidence 33123537 17611497', 'get variant clinvar:217107', 'get variant VCV000217107', ['search', 'variant', '--gene', 'FANCM', '--protein', 'Q1701*'],
  'get drug NELARABINE', 'get drug PEMBROLIZUMAB', 'get article 10.22541/au.173561968.84978762/v1', 'get gene FGF23 clingen --disable-sources clingen', 'get drug osimertinib interactions --source ddinter --partner Coumadin')
json.dump(G, open('groups2.json', 'w'))
print(len(G), 'groups', sum(len(v) for v in G.values()), 'ways')
