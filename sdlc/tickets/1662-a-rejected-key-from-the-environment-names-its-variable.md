# 1662 — A rejected key from the environment names its variable

Status: OPEN.

Worth: B, because someone whose key is refused follows our advice, nothing changes, and the next search fails the same way.

Reported by: the adversarial review of 1.0.1 on December 22, 2026, finding 5. Reproduced the same day with the 1.0.1 release program: with `NCBI_API_KEY=notarealkey000`, `get article 22663011` says "NCBI rejected your saved API key. Check it with `biomcp key check ncbi`, or delete it with `biomcp key remove ncbi`." `biomcp key remove ncbi` then reports `none`, because no key was saved.

Files: `crates/biomcp-fetch/src/rejected_key.rs`, `crates/biomcp-fetch/src/secret.rs`, `crates/biomcp-adapters/src/guidance.rs`, `crates/biomcp/tests/runner/rejected_key.rs`, `release/notes.md`

Milestone: the release after 1.0.1. Do not land it before 1.0.1 is published.

## Outcome

When a publisher rejects a key that came from an environment variable, the reply names the variable and says to correct or unset it.

PM decision, December 22, 2026: the text is ``NCBI rejected the API key in NCBI_API_KEY. Check it with `biomcp key check ncbi`, or correct or unset that variable.`` The same form serves openFDA, NCI and Semantic Scholar, each with its own variable. A key saved in the settings keeps today's text. If both are set, the text is about the one that was sent.

## Keeps

`reason: rejected`, the exit codes, the hosted service's texts, and the rule that no reply, log or saved file holds any part of a key.

## Proof

`runner/rejected_key.rs` covers all four publishers with a key from the environment, from the settings, and from both. The environment cases fail on main.

## Defers

Nothing.
