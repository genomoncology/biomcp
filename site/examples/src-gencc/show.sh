biomcp get disease MONDO:0007947 gene-validity --source gencc \
  --section-limit 2 \
  | jq '{status, items: [.result.items[] | {gene_symbol,
    classification: .assertion.classification,
    submitter: .assertion.submitter}], coverage: .result.coverage}'
