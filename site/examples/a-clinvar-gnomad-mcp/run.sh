jq -c . messages.json | biomcp serve \
  | jq 'select(.id == 2)
    | .result.structuredContent.result.candidates[0].sections
    | {clinvar: [.clinvar.data.assertions[] | select(.kind == "vcv")
        | {domain, label: .statement.classification.label}],
      gnomad: .population.data
        | {dataset, ac: .exome.ac, an: .exome.an}}'
