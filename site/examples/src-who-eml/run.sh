biomcp get drug imatinib --source who-eml \
  | jq '{status, name: .result.identity.name,
    listings: [.result.listings.data.records[]
      | {list, section, indication, added}]}'
