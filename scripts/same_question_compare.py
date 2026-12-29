"""How the same-question sweep judges its replies: what one reply settles, and whether the
ways of one group agree. scripts/same_question_sweep.py states the rules; this module holds them."""
import re

# The reply statuses that settle a question.
SETTLED = ('complete', 'absent')
RSID = re.compile(r'rs[0-9]+')
# A VCF-style single-base change, which some sources name a variant by instead of genomic HGVS.
VCF = re.compile(r'(?:chr)?([0-9]+|X|Y|MT?)-([0-9]+)-([ACGT])-([ACGT])')
# ID namespaces that name one allele: two records with different IDs in one are different alleles.
ALLELE_PREFIXES = ('CA', 'clinvar:')
# The keys that name a card's record; a dict holding any of them names one record by all it holds.
ID_KEYS = ('returned_id', 'hgnc_id', 'accession', 'pmid', 'pmcid', 'nct_id', 'pma_number', 'k_number',
           'studyId', 'variant', 'record', 'id')
# Parts of a card that name other records than the one asked for.
OTHER_RECORDS = ('query', 'next', 'sources', 'problems', 'sections', 'more', 'match', 'components',
                 'attribution', 'name_resolution', 'alternatives', 'alternate_names', 'transcripts')


def page_total(reply):
    """The total of a page of results, wherever the reply's shape keeps it."""
    result = reply.get('result')
    for holder in (reply.get('page'), result.get('page') if isinstance(result, dict) else None,
                   result):
        if isinstance(holder, dict) and isinstance(holder.get('total'), int):
            return holder['total']
    return None


def counted(node, depth=0):
    """The first list of counted terms in a reply, such as the reactions an aggregate counts."""
    if isinstance(node, list) and node and all(isinstance(row, dict) and 'count' in row for row in node):
        return tuple((row.get('term'), row['count']) for row in node)
    children = node.values() if isinstance(node, dict) else node if isinstance(node, list) else ()
    for child in children if depth < 4 else ():
        found = counted(child, depth + 1)
        if found:
            return found
    return ()


def record_ids(result):
    """The records a card names at its shallowest level, each as the set of IDs it is known by,
    and whether they are candidates. A card that could not resolve the asked name has its records
    in its sections."""
    found, candidates = [], False
    level = [result]
    if isinstance(result, dict) and result.get('resolution') == 'unresolved':
        level = [candidate.get('sections') for candidate in result.get('candidates') or ()
                 if isinstance(candidate, dict)]
    while level and not found:
        deeper = []
        for node in level:
            if isinstance(node, list):
                deeper.extend(node)
                continue
            if not isinstance(node, dict):
                continue
            if node.get('resolution') not in (None, 'resolved'):
                candidates = True
            names = set()
            for key in ID_KEYS:
                value = node.get(key)
                if isinstance(value, dict):
                    value = value.get('id')
                if isinstance(value, (str, int)) and value != '':
                    names.add(str(value))
                    vcf = VCF.fullmatch(str(value))
                    if vcf:
                        names.add('chr{}:g.{}{}>{}'.format(*vcf.groups()))
            if not names:
                deeper.extend(value for name, value in node.items() if name not in OTHER_RECORDS)
                continue
            # A variant also names the IDs other sources know it by.
            identity = node.get('identity')
            if isinstance(identity, dict):
                names.update(str(value) for value in identity.get('ids') or () if value)
            found.append(frozenset(names))
        level = deeper
    return tuple(found), candidates


def offered(result):
    """The records a card's name lookup offers as alternatives, each by the ID its get names."""
    found = []
    level = [result]
    while level:
        node = level.pop()
        if isinstance(node, list):
            level.extend(node)
        elif isinstance(node, dict):
            resolution = node.get('name_resolution')
            if isinstance(resolution, dict):
                for step in resolution.get('alternatives') or ():
                    args = step.get('args') if isinstance(step, dict) else None
                    if isinstance(args, list) and len(args) > 2 and args[0] == 'get':
                        found.append(frozenset([str(args[2])]))
            level.extend(value for key, value in node.items() if key != 'name_resolution')
    return tuple(found)


def next_records(reply):
    """The records a reply that opened none offers in its own next steps, each by the ID its get
    names, on the command line or over MCP. A name with several owners, or one that is only a
    synonym, is answered this way (1665)."""
    found = []
    for step in () if reply.get('result') else reply.get('next') or ():
        if not isinstance(step, dict) or step.get('kind') != 'disambiguate':
            continue
        args = step.get('args')
        if isinstance(args, list) and len(args) > 2 and args[0] == 'get':
            found.append(str(args[2]))
        elif isinstance(step.get('arguments'), dict) and step['arguments'].get('action') == 'get':
            asked = (step['arguments'].get('get') or {}).get('id')
            found.extend(str(one) for one in (asked if isinstance(asked, list) else [asked]) if one)
    return tuple(frozenset([record]) for record in found)


