.DEFAULT_GOAL := landing-gate

# release/notices.py needs tomllib (Python 3.11+), and the build machine's
# python3 is 3.9. Run every Python step on the newest Python 3.11+ found, or on
# PYTHON=/path/to/python when given. When python3 itself is older, put a folder
# holding only a python3 link to the chosen Python first on PATH, so scripts that
# call python3 get it and no other tool on PATH changes.
PYTHON_FOUND := $(shell for p in $(if $(PYTHON),$(PYTHON),python3.13 python3.12 python3.11 python3); do \
	$$p -c 'import sys; sys.version_info >= (3, 11) and print(sys.executable)' 2>/dev/null \
	| grep . && break; done)
ifeq ($(PYTHON_FOUND),)
$(error no Python 3.11 or newer found$(if $(PYTHON), at PYTHON=$(PYTHON)); install one or run make PYTHON=/path/to/python3.11+)
endif
override PYTHON := $(PYTHON_FOUND)
export PYTHON
# macOS can put temporary files under /var, a symlink. The installer and replay
# cache require physical paths, and their tests compare paths across processes.
ifneq ($(strip $(TMPDIR)),)
export TMPDIR := $(shell $(PYTHON) -c 'import os; print(os.path.realpath(os.environ["TMPDIR"]))')
endif
ifneq ($(shell python3 -c 'import sys; print(sys.version_info >= (3, 11))' 2>/dev/null),True)
PYTHON_SHIM := $(CURDIR)/target/python-shim
$(shell mkdir -p "$(PYTHON_SHIM)" && ln -sf "$(PYTHON)" "$(PYTHON_SHIM)/python3")
export PATH := $(PYTHON_SHIM):$(PATH)
endif
BIOMCP_DEBUG = $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)/debug/biomcp

