#!/usr/bin/env bash
set -euo pipefail

mode="${1:-focused}"
case "$mode" in
  live-fda)
    make plain-cli-build
    scratch="$(mktemp -d)"
    export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config"
    target/debug/biomcp sync fda-safety-signals || status=$?
    target/debug/biomcp search drug pneumonitis --source fda-safety-signals --limit 1
    exit "${status:-0}"
    ;;
  generate)
    make fmt schema-generate docs-generate
    git diff --binary | base64
    exit
    ;;
  focused|recheck) make fmt ;;
  witness) make fmt ;;
  *) exit 2 ;;
esac
if [[ "$mode" == focused ]]; then
  cargo clippy --locked -p biomcp --test cases --test tools -- -D warnings
fi

python3 scripts/trials.py mcp-parity/recent/skill-guide \
  --case-file drug/civic-evidence-maximum.yaml --case-file drug/civic-evidence-na.yaml \
  --case-file pathway/validation.yaml --case-file trial/sites/spaced-radius.yaml \
  --case-file disease/curation-title-prefix.yaml \
  --case-file article/search/europepmc-deadline-recovery.yaml \
  --case-file article/search/europepmc-deadline-typed.yaml \
  --case-file article/fulltext/broken-license.yaml \
  --case-file drug/safety-signals-quarter.yaml --case-file drug/safety-signals-archive.yaml \
  --case-file drug/civic-assertion-status.yaml --case-file organization/native-parameters.yaml \
  --case-file trial/distance.yaml --case-file diagnostic/pma-parent-summary.yaml

if [[ "$mode" != witness ]]; then
  python3 scripts/trials.py mcp-parity/typed-hosted-catalog mcp-parity/compact-typed-schemas \
    --case-file variant/civic-evidence-status.yaml --case-file drug/civic-claim-page-next.yaml \
    --case-file pathway-sections/all.yaml --case-file diagnostic/pma.yaml \
    --case-file drug/fda-safety-signals.yaml --case-file drug/fda-safety-signals-seed.yaml
  cargo test --locked -p biomcp --test ratchets
  make catalog-size schema-release-check
  cargo test --locked -p biomcp --bin biomcp grammar::reference::reference_matches_grammar
fi
