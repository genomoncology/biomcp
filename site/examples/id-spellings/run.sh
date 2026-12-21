biomcp get trial nct04303780 \
  | jq -c '{typed: "nct04303780", id: .result.items[0].card.id.id}'
biomcp get article PMID:21639808 \
  | jq -c '{typed: "PMID:21639808", pmid: .result.items[0].answer.card.pmid}'
biomcp get disease MONDO_0005105 \
  | jq -c '{typed: "MONDO_0005105", id: .result.returned_id}'
biomcp get variant RS113488022 \
  | jq -c '{typed: "RS113488022",
    ids: ([.result.candidates[].identity.ids[0]] | unique)}'
