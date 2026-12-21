for cmd in "search adverse-event pembrolizumab" "search drug vemurafenib --source drugsfda" \
  "search pathway apoptosis" "search study melanoma"; do
  biomcp --offline $cmd | jq -c '{status,
    sources: [.sources[] | {source, state, reason}],
    next: [.next[]? | .args | join(" ")]}'
done
