# CLIG review: biomcp 1.0.0 candidate

## Grade

**F (capped). Uncapped: D, 40 of 75 points, 53%.**

The cap: every error goes to standard output and nothing ever goes to standard error. Usage errors, unknown commands, bad config and failed sources all print a `biomcp.error/5` or `status:"failed"` JSON envelope on stdout, so `x=$(biomcp ...)` always captures the error. Criterion 2 at 0 also caps the grade at D, and three criteria at 0 cap it at B. No failure exits 0.

This is a deliberate agent-first design (`sdlc/decisions/what-does-a-command-print.md`, `who-is-biomcp-for-and-what-does-it-do.md`). Those decisions set JSON as the default but never say which stream errors use. Whether to move errors to stderr is a product decision for Ian, and it's cheapest to make before 1.0.

## Snapshot

- Command: the 1.0 candidate build. `--version` prints `biomcp 1.0.0`, and `version --verbose` shows commit f7ac21c53bd33567a78954132eb5f282792930d4 and target x86_64-unknown-linux-gnu.
- Source read: detached worktree of origin/main 7d057d9f0. The four commits after the candidate change no code under `crates/`.
- Platform: Linux 6.17, 2026-12-02. Runs used `env -i` with an empty scratch HOME, `</dev/null`, and stdout and stderr captured separately. `script` supplied a terminal.
- Backends: about 10 light live reads (HGNC, ctgov, PubMed). A closed proxy (`http://127.0.0.1:1`) stood in for a network failure, and a black-hole proxy (10.255.255.1) held a request open for the signal checks. No syncs were run.

## Criteria