# A booking bounds the suite's worker pools. Floor fractional legacy bookings,
# and let callers choose fewer workers when a machine needs less contention.
CORE_BOOKING := $(if $(strip $(RELAY_JOB_CORES)),RELAY_JOB_CORES,$(if $(strip $(PM_JOB_CORES)),PM_JOB_CORES))
ifneq ($(CORE_BOOKING),)
override BIOMCP_JOB_WORKERS := $(shell $(PYTHON) -c 'import math,os; print(max(1, math.floor(float(os.environ["$(CORE_BOOKING)"]))))')
ifeq ($(BIOMCP_JOB_WORKERS),)
$(error $(CORE_BOOKING) must be a finite number)
endif
export BIOMCP_JOB_WORKERS
booked_workers = $(if $(strip $1),$(shell $(PYTHON) -c 'import sys; cap, workers = sys.argv[1:]; print(min(int(cap), int(workers)) if workers.isascii() and workers.isdecimal() and int(workers) > 0 else cap)' '$(BIOMCP_JOB_WORKERS)' '$(subst ','"'"',$1)'),$(BIOMCP_JOB_WORKERS))
override CARGO_BUILD_JOBS := $(call booked_workers,$(CARGO_BUILD_JOBS))
override RUST_TEST_THREADS := $(call booked_workers,$(RUST_TEST_THREADS))
override UV_THREADPOOL_SIZE := $(call booked_workers,$(UV_THREADPOOL_SIZE))
override GOMAXPROCS := $(call booked_workers,$(GOMAXPROCS))
override RAYON_NUM_THREADS := $(call booked_workers,$(RAYON_NUM_THREADS))
export CARGO_BUILD_JOBS RUST_TEST_THREADS UV_THREADPOOL_SIZE GOMAXPROCS RAYON_NUM_THREADS

# Each recipe may use the whole booking, so run prerequisites in series too.
.NOTPARALLEL:
endif
TEST_THREADS = $(if $(strip $(RUST_TEST_THREADS)),-- --test-threads $(RUST_TEST_THREADS))

.PHONY: landing-gate handoff-check full-suite plain-cli-build fmt lint ratchets test audit coverage unreached

landing-gate:
	+BIOMCP_LANDING_GATE=1 $(PYTHON) scripts/landing_gate.py

handoff-check:
	+BIOMCP_LANDING_GATE= $(PYTHON) scripts/landing_gate.py --handoff

full-suite:
	+$(PYTHON) scripts/landing_gate.py --full

# Keep these sequential even when the caller uses make -j.
# The landing gate runs script-tests and release-tests as stages of their own, chosen by the
# change's paths (1481); the full suite's docs-check runs both.
.PHONY: pre-job check-cheap proof tool-proofs changed-tool-proofs gate-stage-check
pre-job:
	+$(MAKE) --no-print-directory check-cheap
ifeq ($(BIOMCP_LANDING_GATE),1)
	+$(PYTHON) scripts/timed_stage.py mcp-interop $(MAKE) --no-print-directory mcp-interop
endif

LINT_GOALS = unused-dependencies check-no-default-features lint-workspace lint-rustdoc
GATE_DEDUP_VARS = BIOMCP_QUICK_CHECKED= BIOMCP_DOCS_CHECKED= BIOMCP_SHELL_CHECKED= BIOMCP_FMT_CHECKED= \
	BIOMCP_PLAIN_CLI_BUILT= BIOMCP_GRAMMAR_CHECKED= BIOMCP_SCHEMAS_MATCHED= \
	BIOMCP_REACH_CHECKED= BIOMCP_SKIP_README_CASES= BIOMCP_GATE_STATE=
CHECK_CHEAP_GOALS = $(if $(filter 1,$(BIOMCP_SHELL_CHECKED)),,shell-check) \
	$(if $(filter 1,$(BIOMCP_FMT_CHECKED)),,fmt) \
	$(if $(filter 1,$(BIOMCP_QUICK_CHECKED)),$(filter-out lint-workspace,$(LINT_GOALS)),$(LINT_GOALS) ratchets) value-proof

check-cheap:
ifneq ($(BIOMCP_DOCS_CHECKED),1)
	$(PYTHON) scripts/check_docs.py
endif
	+$(MAKE) --no-print-directory --keep-going -j1 $(CHECK_CHEAP_GOALS)

# The retained other-source value proofs rotted unseen while nothing ran them (1025).
.PHONY: value-proof
value-proof:
	cargo test --locked -p biomcp --test tools -- --other-source-value-proof "$$(mktemp -d)"

.PHONY: shell-check
shell-check:
	$(PYTHON) scripts/check_shell.py

# Plain cargo test reuses the cases build, where trials.py vendors and rebuilds every crate (0944).
TOOL_PROOFS = BIOMCP_TEST_PYTHON="$(PYTHON)" cargo test --locked -p biomcp --test tools -- --proofs

# Without PROOFS, the whole tooling-proof catalog.
proof: pre-job
	$(if $(strip $(PROOFS)),$(PYTHON) scripts/trials.py --target tools --proofs $(PROOFS),$(TOOL_PROOFS))

# The full suite runs every proof and the landing gate the proofs the branch changed, as
# scripts/changed_tool_proofs.py selects them;
# pre-job has already linted them (0944).
tool-proofs:
	$(TOOL_PROOFS) $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS))

changed-tool-proofs:
	$(PYTHON) scripts/changed_tool_proofs.py

gate-stage-check:
	$(PYTHON) -m unittest scripts.test_gate_stages scripts.test_quick_checks

plain-cli-build:
ifneq ($(BIOMCP_PLAIN_CLI_BUILT),1)
	cargo build --locked -p biomcp --bin biomcp --timings
else
	@test -x "$(BIOMCP_DEBUG)"
endif

fmt:
	cargo fmt --all -- --check

.PHONY: $(LINT_GOALS)
lint:
	+$(MAKE) --no-print-directory --keep-going -j1 $(LINT_GOALS)

check-no-default-features:
	cargo check --keep-going --locked -p biodata -p biomcp-types --no-default-features
	# The source conversions build and run without the fetch crate (1401).
	cargo clippy --locked -p biodata-convert-example --all-targets -- -D warnings
	! cargo tree --locked -p biodata-convert-example -e normal,build --prefix none | grep -q '^biomcp-fetch '

lint-workspace:
	cargo clippy --keep-going --workspace --all-targets --locked -- -D warnings

lint-rustdoc:
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --keep-going

ratchets: plain-cli-build
	cargo test --locked -p biomcp --test ratchets $(TEST_THREADS)

.PHONY: ratchets-proofs
ratchets-proofs: plain-cli-build
	cargo test --locked -p biomcp --test ratchets -- --ignored $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS))

test:
	cargo test --workspace --locked $(TEST_THREADS)

audit:
	cargo deny --locked check licenses advisories bans sources
	$(PYTHON) scripts/npm_audit.py

