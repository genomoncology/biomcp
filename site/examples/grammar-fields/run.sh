biomcp search trial --condition melanoma --limit 2 --fields nct_id,title \
  | jq '{status, fields, items: .result.items,
    next_keeps: .next[0].args[0]}'
biomcp get trial NCT06887088 locations --fields facility,city \
  | jq -c '{status, fields,
    first_rows: [.. | objects | select(has("facility"))][:2]}'
