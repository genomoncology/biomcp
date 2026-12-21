biomcp get disease ORPHA:558 prevalence --source orphadata \
  | jq '.result.items[0] | {id, label, disorder_type,
    prevalence: [.prevalence[:3][] | {kind, class, geography,
      validation}]}'
