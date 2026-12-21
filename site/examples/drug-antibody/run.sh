for name in trastuzumab Herceptin; do
  biomcp get drug "$name" | jq -c '{typed: .result.header.name_resolution.input,
    id: .result.header.id, name: .result.header.name,
    type: .result.header.type}'
done