.PHONY: cases reach-check
# CASE_FILTERS holds the case runner selectors scripts/check_paths.py chooses: one per case folder
# a change can break, plus protocol when runner code changed. One cases invocation runs them all (1541).
cases:
ifneq ($(strip $(CASE_FILTERS)),)
	BIOMCP_CASE_FILTERS="$(CASE_FILTERS)" cargo test --locked -p biomcp --test cases $(TEST_THREADS)
else
ifeq ($(BIOMCP_LANDING_GATE),1)
	cargo test --locked -p biomcp --test cases -- --skip reach/ $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS))
	+$(PYTHON) scripts/timed_stage.py reach-check $(MAKE) --no-print-directory reach-check
else
ifeq ($(BIOMCP_REACH_CHECKED),1)
	cargo test --locked -p biomcp --test cases -- --skip reach/ $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS))
else
	cargo test --locked -p biomcp --test cases $(TEST_THREADS)
endif
endif
endif

reach-check:
	cargo test --locked -p biomcp --test cases reach/ $(TEST_THREADS)
	$(PYTHON) scripts/civic_reach.py --biomcp "$(BIOMCP_DEBUG)" --pinned

.PHONY: rights
rights:
	$(PYTHON) scripts/article_licenses.py
	$(PYTHON) scripts/test_article_licenses.py

LIBRARY_BIOMCP_SKIPS = $(if $(filter 1,$(BIOMCP_GRAMMAR_CHECKED)),--skip grammar::reference::reference_matches_grammar $(if $(wildcard site/astro.config.mjs),--skip grammar::reference_contract::))
LIBRARY_BIOMCP_ARGS = $(if $(strip $(RUST_TEST_THREADS) $(LIBRARY_BIOMCP_SKIPS)),-- $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS)) $(LIBRARY_BIOMCP_SKIPS))

.PHONY: library-tests
library-tests:
	cargo test --workspace --exclude biomcp --features biomcp-types/schema --locked $(TEST_THREADS)
	cargo test --locked -p biomcp --bin biomcp $(LIBRARY_BIOMCP_ARGS)

# The landing gate's share of library-tests: only the crates the branch changed (0914).
.PHONY: changed-library-tests
changed-library-tests:
	$(PYTHON) scripts/changed_library_tests.py

coverage: schema-shape-check
	sh scripts/coverage.sh run

.PHONY: schema-shape-check
schema-shape-check: docs-check library-tests
	cargo test --locked -p biomcp --test cases mcp-research/research-registry-projection-paths $(TEST_THREADS)
	cargo test --locked -p biomcp --test cases mcp-research/research-search-fetch-parity $(TEST_THREADS)

unreached:
	sh scripts/coverage.sh unreached

# Documented example calls must pass their tool schemas, configuration examples must run,
# and the first read must hold. A docs-only landing runs this without pre-job, so it builds the binary (1453).
.PHONY: first-read-check
first-read-check: plain-cli-build
	@status=0; \
	$(PYTHON) scripts/docs_recipes.py "$(BIOMCP_DEBUG)" || status=1; \
	$(PYTHON) scripts/check_docs.py --executable "$(BIOMCP_DEBUG)" $(if $(filter 1,$(BIOMCP_DOCS_CHECKED)),--examples-only) || status=1; \
	$(PYTHON) scripts/check_front_map.py "$(BIOMCP_DEBUG)" || status=1; \
	exit $$status

.PHONY: catalog-size
catalog-size: plain-cli-build
	@$(PYTHON) scripts/check_front_map.py "$(BIOMCP_DEBUG)" --catalog-size

# The docs and public-name check needs no build, so the handoff check and every landing run it,
# whatever paths the change touched (1453). Docs-tests run the docs check on copies of the real docs,
# and the path rule's own tests; script-tests and release-tests hold them at landing, and changes to
# the docs run them on their own when those stages do not run (1481).
.PHONY: docs-text-check docs-tests
docs-text-check:
	$(PYTHON) scripts/check_docs.py

docs-tests:
	$(PYTHON) scripts/test_docs.py
	$(PYTHON) -m unittest release.test_docs
	$(PYTHON) scripts/test_check_paths.py

.PHONY: docs-check
docs-check:
ifneq ($(wildcard site/astro.config.mjs),)
	+$(MAKE) --no-print-directory help-route-check
	cargo test --locked -p biomcp --bin biomcp grammar::reference_contract:: $(TEST_THREADS)
	cargo test --locked -p biomcp --test cases schema-discovery/help-examples -- --exact --ignored $(if $(strip $(RUST_TEST_THREADS)),--test-threads $(RUST_TEST_THREADS))
