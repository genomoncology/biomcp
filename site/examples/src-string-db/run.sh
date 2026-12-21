biomcp get protein P15056 interactions --section-limit 3 \
  | jq '.result.items[0].sections.interactions | {state, source}
    + (.data | if type == "object" then
        with_entries(select(.value | type != "array" and type != "object"))
        + {first: ([.[] | arrays][0][:3])}
      else {} end)'
