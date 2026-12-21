biomcp search pathway MAPK --limit 3 \
  | jq -r '.result.items[] | [.id.namespace, .id.id, .name] | @tsv'
