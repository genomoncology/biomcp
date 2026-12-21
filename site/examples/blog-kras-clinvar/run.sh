biomcp get variant 'chr12:g.25245351C>A' --build GRCh38 clinvar \
  | jq -r '.result.candidates[0].sections.clinvar.data.assertions[]
    | select(.kind == "vcv") | [.domain, .statement.classification.label]
    | @tsv'
