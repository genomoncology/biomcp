biomcp get gene BRAF pathways constraint \
  | jq '.result.items[0] | {status, symbol: .answer.gene.symbol,
    sections: (.sections | map_values({source, state,
      total: (.data.total // null)}))}'
