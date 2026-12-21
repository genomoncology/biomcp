biomcp search disease --source hpo --phenotype HP:0001083 --limit 3 \
  | jq '{status, total: .page.total,
    items: [.result.items[] | with_entries(select(.value
      | type != "object" and type != "array"))],
    sources: [.sources[] | {source, state}]}'
