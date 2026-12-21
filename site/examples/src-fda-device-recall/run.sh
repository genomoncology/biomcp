biomcp search diagnostic --source fda-device-recall --firm Abbott \
  --classification 'Class I' --limit 2 \
  | jq '{status, total: .page.total,
    items: [.result.items[] | with_entries(select(.value
      | type != "object" and type != "array"))]}'
