biomcp sync fda-cdx > /dev/null
biomcp search diagnostic --source fda-cdx --biomarker BRAF --limit 3 \
  | jq -r '.result.items[] | .diagnostic'