def source_failed(reply):
    """Whether the reply itself says that a source failed or ran out of time."""
    reply = envelope(reply)
    return isinstance(reply, dict) and any(isinstance(row, dict) and row.get('state') == 'failed'
                                           for row in reply.get('sources') or ())


def fetched(reply):
    """Whether a reply is an MCP fetch result, which carries no status."""
    return (isinstance(reply, dict) and 'status' not in reply and isinstance(reply.get('title'), str)
            and 'text' in reply)


def envelope(reply):
    """The reply's envelope, which states its status."""
    if isinstance(reply, dict) and 'status' not in reply:
        return (reply.get('metadata') or {}).get('envelope', reply)
    return reply


def settles(reply):
    """Whether a reply settles its question: complete or absent, or an MCP fetch result."""
    return fetched(reply) or isinstance(envelope(reply), dict) and envelope(reply).get('status') in SETTLED


def answer(reply, rule):
    """How one reply settles its question by the group's rule: ('total', n, asked ID) or
    ('records', records, candidates), both for the rule "both", ('offers', records) when it opens
    none and offers some, or ('unsettled', reason). A reply the sweep cannot read by the rule is
    ('broken', reason)."""
    if fetched(reply):
        # An MCP fetch result echoes the asked ID, so its title names the record.
        return ('records', (frozenset([reply['title']]),), False)
    reply = envelope(reply)
    if not isinstance(reply, dict) or not isinstance(reply.get('status'), str):
        return ('broken', 'no readable reply')
    status = reply['status']
    if status == 'absent':
        return ('absent',)
    if status == 'partial' and rule == 'record':
        # Partial, so its records may be fewer or more than the answer: they count as candidates,
        # and the records its name lookup offers come along (1422: amlodipine opens Norvasc as
        # one of several reference products and offers NORLIQVA).
        records, _ = record_ids(reply.get('result'))
        if records:
            return ('records', records, True, offered(reply.get('result')))
    if status == 'partial' and next_records(reply):
        return ('offers', next_records(reply))
    if status not in SETTLED:
        error = reply.get('error') if isinstance(reply.get('error'), dict) else {}
        missing = [row.get('reason') or row.get('source') for row in reply.get('incomplete') or ()
                   if isinstance(row, dict)]
        reason = error.get('code') or ', '.join(str(row) for row in missing if row)
        return ('refused' if status == 'usage' else 'unsettled', status + (' ' + reason if reason else ''))
    result = reply.get('result')
    found = []
    if rule in ('total', 'both'):
        total = page_total(reply)
        total = counted(result) if total is None else total
        if total in (None, ()):
            return ('broken', 'complete, but states no total the sweep can read')
        found.append(('total', total, str((reply.get('query') or {}).get('id', ''))))
    if rule in ('record', 'both'):
        records, candidates = record_ids(result)
        if not records:
            return ('broken', 'complete, but names no record the sweep can read')
        found.append(('records', records, candidates))
    return found[0] if len(found) == 1 else ('both', *found)


def shown(found):
    if found[0] == 'absent':
        return 'absent'
    if found[0] == 'both':
        return shown(found[1]) + ' ' + shown(found[2])
    if found[0] == 'total':
        if isinstance(found[1], tuple):
            return 'counts ' + ','.join(f'{term}={count}' for term, count in found[1])
        return f'total {found[1]}'
    if found[0] == 'offers':
        return 'offers ' + ','.join(sorted(min(record) for record in found[1]))
    if found[0] == 'records':
        return ('candidates ' if found[2] else '') + ','.join(sorted(min(record) for record in found[1]))
    return found[1]


def same_record(first, second):
    """Two records are the same when they share an ID other than an rsID. A shared rsID names a
    position, which several alleles share (KRAS G12V and G12D share rs121913529), so it counts only
    when neither record names a different allele in a namespace both use."""
    shared = first & second
    if any(not RSID.fullmatch(name) for name in shared):
        return True
    if not shared:
        return False
    for prefix in ALLELE_PREFIXES:
        mine = {name for name in first if name.startswith(prefix)}
        theirs = {name for name in second if name.startswith(prefix)}
        if mine and theirs and not mine & theirs:
            return False
    return True


def matches(record, others):
    return any(same_record(record, other) for other in others)


