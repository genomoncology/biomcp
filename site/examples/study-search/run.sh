biomcp search study melanoma --limit 3 \
  | jq '{status, sources: [.sources[] | {source, state, reason}],
    studies: [.result.items[]? | {studyId, name}]}'
