biomcp search diagnostic --source fda-cdx --biomarker KRAS --limit 20 \
  | jq -r 'def cut: if length > 24 then .[:24] + "…" else . end;
    "rows: \(.page.total)",
    (.result.items[]
    | [(.diagnostic | cut),
    (.drug | cut),
    (.indication | cut)] | @tsv)'
