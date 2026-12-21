biomcp article recommendations 34096690 --limit 3 \
  | jq '{status, items: [.result.items[] | {id: (.key | to_entries[0].value),
    title: .header.title}], scope: .result.scope}'
