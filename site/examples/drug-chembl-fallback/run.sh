biomcp get drug imatinib --disable-sources mychem \
  | jq '{status, id: .result.header.id, name: .result.header.name,
    sources: [.sources[] | {source, state, reason,
      notices: [.notices[]?.message]}]}'
