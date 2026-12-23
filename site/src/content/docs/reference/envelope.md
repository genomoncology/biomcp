---
title: Reply envelope
head:
  - tag: title
    content: "BioMCP reply fields: status, sources and errors"
description: The exact values a BioMCP reply can use for its status, source
  state, failure reason, reuse terms and error code.
goal: Look up the exact values of the fields every BioMCP reply carries.
reader: A developer or agent parsing BioMCP JSON
kind: reference
verified: 2026-12-21
---

Every BioMCP reply is one JSON object. Data replies carry `schema`, `status`, `query`, `result`, and `sources`. Pages can add `page`. Replies include `next` when a follow-up command is available. Errors carry `schema` `biomcp.error/5`, `status` and `error`. The values below come from the reply schemas; `biomcp schema ID` prints a full schema. [Results](/results/) explains how to read them.

## status

Overall command outcome. Values: `complete`, `partial`, `absent`, `failed`. Error replies use `usage`, `local`, `expired`.

| Status | Meaning | Exit code |
| --- | --- | --- |
| `complete` | Every source the command needed answered, or was skipped on purpose (turned off, no key, out of scope), and nothing asked for is marked missing. | 0 |
| `partial` | There is an answer, but part of it is missing or may be out of date. A source failed, answered from an older local copy (`stale`) or is still downloading (`syncing`), or a requested section or row could not be read. The `incomplete` list says where each gap is. A partial reply can name no failed source at all. | 0 |
| `absent` | The sources answered and found no record for the input. A search never returns `absent`; an empty search is `complete` with no rows. | 1 |
| `failed` | No source the command needed answered. Each one failed or was skipped, or a lookup failed so a miss could not be confirmed. | 4 |

## How status is decided

**Search.** A search is `failed` when no source it asked answered. It is `partial` when a source failed, answered from a stale copy or is still syncing, or when rows a source sent were refused. It is also `partial` when it widens a drug name and the lookup of the drug's other names was turned off, skipped or could not finish, or when a drug or gene name fits several records, because records filed under other names may be missing. Otherwise it is `complete`, even with no rows. Any other source that was skipped on purpose does not change the status, so read `sources` as well.

**Read of one record.** A `get` is `complete` when the record was found and every requested section was read. It is `partial` when the record was found but a requested section was `skipped` or `unavailable` (its source turned off, a key missing, or the link to that source not found), when a source failed, is stale or is syncing, or when the reply says other data exists that this answer does not hold, such as other labels that carry a section the chosen label lacks. A section that does not apply, or an empty answer from a source that answered, still allows `complete`.

**Nothing found.** A read that finds no record is `absent` when every source answered that it has none. It is `failed` when a lookup failed, used stale data or was still syncing, because then the miss is not confirmed. A source turned off, without a key, or out of scope does not by itself turn a miss into a failure.

**Several IDs.** A `get` with several IDs lists the IDs no source found in `absent`. It is `complete` when it read the requested data for the rest, `partial` when any of them is partial or failed, `absent` (exit code 1) when every ID is missing, and `failed` when every ID failed.

**The `incomplete` list.** A `partial` reply carries `incomplete`: one entry for each gap, with the `source`, a `reason` or problem `code` when one is known, and `at`, a JSON pointer to the place in the reply that holds the detail, such as `/sources/1`.

## sources[].state

State of a source actually asked by the command. Values: `ok`, `stale`, `syncing`, `failed`, `skipped`.

| State | Meaning |
| --- | --- |
| `ok` | The source answered. |
| `stale` | The source answered from an older local copy. |
| `syncing` | The source reads a local copy that is still downloading. The reply's `next` list names the `sync` command. |
| `failed` | The source gave no answer, either because it failed when asked or because BioMCP could not ask it, as with `--offline`. The `reason` says why. |
| `skipped` | BioMCP did not ask the source, because of your settings or a missing key. The `reason` says why. |

## sources[].reason

Why a source could not supply data.

| Reason | Meaning |
| --- | --- |
| `not-found` | The requested record was not found. |
| `not-open` | The public bucket does not hold an open text record. |
| `not-pdf` | Publisher response is not a PDF. |
| `unsupported` | The local reader does not support the file or container format. |
| `too-large` | The response exceeds an explicit reader resource bound. |
| `rate-limited` | The source limited the request rate. |
| `local-quota` | The local source quota refused admission without a network request. |
| `unavailable` | The source was unavailable. |
| `tls` | Platform or configured certificate verification failed. |
| `proxy` | Connecting to or negotiating the configured proxy failed. |
| `rejected` | The source rejected the request. |
| `bad-reply` | The reply could not be used. |
| `deadline-exceeded` | The request exhausted its deadline. |
| `offline` | Network access was disabled. |
| `no-key` | A required credential was absent. |
| `disabled` | The source was disabled. |
| `syncing` | The source data was being synchronized. |
| `no-join-id` | Identity lacks the identifier required to join this source. |
| `out-of-scope` | The selected dataset does not cover this class of record. |
| `not-stated` | The source document was read but does not state the value. |

## sources[].use

Reviewed source-use category, without inferring rights in individual records. Values: `open`, `attribution`, `noncommercial`, `licensed`, `per-record`. [Data sources](/sources/) explains each group.

## problems[].code

A stable code for a rejected field value. Each problem also names its `source`, `record` and `field`.

| Code | Meaning |
| --- | --- |
| `value.unknown` | BioMCP does not recognize the value the source sent. |
| `collection.incomplete` | The source's list was longer than BioMCP accepts in one page. |
| `identity.conflict` | The source sent two different records with the same identifier. |
| `record.declined` | A record had no identifier BioMCP can use, so the page leaves it out. Each problem names one such record. |
| `filter.unsupported` | The filter you asked for cannot read the records named in the field. They were not searched and may hold matches the page leaves out. |

## next[].kind

Purpose of an available next command. Values: `restart`, `section`, `sort`, `page`, `fresh`, `disambiguate`, `pivot`, `sync`, `key`, `configure`. Each entry's `args` is a complete command without the leading `biomcp`.

| Kind | Meaning |
| --- | --- |
| `restart` | Runs the query again to make a new [pool](/concepts/glossary/#pool) or snapshot, for example after one expired. |
| `section` | Fetches sections this card left out. |
| `sort` | Reads the same search in another order the source supports. |
| `page` | Reads another page. |
| `fresh` | Runs the command again without the cached reply. |
| `disambiguate` | Picks one record when a name matched several. |
| `pivot` | Follows an exact link to a record of another kind, such as from a variant to its gene. |
| `sync` | Downloads a missing or stale local copy of a source. |
| `key` | Explains how to set a source key. |
| `configure` | Points at a setting or help page to fix the request, such as the proxy setting or the help for a command whose arguments were wrong. |

## local_error

Names a failure on your own computer. The sources may still have answered. Values: `busy`, `database`, `encoding`, `filesystem`, `internal`, `limit`, `snapshot`, `version`, `recording-conflict`, `recording-io`, `recording-missing`, `recording-exhausted`, `recording-malformed`, `recording-limit`, `recording-non-utf8`.

## error.code

Stable error codes for command usage, local failures and expired results. Values: `usage.schema`, `usage.arguments`, `usage.mcp_unavailable`, `usage.unknown_command`, `usage.retired`, `local.failure`, `pool.expired`, `usage.pool_mismatch`, `usage.too_many_pmids`, `usage.too_broad`, `usage.unsupported_filter`. [Exit codes](/reference/error-codes/) maps each status to a process exit code.
