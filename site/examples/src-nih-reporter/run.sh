biomcp search grant 'KRAS G12C' --limit 3 \
  | jq '{status, total: .page.total,
    items: [.result.items[] | with_entries(select(.value
      | type != "object" and type != "array"))]}'
