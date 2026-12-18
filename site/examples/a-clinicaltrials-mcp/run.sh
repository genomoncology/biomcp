jq -c . messages.json | biomcp serve \
  | jq 'def cut: if length > 52 then .[:52] + "…" else . end;
    select(.id == 2) | .result.structuredContent.result.items[]
    | {nct_id, status, title: (.title | cut)}'
