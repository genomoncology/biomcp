biomcp article citation-evidence 33123537 17611497 \
  | jq '{status, contexts: .result.semantic_scholar.data.contexts.total,
    first: .result.semantic_scholar.data.contexts.items[0].text}'
