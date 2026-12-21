jq -c . messages.json | biomcp serve \
  | jq 'select(.id == 2) | .result.structuredContent
    | {total: .page.total,
      reports: [.result.items[]
        | {id, serious: .serious.meaning, first_received}]}'
