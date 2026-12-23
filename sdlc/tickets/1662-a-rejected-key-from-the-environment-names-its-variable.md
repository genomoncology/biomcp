# 1662 — A rejected key from the environment names its variable

Status: COMPLETE.
Landed: bda80e2d87431d9524bac29c43d54baff61bb628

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

## Where this stands

- **What changes:** when a publisher refuses a key that came from an environment variable, the reply names that variable. BioMCP notes where the key came from at the moment it picks one, and the note travels with the key.
- **What gets deleted:** nothing a user sees. The local refusal stops saying "your saved API key" for a key nobody saved.
- **What proves it:** `runner/rejected_key.rs`, for all four publishers with a key in the variable, in the settings and in both, and live runs of the built program.

**One file the ticket doesn't list:** `crates/biomcp/src/config.rs`. `configured_secret` there picks the settings key or the variable, and then drops which one it was. That is the cause.

Done. The report has the details and what was not run.

## Report

**The cause.** `configured_secret` in `crates/biomcp/src/config.rs` picked the settings key or the variable and returned only its value. `rejected_key.rs` then called every key on a person's own machine a saved one. Now the key itself carries the note that it came from its variable, set in `configured_secret` as the key is picked. Nothing reads the environment a second time.

**Every place a key can come from:**

| Key sent | Text |
| --- | --- |
| Local, from the settings | unchanged |
| Local, from the variable, including when the settings hold an empty key | names the variable |
| Local, both set | the settings key is the one sent, so its text is unchanged |
| Hosted, the caller's own | unchanged |
| Hosted, the server's own, from its settings or its variable | no text, as before |

The keys for ORCID, OncoKB and AlphaGenome have no rejected-key text, before or now. `key check` and `key remove` are unchanged.

**Red, then green.** The new tests on main's code: 16 passed and 6 failed. The five environment cases (NCBI has two, one for each of its refusal wordings) failed because the text said "your saved API key". The sixth, Semantic Scholar on a hosted server, was a fault in the new test: that source answers hosted callers only for academic use, which the test now declares. With the change all 22 pass. The tests for a local machine also check which key the publisher was sent, and that neither made-up key appears in the output.

**Live, with the built program and made-up keys, December 22, 2026.** NCBI, openFDA, NCI and Semantic Scholar each refused the key, and each reply named its own variable, with `reason: rejected` and exit code 4. With a second made-up key saved for NCBI as well, the reply was about the saved key. After `key remove ncbi` it named the variable, and with no key the article came back. When the runs ended, no file in the program's folders held either key.

**Other checks that pass:** lint, the ratchets, all recorded cases (2,170 passed, 2 left out by default), the fetch and adapter tests, the settings tests, `make site-build` and `scripts/check_docs.py`.

**Assumed.** The release note says "From 1.0.2". Change it if the next release has another number. `CHANGELOG.md` has no section for that release yet, so nothing was added there.

**Not run.** `make handoff-check`, on the PM's instruction.
