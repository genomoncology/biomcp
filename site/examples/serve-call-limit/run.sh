biomcp help serve | jq -r '.result.commands[0].arguments[]
  | select(.name == "--http-max-calls" or .name == "--http-max-connections")
  | "\(.name): \(.description)"'
