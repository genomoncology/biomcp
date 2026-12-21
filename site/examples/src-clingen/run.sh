biomcp get gene FGF23 clingen \
  | jq '{status, sources: [.sources[] | {source, state, reason}]},
    (.result.items[0].sections.clingen.data.actionability.pediatric.curations[0]
      | {report_url, early_rule_out})'
