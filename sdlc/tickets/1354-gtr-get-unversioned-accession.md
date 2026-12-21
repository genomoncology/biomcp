# 1354 — gtr-get-unversioned-accession

Status: COMPLETE.
Landed: be0cc9fe3dd07f67b1f1deb6e1efaeb06df8eec4

Milestone: 10

## Outcome

`get diagnostic GTR000500168 --source gtr` (an accession without its version) either resolves to the current version and says so, or refuses with a message that says the GTR accession needs its version and gives a runnable `next` with the current one.

## Why

On main c010d5be4 over MCP, `diagnostic {"action":"get","get":{"id":"GTR000500168","source":"gtr"}}` returns `usage.arguments` with "error.option is not accepted with the other options as given; valid_values names every option involved" and `valid_values: ["id","--source"]`. Both options are present and valid, so the message names no fix, and the only `next` is `help get diagnostic`. Agents and people normally copy GTR accessions without the version.

## Proof

- Proof: a regression witness on c010d5be4 for the unversioned accession on CLI and MCP.
- Proof: an outside-in case where the unversioned accession produces the new reply, and the versioned case is unchanged.
- Proof: focused checks through `pm job`.

## Starts from

- Starts from: the GTR get route and its identity check; ticket 1350 for GTR version status.

## Keeps

- Keeps: 1350's non-current status reporting; exact versioned gets.

## Changes

- Changes: the GTR get reply for unversioned accessions.
