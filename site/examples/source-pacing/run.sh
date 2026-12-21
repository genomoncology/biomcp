biomcp --source-pacing '{"ncbi-eutils": {"rate": {"requests": 1, "seconds": 2}}}' \
  search article BRAF --limit 1 \
  | jq -c '{status, sources: [.sources[] | {source, state}]}'
