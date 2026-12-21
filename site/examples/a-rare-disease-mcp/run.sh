jq -c . messages.json | biomcp serve \
  | jq 'select(.id == 2) | .result.structuredContent
    | {total: .page.total,
      diseases: [.result.items[] | {id, label}]}'
