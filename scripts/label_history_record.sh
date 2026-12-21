#!/usr/bin/env bash
# Record one label-history call live and print its replay folder, label PDFs already replaced by
# synthetic PDFs of the reader's text (tests/replies/drug/label-history-README.md), as a base64
# tar between BEGIN and END lines, so a pm job on any machine hands the fixture back in its log.
# Usage: scripts/label_history_record.sh BIOMCP_ARGS...
set -euo pipefail
cargo build --locked -p biomcp --bin biomcp
bin="${CARGO_TARGET_DIR:-target}/debug/biomcp"
work="$(mktemp -d)"
mkdir -p "$work/replay" "$work/text"
"$bin" --record "$work/replay" --format json "$@" > "$work/reply.json" || true
cat "$work/reply.json"
parent=$$
for f in "$work"/replay/drugsfda/*.bin; do
  [ -e "$f" ] || continue
  { printf '400\n'; cat "$f"; } | "$bin" __pdf-read 1073741824 21 "$parent" | tail -n +2 > "$work/text/$(basename "$f").txt"
done
python3 scripts/label_history_fixtures.py "$work/text" "$work/replay"
echo BEGIN-FIXTURE
tar -C "$work/replay" -czf - . | base64
echo END-FIXTURE