endif
ifneq ($(BIOMCP_SKIP_README_CASES),1)
	cargo test --locked -p biomcp --test cases readme/ $(TEST_THREADS)
endif
	cargo test --locked -p biomcp --bin biomcp grammar::reference::reference_matches_grammar $(TEST_THREADS)
	$(PYTHON) release/toolchain.py check
	$(PYTHON) release/tools.py
	$(GATE_DEDUP_VARS) $(PYTHON) -m unittest $(RELEASE_TEST_SUITES)
	+$(MAKE) --no-print-directory first-read-check
	+$(MAKE) --no-print-directory rights
	+$(GATE_DEDUP_VARS) $(MAKE) --no-print-directory script-tests
	$(PYTHON) -m unittest release.test_security

# Run the same script checks in the landing gate and standalone docs check. The landing gate runs
# them when the change's paths can break them (scripts/check-paths.json, 1481).
.PHONY: script-tests
script-tests:
	$(PYTHON) scripts/run_parallel.py \
		scripts/test_nightly_live_check.py \
		scripts.test_gate_stages scripts.test_quick_checks \
		scripts/test_trials.py \
		scripts/test_check_paths.py \
		scripts/test_source_capture.py \
		scripts/test_source_capture_plan.py \
		scripts/test_coverage.py \
		scripts/test_build_workers.py \
		scripts/test_installed_smoke_section.py \
		scripts/test_reply_diff.py \
		scripts/test_mcp_interop.py \
		scripts.test_npm_audit \
		scripts/test_docs.py \
		scripts/test_same_question_sweep.py \
		scripts/test_cache_process_load.py \
		scripts/test_linux_fixture_cache.py \
		scripts/test_weekly_reach_census.py \
		scripts/test_same_question_compare.py \
		scripts/test_civic_reach.py

# Release fixtures use local files, stubs and loopback servers.
RELEASE_TEST_SUITES = release.test_linux release.test_artifacts.ReleaseCommands \
		release.test_checks.SmokeSchema release.test_checks.OptimizedSmoke release.test_docs \
		release.test_gate \
		release.test_installer release.test_licenses release.test_mutations release.test_promotion release.test_publication \
		release.test_section release.test_source_revision release.test_toolchain release.test_tools release.test_windows \
		release.test_workflow release.test_workflow_contracts

.PHONY: release-tests
release-tests:
	unset BIOMCP_TEST_ARCHIVE_BOOTSTRAP BIOMCP_TEST_CLAUDE_INSTALL BIOMCP_TEST_PINNED_INSTALLER; \
		$(PYTHON) -m unittest $(RELEASE_TEST_SUITES)

.PHONY: mcp-interop
# Dependency setup uses pre-installed Node (or a verified cached fallback) and the worker's uv.
# Client sessions use the debug binary and a local replay.
mcp-interop:
	$(PYTHON) scripts/mcp_interop.py "$(abspath $(BIOMCP_DEBUG))"

.PHONY: release-linux
release-linux:
	sh release/linux.sh $(CONTAINER_ARGS)

.PHONY: release-artifacts
release-artifacts:
	sh release/matrix.sh $(CONTAINER_ARGS)

# The schedule runs both live checks and reports each one's failures (1415).
.PHONY: nightly-live-check live-commands same-question-sweep
nightly-live-check:
	+$(MAKE) --no-print-directory --keep-going live-commands same-question-sweep

live-commands:
	$(PYTHON) scripts/nightly_live_check.py $(LIVE_CHECK_FLAGS)

# Ask each question of the sweep several ways against live sources; fails when answers differ.
# Release qualification passes SWEEP_FLAGS=--release, which also fails every allow-listed group not accepted for release.
# One article way runs at a time, for NCBI's per-address limit; SWEEP_FLAGS='--pace JSON' sets the commands and count per provider.
same-question-sweep:
	$(PYTHON) scripts/same_question_sweep.py $(SWEEP_FLAGS) tests/same-question-sweep.json $(SWEEP_GROUPS)

# Run every published help example live, save its replies in tests/replies/help-examples, and
# trim the whole-bundle downloads to the rows the examples use.
.PHONY: help-examples-record
help-examples-record:
	BIOMCP_HELP_EXAMPLES=record cargo test --locked -p biomcp --test cases schema-discovery/help-examples -- --exact --ignored; \
		status=$$?; $(PYTHON) scripts/help_examples_trim.py && exit $$status

