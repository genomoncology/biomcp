biomcp get variant rs4134713 \
  | jq '{status, input: .query.input,
    sources: [.sources[] | select(.source == "dbsnp") | {source, state, notices: [.notices[]?.message]}],
    candidates: [.result.candidates[].record.id]}'