def agree(first, second):
    """Totals agree when equal. Records agree when each names the same records, a record being
    the same when the two share any ID; candidates agree with any way they share a record with,
    and a partial reply's offered records count only for the other way's opened record. A reply
    that only offers records agrees with a way that opened one of them, or whose total is for one
    of them, and with another that offers one of them. Absent agrees only with absent."""
    if second[0] == 'offers':
        first, second = second, first
    if first[0] == 'offers':
        if second[0] == 'both':
            second = second[2]
        if second[0] == 'total':
            return frozenset([second[2]]) in first[1]
        return second[0] in ('records', 'offers') and any(matches(record, second[1]) for record in first[1])
    if first[0] != second[0]:
        return False
    if first[0] == 'absent':
        return True
    if first[0] == 'both':
        return agree(first[1], second[1]) and agree(first[2], second[2])
    if first[0] == 'total':
        return first[1] == second[1]
    if first[2] or second[2]:
        def reaches(one, other):
            """Whether a record one way opened is one the other opened or offers."""
            pool = other[1] + (other[3] if len(other) > 3 else ())
            return any(matches(record, pool) for record in one[1])
        if first[2] and second[2]:
            return reaches(first, second) and reaches(second, first)
        return reaches(second, first) if first[2] else reaches(first, second)
    return (all(matches(record, second[1]) for record in first[1])
            and all(matches(record, first[1]) for record in second[1]))


def linked(answers):
    """Each record widened by the IDs other replies in the group give the same record: one reply
    names CA118639 with clinvar:7105, so another naming only clinvar:7105 names CA118639 too.
    rsIDs do not link, since several alleles share one."""
    parent = {}

    def root(name):
        while parent.setdefault(name, name) != name:
            name = parent[name]
        return name

    records = [record for _, found in answers for part in (found[1:] if found[0] == 'both' else (found,))
               if part[0] == 'records' for record in part[1]]
    for record in records:
        names = [name for name in record if not RSID.fullmatch(name)]
        for name in names:
            root(name)
        for name in names[1:]:
            parent[root(name)] = root(names[0])
    groups = {}
    for name in parent:
        groups.setdefault(root(name), set()).add(name)

    def widen(found):
        if found[0] == 'both':
            return ('both', widen(found[1]), widen(found[2]))
        if found[0] != 'records':
            return found
        def wide(records):
            return tuple(frozenset(record).union(*(groups.get(root(name), ()) for name in record
                                                   if not RSID.fullmatch(name)))
                         for record in records)
        return ('records', wide(found[1]), *found[2:3], *(wide(rest) for rest in found[3:]))

    return [(index, widen(found)) for index, found in answers]


def judge(name, rule, replies, refused=(), absent=()):
    """One group's verdict and the line that shows each way's answer. A way the group lists as
    refused must still be refused, and one it lists as absent must still find nothing; any other
    refusal fails the group. A reply that failed as a whole because of a source breaks neither list.
    Ways that differ only from one whose reply says a source failed leave
    the group unsettled, when agreement with other ways still links them all."""
    answers, listed = [], {**dict.fromkeys(refused, 'refused'), **dict.fromkeys(absent, 'absent')}
    for index, reply in replies:
        found = answer(reply, rule)
        expected = listed.get(index)
        if found[0] == 'refused' and expected != 'refused':
            found = ('broken', found[1] + ' (refused; the group lists no reason)')
        elif expected == 'absent' and found[0] == 'absent':
            found = ('listed', 'absent')
        elif (expected and found[0] not in ('refused', 'broken')
              and not (found[0] == 'unsettled' and (expected == 'absent' or reply.get('status') == 'failed'
                                                    and source_failed(reply)))):
            found = ('broken', f'{shown(found)} (answered; the group lists it as {expected})')
        answers.append((index, found))
    answers = linked(answers)
    failed = {index for index, reply in replies if source_failed(reply)}
    settled = [(index, found) for index, found in answers
               if found[0] in ('total', 'records', 'both', 'offers', 'absent')]
    differing = [{one, other} for one, first in settled for other, second in settled if not agree(first, second)]
    # The ways reached from the first by steps of agreement. A way outside them shares no record with
    # them, so it opened another one, and a failed source does not excuse that.
    reached = {index for index, _ in settled[:1]}
    for _ in settled:
        reached |= {other for other, second in settled for one, first in settled
                    if one in reached and agree(first, second)}
    if (any(found[0] == 'broken' for _, found in answers) or len(reached) < len(settled)
            or any(not pair & failed for pair in differing)):
        verdict = 'disagree'
    else:
        verdict = 'agree' if settled and not differing else 'unsettled'
    # Every way settled when each answered complete or absent, offered its records with no source
    # failing, or did what the group lists for it.
    whole = all(found[0] in ('refused', 'listed') or settles(reply) or found[0] == 'offers' and index not in failed
                for (index, reply), (_, found) in zip(replies, answers))
    return verdict, '; '.join(f'#{index} {shown(found)}' for index, found in answers), whole
