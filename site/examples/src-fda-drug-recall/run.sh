biomcp search drug Glucophage --source fda-drug-recall --limit 2 \
  | jq '{status, total: .result.total,
    items: [.result.items[] | {recall_number, classification,
      status, initiated}],
    names_searched: ([.sources[0].notices[]?
      | select(.kind == "drug-name-search") | .names][0][:5])}'