.PHONY: weekly-reach-census
weekly-reach-census:
	$(PYTHON) scripts/weekly_reach_census.py

.PHONY: source-capture
source-capture:
	$(PYTHON) scripts/source_capture.py --plan "$(PLAN)" --out "$(OUT)"

.PHONY: reference-check schema-check
reference-check:
	cargo test --locked -p biomcp --bin biomcp grammar::reference::reference_matches_grammar $(TEST_THREADS)

schema-check:
	$(PYTHON) scripts/schema_release.py --check-generation

# A 1.0.x build keeps every command, option and JSON field 1.0.0 had, and leaves 1.0.0's cache file
# readable (1654). tests/compatibility/1.0.0/ comes from its release commit; never regenerate it.
.PHONY: compatibility-check
compatibility-check:
	$(PYTHON) scripts/schema_release.py --same-major --baseline tests/compatibility/1.0.0/schema-baseline.json
	cargo test --locked -p biomcp --bin biomcp grammar::compatibility:: $(TEST_THREADS)

.PHONY: docs-generate
docs-generate: plain-cli-build
	cargo test --locked -p biomcp --bin biomcp grammar::reference::write_reference $(if $(strip $(RUST_TEST_THREADS)),-- --test-threads $(RUST_TEST_THREADS) --ignored,-- --ignored)
	$(PYTHON) scripts/docs_recipes.py "$(BIOMCP_DEBUG)" --write

# Read the site routes from HEAD by default. BIOMCP_DOCS_SITE_REF supports cross-branch checks.
.PHONY: help-route-check
help-route-check:
	cargo test --locked -p biomcp --bin biomcp grammar::reference::published_help_routes_exist -- --exact --ignored --nocapture

.PHONY: schema-generate schema-release-check schema-release-exact schema-baseline-cut schema-baseline-recut changed-schema-release-check
schema-generate:
	$(PYTHON) scripts/schema_release.py --generate

schema-release-check:
	$(PYTHON) scripts/schema_release.py
	BIOMCP_SCHEMAS_MATCHED= $(PYTHON) scripts/test_schema_release.py

# The tag workflow's share: the comparison, then generated schemas equal to the baseline byte for byte.
schema-release-exact:
	$(PYTHON) scripts/schema_release.py --exact
	BIOMCP_SCHEMAS_MATCHED= $(PYTHON) scripts/test_schema_release.py

# Once per release, before the tag: SOURCE_COMMIT is the main commit whose schemas the baseline holds.
schema-baseline-cut:
	$(PYTHON) scripts/schema_release.py --cut "$(SOURCE_COMMIT)"

# After the cut, on a ticket branch that changes a schema: cut again, naming the branch's merge base with main.
schema-baseline-recut:
	$(PYTHON) scripts/schema_release.py --recut

# The landing gate's share: the comparison runs only when the branch changed its inputs (0997).
changed-schema-release-check:
	$(PYTHON) scripts/schema_release.py --changed --with-tests

.PHONY: tensor-proto-check
tensor-proto-check:
	$(PYTHON) scripts/regenerate_tensor_proto.py --check

.PHONY: secrets
secrets:
	$(PYTHON) release/secrets.py history . --since "$(SECRET_SCAN_BASE)"

# This ancestor was covered by the retained j24209 full-history scan.
# Advance only after the replacement ancestor has passed secret screening.
SECRET_SCAN_BASE ?= $(shell cat release/secrets-main)
.PHONY: secrets-full
secrets-full:
	$(PYTHON) release/secrets.py history .

COLD_REPORT ?= $(CURDIR)/dist/cold-report.json

.PHONY: release-cold
release-cold:
	$(PYTHON) release/rehearse.py cold --report "$(COLD_REPORT)" -- $(CONTAINER_ARGS)

.PHONY: release-mutations
release-mutations:
	@test -n "$(MUTATION_REPORT)" || (echo 'Set MUTATION_REPORT to a job-owned stage report'; exit 1)
	$(PYTHON) release/rehearse.py mutation --report "$(MUTATION_REPORT)" -- $(MUTATION_ARGS)

.PHONY: workflow-lint
workflow-lint:
	actionlint

.PHONY: unused-dependencies
unused-dependencies:
	$(PYTHON) release/toolchain.py install-machete
	cargo machete

