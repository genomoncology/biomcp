biomcp get drug hydrocortisone \
  | jq '{status, id: .result.header.id, name: .result.header.name,
    name_resolution: (.result.header.name_resolution
      | {input, ranking, total, reason})}'
