biomcp get phenotype HP:0001250 ancestors \
  | jq '{status, total: .page.total,
    ancestors: [.result.items[] | "\(.id) \(.label)"],
    sources: [.sources[] | {source, state}]}'