# Long suite: real-time and multi-process checks repeated under load, run at final
# release and for touched checks: make stress STRESS_ARGS="--only fetch/retries".
.PHONY: stress
stress:
ifeq ($(filter --list,$(STRESS_ARGS)),)
	mkdir -p target/stress
	cargo build --locked -p biomcp -p biomcp-fetch -p biomcp-query --bin biomcp \
		--test cases --test tools --test fetch --test query \
		--message-format=json > target/stress/build.jsonl
	cargo test --locked -p biomcp-fetch -p biomcp-query --lib --no-run \
		--message-format=json >> target/stress/build.jsonl
	cargo test --locked -p biomcp --bin biomcp --no-run \
		--message-format=json >> target/stress/build.jsonl
endif
	$(if $(strip $(ROUNDS)),ROUNDS="$(ROUNDS)") $(PYTHON) scripts/cache_process_load.py target/stress/build.jsonl $(STRESS_ARGS)

.PHONY: hosted-http-load
hosted-http-load:
	cargo test --locked -p biomcp --bin biomcp hosted_http_sync_load -- --ignored --nocapture

.PHONY: hosted-label-memory
hosted-label-memory:
	cargo build --locked --release -p biomcp --bin biomcp
	$(PYTHON) scripts/hosted_label_memory.py $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)/release/biomcp

.PHONY: hosted-surface-check
hosted-surface-check:
	$(PYTHON) scripts/trials.py --installed mcp-hosted/served-surface-and-source-policy mcp-parity/typed-hosted-catalog

.PHONY: civic-reach-census
civic-reach-census: plain-cli-build
	$(PYTHON) scripts/civic_reach.py --biomcp "$(BIOMCP_DEBUG)" $(CIVIC_REACH_ARGS)

.PHONY: site-build site-reference
site-build: plain-cli-build
	python3 release/toolchain.py check
ifneq ($(BIOMCP_GRAMMAR_CHECKED),1)
	cargo test --locked -p biomcp --bin biomcp grammar::reference::reference_matches_grammar $(TEST_THREADS)
endif
	test "$$(node --version)" = "v$$(python3 release/toolchain.py get node)"
	$(PYTHON) scripts/npm_sync.py --dir site --require node_modules/.bin/astro
	@(cd site && BIOMCP_SITE_BIN_DIR="$(abspath $(dir $(BIOMCP_DEBUG)))" npm run build && npm run test:installer); status=$$?; \
	if [ -n "$(SITE_REFRESH_ARCHIVE)" ]; then COPYFILE_DISABLE=1 tar -czf "$(SITE_REFRESH_ARCHIVE)" site/src/content/docs/answers site/dist; fi; \
	exit "$$status"

site-reference: docs-generate
	python3 release/toolchain.py check
	test "$$(node --version)" = "v$$(python3 release/toolchain.py get node)"
	$(PYTHON) scripts/npm_sync.py --dir site --require node_modules/.bin/astro
	@(cd site && BIOMCP_SITE_BIN_DIR="$(abspath $(dir $(BIOMCP_DEBUG)))" npm run reference && npm run answers); status=$$?; \
	if [ -n "$(SITE_REFRESH_ARCHIVE)" ]; then COPYFILE_DISABLE=1 tar -czf "$(SITE_REFRESH_ARCHIVE)" site/src/content/docs/reference site/src/content/docs/sources site/src/content/docs/answers site/src/data docs/reference/commands.md docs/reference/source-pacing.md docs/recipes.md skills/SKILL.md; fi; \
	exit "$$status"

.PHONY: site-live-check
site-live-check: plain-cli-build
	python3 release/toolchain.py check
	test "$$(node --version)" = "v$$(python3 release/toolchain.py get node)"
	$(PYTHON) scripts/npm_sync.py --dir site --require node_modules/.bin/astro
	cd site && BIOMCP_SITE_BIN_DIR="$(abspath $(dir $(BIOMCP_DEBUG)))" npm run examples -- --check

.PHONY: site-examples
site-examples: plain-cli-build
	$(PYTHON) scripts/npm_sync.py --dir site --require node_modules/.bin/astro
	@(cd site && BIOMCP_SITE_BIN_DIR="$(abspath $(dir $(BIOMCP_DEBUG)))" npm run examples -- $(SITE_EXAMPLES)); status=$$?; \
	if [ -n "$(SITE_REFRESH_ARCHIVE)" ]; then COPYFILE_DISABLE=1 tar -czf "$(SITE_REFRESH_ARCHIVE)" site/examples; fi; \
	exit "$$status"
