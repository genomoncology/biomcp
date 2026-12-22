# 1656 — A rejected key is named in the reply

Status: COMPLETE.
Landed: 2ae93aff1bd64e2703b45c3d540f315f48fbb95a
Kind: bug.
Milestone: 1.0.1.
Worth: B, because a person who mistypes a key or lets it expire loses all of PubMed, and neither they nor their AI app is told why.
Reported by: the maintainer's own test on the live site, December 22, 2026. A dummy NCBI key was saved on the account page, and every PubMed question then failed without a word about the key.
Found in: 1.0.0.
Files: crates/biomcp-adapters/src/key_check.rs, crates/biomcp-adapters/src/guidance.rs, crates/biomcp-query/src/status.rs, crates/biomcp-query/src/health.rs, crates/biomcp/src/mcp/hosted.rs, crates/biomcp/tests/runner/key_check.rs, release/notes.md

## Outcome

When a publisher rejects the person's key, the reply says that the saved key was rejected, names whose key it is, and says to check or delete it.

## Evidence

Released 1.0.0, December 22, 2026, with made-up keys of a realistic length:

| Key | Command | The publisher says | BioMCP says |
| --- | --- | --- | --- |
| NCBI | `search article KRAS --limit 1` | HTTP 400, `API key invalid` | `bad-reply` |
| openFDA | `get drug imatinib label` | HTTP 403, `API_KEY_INVALID` | `rejected` |
| NCI | `search trial --condition C3224 --source nci --limit 1` | HTTP 401, `Forbidden` | `rejected` |

No reply mentions a key. The same PubMed search without a key works.

## Cause

NCBI repeats the key in its error. `contain_response` in `crates/biomcp-fetch/src/containment.rs` rightly blocks any reply that holds the key, so the reason becomes `bad-reply`. For the other two the status is known, but `notices` in `crates/biomcp-adapters/src/guidance.rs` is given only the reason.

`biomcp key check` already tells these cases apart in `crates/biomcp-adapters/src/key_check.rs`.

## Decisions

- PM decision 2026-12-22: move the test for a rejected key into one function that `key check` and ordinary replies both use. Don't write it twice.
- Add a notice to the source's entry. Hosted, it points to the account settings. Locally, it names `biomcp key check` and `biomcp key remove`.
- Say it only when a key was sent. A refusal without a key keeps today's reply.
- For NCBI, the reason becomes `rejected`, which is what happened. Add no new reason.
- Cover NCBI, openFDA and NCI. Cover another keyed source only if the same function already does.

## Keeps

- The key never appears in a reply or a log. The guard in `containment.rs` stays as it is.
- An NCBI reply that fails for any other cause is still `bad-reply`.
- A saved older answer is still used where it is today.

## Proof

- A replay of each publisher's refusal gives the notice, for a local and a hosted call. Each lacks it today.
- The same refusal with no key set gives no notice.
- No reply in these cases contains the key.
- One live PubMed search with a made-up key shows the notice.

## Report

Built December 22, 2026.

One function, `refusal` in the new `crates/biomcp-fetch/src/rejected_key.rs`, decides whether a publisher refused the key. It runs before the guard withholds the body and keeps only fixed words. `key check`, ordinary replies and `health` all read its result. `containment.rs` is unchanged.

What the source's entry now shows for a rejected key:

| Key | Reason | Locally | Hosted |
| --- | --- | --- | --- |
| NCBI | `rejected`, was `bad-reply` | NCBI rejected your saved API key. Check it with `biomcp key check ncbi`, or delete it with `biomcp key remove ncbi`. | NCBI rejected your saved API key. Check or delete it in your account settings. |
| openFDA | `rejected`, as before | The same, with openFDA and `openfda` | The same, with openFDA |
| NCI | `rejected`, as before | The same, with NCI and `nci` | The same, with NCI |

Semantic Scholar gets the notice too, because `key check` already covered it with the same test.

### Proof

- `crates/biomcp/tests/runner/rejected_key.rs` serves each publisher's refusal over TLS to the real program, locally and hosted. At 4ff499ff6, before the fix, all 8 of its publisher cases failed on the missing notice. At 25ff5328d all 16 `source-key-check` cases pass.
- The same tests show that no notice appears when no key is sent, that another NCBI error which repeats the key is still `bad-reply`, and that the key is in no output.
- Live on 25ff5328d, with made-up keys and empty home folders, all three publishers gave the wording above, locally and hosted. The same hosted calls without a key replied as before.
- The handoff check on 25ff5328d failed: 2,089 cases passed and 2 failed, `drug-purple-book/every-shipped-name` and `mcp-http/framing-resource-deadlines-and-shutdown`. The first ran out of a 10-second wait for its turn. In the second, a connection the limit should have refused got through. Neither uses a key, and both pass when run alone on the same code, so load on the shared machine is the likely cause. That is not proven, and the full check was not repeated.
- That failure stopped the check before its last two stages, so they were run separately and pass: the library tests of the four changed crates (615 and 29) and the site build.

### Fixed in review

Hosted callers share saved article searches. If NCBI refused one caller's key and a saved summary answered instead, that caller's notice was saved with the shared page, and another caller who opened the page saw it. `crates/biomcp-query/src/article/page.rs` now leaves the notice out of the saved page. The new test `source-key-check/rejected-in-reply/shared-page` failed before the fix and passes after it.

### Choices and limits

- NCBI has two wordings: `API key invalid`, and `API key not wellformed` for a key of the wrong shape. Both count as rejected. `key check` still reports both as `API key invalid`.
- If a hosted server's own key is rejected, the caller sees no notice, because it isn't their key and they can't change it. For NCBI the reason still becomes `rejected`.
- NCBI answered HTTP 500 to one made-up key of 36 characters with dashes in it. BioMCP then says `unavailable`, as before.
- `key check` now looks for a refusal only in 4xx replies. All three publishers refuse with one.
- A key set by environment variable gets the same words, though `biomcp key remove` can't unset the variable.
- When another source's search looks up licenses at PubMed, a rejected NCBI key there still shows only as unchecked licenses.
