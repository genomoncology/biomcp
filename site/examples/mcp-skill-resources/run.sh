{
  jq -nc '{jsonrpc: "2.0", id: 1, method: "initialize",
    params: {protocolVersion: "2025-06-18", capabilities: {},
      clientInfo: {name: "demo", version: "1"}}}'
  jq -nc '{jsonrpc: "2.0", method: "notifications/initialized"}'
  jq -nc '{jsonrpc: "2.0", id: 2, method: "resources/list"}'
  jq -nc '{jsonrpc: "2.0", id: 3, method: "resources/read",
    params: {uri: "skill://biomcp-research/SKILL.md"}}'
} | biomcp serve \
  | jq -c 'if .id == 2 then {resources: (.result.resources | length),
      first: [.result.resources[:3][].uri]}
    elif .id == 3 then {read: .result.contents[0].uri,
      mime: .result.contents[0].mimeType,
      starts: (.result.contents[0].text | split("\n")[0])}
    else empty end'
