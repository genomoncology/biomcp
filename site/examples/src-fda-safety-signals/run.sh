biomcp search drug ocrelizumab --source fda-safety-signals --limit 2 \
  | jq '{status, total: .result.total, items: [.result.items[]
    | {quarter, signal, additional_information}],
    caution: .result.caution}'