| # | Criterion | Score | Evidence | Fix (breaking or additive) |
|---|---|---|---|---|
| 1 | Exit codes | 2 | Documented table 0-5, and every class matched: success 0, `get gene NOTAREALGENEXYZ` 1, usage 2, closed proxy 4, bad `--config` 5. Partial batches exit 0, as documented. Surprises: `skill catalog` (an unknown name) exits 5 "local failure" instead of 1 or 2, and `skill install /proc/nope` exits 5. | Map an unknown skill to 1 or 2 (breaking, minor) |
| 2 | Stdout for output, stderr for messages | **0** | Stderr was 0 bytes on every JSON or Markdown failure. Example: `biomcp gte gene BRAF` gives exit 2 with `{"schema":"biomcp.error/5","status":"usage",...}` on stdout. `--format md` prints `# Error` on stdout. Only `skill` errors use stderr (`biomcp: unknown skill: ...`). | Send `biomcp.error` envelopes (usage and local) to stderr and leave stdout empty (breaking; Ian decides) |
| 3 | Help on request | 3 | `-h`, `--help`, `help get`, `get --help`, and `--format md get gene -h` (flag before) all go to stdout and exit 0 | none |
| 4 | Concise help when arguments are missing | 1 | Bare `biomcp` prints the full 7 KB JSON catalog and exits 0. `biomcp get` gives a JSON error with `valid_values`, no usage line and no help pointer. `get gene` points to `help get gene`, on stdout. | Print a usage line plus "try --help" (additive) |
| 5 | Examples and links in help | 2 | Each main subcommand shows examples (`help get gene`, `search trial`, `variant`). No help page except `serve` links to the web docs or a support path. Root help opens with a dense source catalog (`get adverse-event,search adverse-event;age(vaers),...`) and has no usage line or description. | Add a docs and issues link and a one-line description to root help (additive) |
| 6 | Corrections for mistakes | 2 | Typos get a help pointer (`get gen` gives `help get gene`; `serach` gives `help search`), but the message never names the typo. An unknown flag lists every valid option but not the closest one. Retired forms mostly work (`--ranking-mode` and `drug adverse-events` explain themselves; `gene BRAF` suggests `get gene <gene>`). Some suggestions are wrong: `search all` suggests `help search pgx`, `cache clear` suggests `help search` (should be `store clean`), and `biomcp BRAF` suggests `help trial`. | Echo the bad token, rank one nearest match, and map `cache clear` to `store clean` (additive) |
| 7 | Docs in and out of the terminal | 2 | `docs/reference/commands.md` is generated from the grammar, and `help` works offline. There are no shell completions and no man page. | Generate completions from clap (additive) |
| 8 | Human by default, machine on request | 2 | JSON is the default even on a terminal (help too). The JSON is stable and versioned, with `biomcp schema <id>`. The Markdown view is a generic dump: sections in alphabetical order (`## Next` before `## Result`), heading levels that jump (`### Items` then `# BRAF` then `######`), and duplicate table columns in `search trial` (`Items`, `Total`, `Date` and `Kind` each appear twice) | Fix Markdown section order and column names (additive) |
| 9 | Quiet mode | 0 | No `-q` or `--quiet`; `-q` means `--query` on `search article`. The program writes no progress, so there's little to hide. | Leave `-q` free; low priority |
| 10 | Color only on terminals | 3 | No escape codes on a terminal, in a pipe, or in md or JSON. Because there's no color at all, `NO_COLOR` and `TERM=dumb` are moot. | none |
| 11 | Error messages | 1 | These don't say what to change or hide the user's input: bad `--config` (missing or malformed) gives `option:"config.json"`, "local configuration, cache or recording failed", with no path and no cause. Empty `key set` stdin gives "expected a supported command with checked arguments". `skill install /proc/nope` gives "No such file or directory (os error 2)" with no path. Unknown commands never echo the token. Good: `--status bogus` lists valid values, and retired flags explain themselves. | Name the value, the path and the fix in each message (additive) |
| 12 | Flag conventions | 1 | Naming is mixed: `--source_pacing`, `--http_max_calls` and `--http_max_connections` use underscores, while every other flag uses kebab-case. `-q` means `--query` (it conventionally means quiet). There's no `-V`. Booleans take `[=true/false]`, which is fine, and flag order is free. | Rename to `--source-pacing` and the like, and drop `-q` (breaking) |
| 13 | Files and stdin | 1 | Only `key set` reads stdin. `get gene -` sends `-` to HGNC as a gene and exits 1. There's no batch-from-file or stdin input. | Optional, for agents; low priority |
| 14 | Secrets | 3 | No secret flags (`key set oncokb SECRET` is refused without echoing the value). Input comes from a hidden prompt on a terminal or from stdin. `config.json` is mode 0600, `key list` shows names and origins only, and `tests/runner/credential_containment.rs` guards this. | none |
| 15 | Interactivity | 1 | `serve` on a terminal waits silently with no notice (stdout and stderr empty after 3 s). `key set` prompts `API key:` on a terminal, which is good. | Print a one-line stderr notice when `serve` stdin is a terminal (additive) |
| 16 | Consistency across subcommands | 1 | `skill` ignores `--format json` and prints Markdown or plain text. `skill` errors are plain text on stderr while everything else is JSON on stdout. `version` is plain text. `search article` has both a positional TEXT and a `-q/--query` alias, which breaks "one spelling per idea". | Make `skill` follow `--format` and the error envelope (breaking, minor) |
| 17 | Validate early | 1 | `get gene BRAF bogussection` treats `bogussection` as a second gene, queries the sources, and exits 0 `partial`. `get gene -` queries HGNC. Enum values, `--offline=maybe` and config files are checked before any network call. | Reject inputs that look like flags or `-` (additive) |
| 18 | Responsiveness and progress | 0 | The first `get gene BRAF` in a clean HOME took 6.5 s (bundle fetch) with nothing on stderr. Warm calls take 0.03 to 0.3 s. | Print a terminal-only stderr spinner or note for bundle fetches over about 1 s (additive) |
| 19 | Signals | 2 | SIGINT in flight under a default disposition ends the process at once by the signal (shell sees 130), with no message. There's no signal handler in `crates/` and no test. TERM gives 143. | Optional message, and a test (additive) |
| 20 | Pipes and streaming | 2 | `schema biomcp.gene-cards/14` (120 KB) piped to `head -1` exits 0 0 with an empty stderr (`output.rs` swallows EPIPE). Every reply ends in a newline, and JSON is one compact object per call. There's no stdin data, so the trickle-input check is N/A. | none |
| 21 | Future-proofing | 2 | Schemas carry versioned IDs with `make schema-release-check` against a baseline. No prefix matching (`sear` and `--form` are rejected). Release notes and `upgrade.md` list 0.9 changes, and many retired forms say what to use instead, though not all (see 6). Entity-first rewriting (`gene get BRAF`) is a partial catch-all to watch. | Fix the gaps in 6 (additive) |
| 22 | Config and environment | 1 | XDG config, and a flag beats config (`--format json` over `"format":"md"`). No environment variables for per-run settings (format, offline, config path, fresh). Keys and proxies do honor the environment. Help doesn't list variables beside flags. | Add `BIOMCP_CONFIG` and `BIOMCP_FORMAT` and the like (additive) |
| 23 | Version | 2 | `--version` gives `biomcp 1.0.0`, exit 0, offline. `-V` is a usage error, exit 2. | Add `-V` (additive) |
| 24 | Naming and distribution | 2 | Short lowercase name, one binary, `uv tool install biomcp-cli` or `install.sh`. Removal is described only as "use the package manager". | Write `uv tool uninstall biomcp-cli` (additive) |
| 25 | Analytics | 3 | No telemetry in `crates/` or the docs | none |

