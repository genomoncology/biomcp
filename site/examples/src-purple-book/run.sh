biomcp search drug adalimumab --source purple-book --limit 2 \
  | jq '{status, release_month: .result.release_month,
    reference: .result.references,
    biosimilars: [.result.items[:3][] | {bla, name, proper_name,
      designations}], total: .result.total}'
