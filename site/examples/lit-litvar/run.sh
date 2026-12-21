biomcp search article --source litvar --gene BRAF --variant V600E --limit 2 \
  | jq '{status, total: .page.total,
    items: [.result.items[] | {pmid, title: .header.title}],
    sources: [.sources[] | {source, state, count}]}'