## Top fixes, ranked by harm

1. **Errors on stdout (criterion 2).** A script or agent that runs `x=$(biomcp …)` and checks only for output treats an error envelope as an answer. Option A: write usage and local `biomcp.error` envelopes to stderr and leave stdout empty. Keep source-failed replies (exit 4) on stdout, since they carry a structured partial result. Option B: keep the current behavior and write it down as the contract. A is breaking for MCP-less agents that parse stdout, but Ian has ruled no compatibility promises (`does-biomcp-keep-old-names-and-formats-working.md`), so 1.0 is the cheap moment. Recommend A. **Blocking 1.0, pending Ian's decision.**
2. **Inputs that should be refused reach the network (criterion 17).** `get gene BRAF bogussection` exits 0 `partial`, so a script that checks `$?` treats a typo as success. **Polish** (the partial status is documented).
3. **Flag naming (criterion 12).** `--source_pacing` and `--http_max_*` use underscores, and `-q` means query. Renaming after 1.0 breaks scripts. **Blocking 1.0** (cheap now, breaking later).
4. **Error messages hide the cause (criterion 11).** Config, `key set` and `skill install` messages leave users stuck. **Polish.**
5. **`skill` doesn't match the other commands (criteria 1 and 16).** It ignores `--format`, uses its own error channel, and exits 5 for a lookup miss. **Polish.**
6. **Silent first-call bundle fetch, and `serve` silent on a terminal (criteria 15 and 18).** **Polish.**
7. Missing-argument usage line, a root-help description and links, `-V`, completions, and corrected retired suggestions (criteria 4, 5, 6, 7 and 23). **Polish.**

## Keep

- Distinct, documented exit codes 0-5, with a partial result at 0.
- Quiet EPIPE handling, and a newline at the end of every reply.
- No color or escape codes anywhere.
- Secrets only through a hidden prompt or stdin, a 0600 config, values never echoed, and a containment test.
- No prefix matching. Versioned schema IDs, `biomcp schema`, and the baseline check.
- Retired 0.9 forms answer with `usage.retired` and what to use instead.
- Help that works in every placement and never touches the network.

## Not checked

- A second SIGINT during cleanup (there's no handler, so it's moot) and SIGINT during `sync` or store writes (no bulk sync was allowed). Criterion 19 is provisional.
- Trickle stdin and input without a final newline (no command reads data from stdin), so those parts of criterion 20 are N/A.
- Windows and macOS behavior.
- A full sweep of `--help` for every subcommand. Eight main pages were sampled.
- One reporting gap: the key check stored a fake OncoKB key in the scratch HOME, and later `get gene BRAF` calls returned OncoKB fields. Some of those reads may therefore have sent that fake key to OncoKB. It didn't affect the grading.
