(
  dir=$(mktemp -d) && cd "$dir" || exit 1
  echo '{"formatt": "md"}' > typo.json
  biomcp key list --config typo.json | jq
  echo "exit code ${PIPESTATUS[0]}"
)
