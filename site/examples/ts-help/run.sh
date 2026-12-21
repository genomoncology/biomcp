biomcp --help | jq '{status, schema}'
echo "exit code ${PIPESTATUS[0]}"
biomcp -h | jq .status
biomcp
biomcp help get gene | jq '{status, command: .result.commands[0].command}'
