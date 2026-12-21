biomcp search drug montelukast --source fda-dsc --limit 1 \
  | jq '{status, total: .result.total, searched: .result.searched,
    items: [.result.items[]? | with_entries(select(.value
      | type != "object" and type != "array"))]}'
