biomcp variant recurrence 'NC_000007.13:g.140494253G>A' --source cbioportal \
  --gene BRAF --study msk_impact_2017 --profile msk_impact_2017_mutations \
  --sample-set msk_impact_2017_all --limit 3 \
  | jq '{status} + (.result | {study: .study.name, matching_granularity,
    examined_rows, observed_sample_count, selected_sample_count, more})'
