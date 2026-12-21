for name in daraxonrasib RASONQUE; do
  rc=0
  biomcp search adverse-event "$name" --limit 3 \
    | jq -c --arg name "$name" \
      '{name: $name, status, total: .page.total, state: .sources[0].state}' || rc=$?
  case "$rc" in
    0|1) ;;
    *) exit "$rc" ;;
  esac
done
