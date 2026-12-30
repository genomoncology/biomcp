# Server configuration

Unknown keys cause a configuration error. Command flags override their configuration keys.

## Local source exclusions

Every source and component field is enabled by default, including noncommercial and separately licensed data. Publisher terms remain authoritative. Public API access grants no additional reuse rights. Commercial users must set this configuration:

```json
{"disable_sources": ["noncommercial", "licensed"]}
```

BioMCP reads `$XDG_CONFIG_HOME/biomcp/config.json` or `~/.config/biomcp/config.json` on Unix, and `%APPDATA%/biomcp/config.json` on Windows. Use `--config PATH` for another file. Individual source names and these groups work with `--disable-sources`: `open`, `noncommercial` and `licensed`. Configuration and command exclusions combine. Exclusions also prevent disabled data from returning through cached replies, recordings used in test runs, or stored collections.

## Configuration keys

See the [generated configuration settings](../site/src/content/docs/reference/settings.md) for the complete list of accepted properties and value types. The sections below explain how to use those settings.

## API keys

Use `biomcp key set oncokb` to enter your own key at a prompt that hides input. Keys stay in the configuration folder and out of shell history. `biomcp key list` reports credential names and origins without values. Run `biomcp help key oncokb` to see the supported OncoKB environment variables. A source that requires your account or license sends no request without your key. An optional key raises its source's public limit.

Use `biomcp key check ncbi` to test the configured key with its publisher. Checks are also available for `nci`, `openfda`, `alphagenome` and `semantic-scholar`. ClinicalTrials.gov (`ctgov`) requires no key.

## Network trust and proxies

For company networks, `ca_bundle` adds PEM certificates to platform trust and keeps verification enabled. `proxy` sets an explicit HTTP or HTTPS proxy. Otherwise BioMCP prefers `https_proxy`, `http_proxy` and `no_proxy` over `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY`. `NO_PROXY` accepts IPv6 addresses and CIDR ranges. BioMCP refuses publisher PDF downloads when a proxy applies. Use `biomcp help network ca_bundle` or `biomcp help network proxy` for details.

## Cache and store folders

Publisher dataset dates are disclosed separately from retrieval and record event dates. `source_data_max_age_days` sets the age after which a supplied dataset date is flagged as old (default 365 days). A missing publisher date stays unknown; a recent retrieval never establishes a recent dataset release. The flag describes age and does not change the publisher's values or imply that a historical event is wrong. Stored continuations retain the publisher date and reassess its age using the current setting. OncoKB's release date is assessed as `YYYY-MM-DD`; its annotation keeps the original `MM/DD/YYYY` text. Open Targets publishes a year and month, shown as `YYYY-MM` with no age claim.

Use `biomcp get drug imatinib regulatory --source opentargets` for FDA application events matched by drug name. The `indications` section points to this lookup and reports the Open Targets phase facts. The two sources do not link their indications. FDA unavailability is reported when you request the regulatory section.

On Unix, BioMCP keeps its cache and stored collections in `$XDG_CACHE_HOME/biomcp`, or `~/.cache/biomcp` when `XDG_CACHE_HOME` is unset. On Windows, it uses `%LOCALAPPDATA%/biomcp`. Choose a local disk for these folders. Sharing one cache between several processes through a Docker Desktop host bind mount or a network filesystem is unsupported. BioMCP uses SQLite's write-ahead log (WAL), which needs shared memory between processes on the same host; see the [storage caution](cautions.md#cache-and-store-storage).

`reply_cache_max_bytes` caps the bytes of stored source replies, as a whole number of bytes; the default is [2 GiB](../crates/biomcp-fetch/src/cache.rs). Each reply counts its body, its URL and 64 bytes. The cap is checked each time a reply is stored: past it, expired replies are removed first, then the oldest, down to nine tenths of the cap, and the reply just stored stays.

A reply larger than the whole cap is answered but not stored, and `0` stores no replies, which leaves offline mode and stale fallback nothing to serve. The cache file keeps its largest size and reuses the freed space. The 2 GiB default holds about 560 typical 3.6 MiB openFDA label pages, a tenth of a 20 GiB container disk. Stored collections from `sync` are not counted.

`pdf_memory_limit_mib` sets the Linux address-space cap for each publisher PDF reader. It accepts a whole number from 1 to 4096 MiB and defaults to 1024 MiB. BioMCP stops the reader at the call's deadline. On Unix the reader also limits its own CPU time to the remaining call budget rounded up to a second plus one second. On Linux the kernel kills the reader if the server process dies. A read stopped by a time or memory limit is reported as `refused`. On macOS the deadline and CPU-time limit apply.

Set `BIOMCP_SQLITE_DIAGNOSTICS` to an existing file to opt into bounded SQLite operation and numeric error-code diagnostics (up to 4096 bytes); it does not include queries or patient data.

### Docker

Mount a Docker named volume at the container's `XDG_CACHE_HOME` path to keep the cache and stored collections on container-native storage. The published image uses `/tmp/cache`. Use a volume writable by the image's user, UID 65532. Sharing one cache between several processes through a Docker Desktop host bind mount or a network filesystem is unsupported; use a local named volume instead.

## MCP tools

See the [MCP tool reference](reference/mcp-tools.md) for the default compact tools, the full and single lists, example calls and discovery settings.

## Compact gene constraint batches

For a compact gene constraint batch, request the constraint section with the fields you need. Include `obs_lof` and `exp_lof` for observed and expected loss-of-function variant counts. A missing count means gnomAD did not state it. A reported zero stays zero.

```sh
biomcp get gene ATR RAD17 KAT5 RAD51 CHEK1 constraint --section-only --fields=loeuf,transcript
```

In typed MCP, use the same section and fields in a call to `gene`.

```json
{"action":"get","get":{"id":["ATR","RAD17","KAT5","RAD51","CHEK1"],"section":"constraint","section_only":true},"fields":["loeuf","transcript"]}
```

Each resolved row includes its requested input, HGNC ID and symbol, and the constraint section with its release, transcript and source. Omit `--section-only` or `section_only` to read the full cards.

## HTTP listener

Run `biomcp serve --http` to listen at `http://127.0.0.1:8080/mcp`. Supply an address after `--http` to select another listener. A non-loopback listener requires `--allow-host HOST` or `http.allowed_hosts` in configuration. These settings check the Host header. Authenticate callers at your front end and restrict access to trusted clients. BioMCP refuses browser origins.

HTTP refuses synchronization, store cleaning, fresh requests and file saves. Ordinary stdio MCP permits explicit `sync` and `store clean` commands under the same limits as the CLI. Stdio saves must use a new file path. `GET /health` checks the local server and store without upstream requests.

## HTTP capacity

MCP revision `2024-11-05` is available over stdio only. Its HTTP transport requires a separate SSE endpoint that announces the POST endpoint. BioMCP's `/mcp` endpoint uses Streamable HTTP and offers `2025-11-25` when an HTTP client requests `2024-11-05` in `initialize`. Subsequent HTTP requests with an unsupported `MCP-Protocol-Version` header receive HTTP 400.

`http_max_calls` limits tool calls in flight. `http_max_connections` limits open non-health HTTP connections. Each key accepts a positive integer. The server refuses `http_max_connections` when it is below `http_max_calls`. Pending framing readers and active requests share the connection cap. Framing readers share the existing worker bound of twice the connection setting plus one. `/health` uses neither the connection cap nor the tool call cap, but idle or incomplete sockets can exhaust framing workers and make it return 503. A front end that forwards complete requests avoids this raw-socket limit.

Use dashed names for the flags on `serve --http`: `--http-max-calls` and `--http-max-connections`. The call default lives in [`DEFAULT_HTTP_CAPACITY`](../crates/biomcp/src/config.rs). With no connection setting, the server allows twice its call limit, so one call can wait behind each running call. Raise connections above calls to let discovery requests answer while tool calls occupy their slots.

`mcp_max_calls` limits tool calls in flight on a stdio `serve`, which serves one agent. It accepts a positive integer, and the default lives in [`DEFAULT_MCP_CAPACITY`](../crates/biomcp/src/config.rs): agents send many calls at once, and source pacing already bounds upstream load, so this ceiling only bounds local worker threads.

A call over the stdio limit, or over the HTTP limit with or without `--hosted`, waits its turn in arrival order and then runs. `mcp_queue_wait_seconds` sets how long it may wait; it accepts a whole number of seconds, `0` turns waiting off, and the default lives in [`DEFAULT_QUEUE_WAIT`](../crates/biomcp/src/config.rs). A call never waits past its own deadline: on hosted HTTP the wait counts against the whole-call deadline, and on stdio and plain HTTP it is capped at `command_timeout_seconds`, with the command's own budget starting when the call runs.

A waiting HTTP call keeps its connection, so the queue holds at most `http_max_connections` minus `http_max_calls` calls, and a connection past that limit gets HTTP 503. A waiting HTTP call whose client closes its connection leaves the queue. On stdio, `mcp_queue_max_calls` sets how many calls may wait; it accepts a whole number, `0` turns waiting off, and the default lives in [`DEFAULT_QUEUE_LENGTH`](../crates/biomcp/src/config.rs). A call that arrives when the stdio queue is full is refused at once.

`pdf_max_reads` caps simultaneous publisher PDF reads in each hosted server, including PDF downloads. It accepts a positive integer up to 65535 and defaults to one reader. When every slot is busy, a call waits in arrival order for up to `pdf_slot_wait_seconds` (30 seconds by default) or half its remaining time, whichever is shorter. Set `pdf_slot_wait_seconds` to zero to refuse immediately. If the wait expires, BioMCP tells the caller to retry.

Budget for `pdf_max_reads` times the per-reader cap, plus up to 50 MiB per read for the parent's PDF buffers and room for other requests. The default of one keeps concurrent readers within the memory available to the typical 1 GiB hosted task based on measured reads near 170 MiB. For a strict task budget, set `pdf_memory_limit_mib` and `pdf_max_reads` together to leave room for the parent and the rest of the task. The shared cap applies only in hosted mode. Restart the server after changing it.

Drug label lookups by name use the most memory per call. `get drug metformin label` reads eight 50-label openFDA pages of about 6 to 9 MB each, 54 MB in all, and keeps only the names and indications it chooses by. Replayed over hosted HTTP with every call starting at once, a release build on an Apple silicon Mac (macOS) peaked at 153 MiB resident for one call, 398 MiB for 8 calls without caller keys, 491 MiB for 8 calls with their own keys, and 952 MiB for 32 calls; an idle server held 22 MiB.

With one page near the 32 MiB page bound in every lookup, 8 calls peaked at 1.1 GiB and 32 at 2.2 GiB. Set `http_max_calls` so that peak fits within a task's memory beside anything else the task runs, and allow for Linux allocating differently. `make hosted-label-memory` repeats the measurement.

A call whose wait runs out, or that finds the queue full, gets JSON-RPC error `-31000`. Its message starts with `Tool capacity exceeded`, names the limit, says how many seconds the call waited, and says after how many seconds to retry. The same number is in `error.data.retry_after_seconds`: by then the running call nearest its deadline has finished or timed out.

For example, this configuration gives discovery requests room alongside tool calls:

```json
{
  "http_max_calls": 32,
  "http_max_connections": 48
}
```

The equivalent flags are:

```sh
biomcp serve --hosted --http --http-max-calls 32 --http-max-connections 48
```

The `--rate-share` flag scales only hosted buckets with an effective source key. Keyless hosted buckets and ordinary process buckets keep the source's full rate.

## Source pacing

`source_pacing` is one map keyed by provider bucket name. The [generated source reference](reference/source-pacing.md) lists every name, default, ceiling and policy citation. Shared sources such as the BioThings APIs use one bucket.

Each map entry can set `rate`, `keyed_rate` and `in_flight`. `rate` means requests without credentials. Sources without a separate credential policy apply `rate` to both modes. `keyed_rate` changes a separately declared credential rate. Each rate is an object with positive whole-number `requests` and `seconds`, each within the unsigned 16-bit range. Requests are evenly spaced across that interval. `in_flight` is a positive whole number within the source's concurrency ceiling. Omitted fields retain their defaults.

```json
{
  "source_pacing": {
    "ncbi-eutils": {
      "rate": {"requests": 1, "seconds": 2},
      "keyed_rate": {"requests": 5, "seconds": 1},
      "in_flight": 1
    }
  }
}
```

The matching global flag accepts the same JSON map:

```sh
biomcp serve --hosted --http --source-pacing '{"ncbi-eutils":{"rate":{"requests":1,"seconds":1}}}'
```

Flag fields override file fields for that source. Other fields and sources remain as configured. Changing `rate` leaves a separate `keyed_rate` unchanged. Unknown sources, zero components and values above a source ceiling cause a named configuration error before source requests. Credential rates remain subject to `--rate-share` in hosted mode. Provider daily quotas, IP-wide limits and shared upstream pools still apply; this setting grants no extra provider capacity.

## Command deadlines and drug approvals

`command_timeout_seconds` sets a positive whole-second command budget. Opening the cache waits within it while another BioMCP process holds the cache or is still setting it up, and a command's wait comes out of its own budget; a cache still held when the budget runs out returns `local_error` `busy` with a message to retry shortly. A first bundle reader waits for an active synchronization within that budget and the source's deadline. A live first read fetches a missing bundle under `auto_sync_max_bytes`, and a bundle over that limit offers an explicit sync command; offline and replay never fetch, and existing snapshots remain readable during replacement. [Local bundles](cautions.md#local-bundles) says which reads refresh a stored copy.

A source that normally answers slower than the command budget declares its own budget in its `SourceSpec`, and a command that calls it gets the larger of the two: 60 seconds for VAERS tables from [CDC WONDER](../crates/biomcp-adapters/src/vaers/mod.rs), 30 seconds for [Monarch phenotype similarity](../crates/biomcp-adapters/src/monarch/phenotype/matches.rs), 30 seconds for [ClinVar gene counts](../crates/biomcp-adapters/src/clinvar/mod.rs) and 50 seconds for a protein's domains from [InterPro](../crates/biomcp-adapters/src/interpro/mod.rs) when nothing else is asked for. A batched `get trial` reads each trial as its own ClinicalTrials.gov request, so it adds one ClinicalTrials.gov pacing interval per trial after the first to its budget and to that source's deadline: 19 seconds for 20 trials at the default pacing, and never more than [60 seconds](../crates/biomcp-fetch/src/quota/admit.rs).

`source_timeout_seconds` sets a source's own request time limit, in positive whole seconds, keyed by source name as `disable_sources` names it, with `all` as the limit for every source without its own entry; an unknown name is refused. A source without a setting keeps the deadline its `SourceSpec` declares, such as 20 seconds for [Europe PMC](../crates/biomcp-adapters/src/europepmc/mod.rs) and 8 seconds for [Reactome](../crates/biomcp-adapters/src/reactome/mod.rs). InterPro keeps 8 seconds when `get protein` asks for domains beside other sections, and the reply then offers `protein domains`, which waits longer. When the store holds an older InterPro reply, BioMCP waits 3 seconds for a new one and then answers from the stored copy, marked `stale` with its date; `--fresh` waits for InterPro and takes the stored copy only when InterPro gives no answer. BioMCP asks InterPro one question at a time: a second one waits 5 seconds for its turn, then answers `local-quota` and says to ask again. A configured limit above the command budget raises every command's budget to the longest configured limit, as a declared source budget raises the budget of a command that calls it; on a hosted server the whole-call deadline still bounds every source. When a source's own limit, not the command's, ends its wait, its `deadline-exceeded` outcome names the limit in seconds and this setting.

For the hosted deadline and how queue time counts, see [hosted calls](#hosted-calls).

`auto_sync_retry_seconds` sets the wait after an unsuccessful first-read fetch. It defaults to 60 seconds. Commands and server calls using the same store share the wait for that bundle. The source notice gives the cause, the size when known, and the seconds left before another automatic attempt. A first read over `auto_sync_max_bytes` fails with reason `too-large` and names no wait, because another attempt would stop the same way; one that runs out of time fails with `deadline-exceeded` as a failed source, never as a busy store. Either reply's first next step is the bundle's explicit sync, its notice says that sync may take up to its `sync_timeout_seconds` limit, and only a sync that is really running reads `syncing`.

If the publisher sends a Retry-After delay, the notice names that original delay separately from BioMCP’s local wait. An explicit `biomcp sync` can run immediately.

For single-file sources such as GenCC and FDA companion diagnostics, a publisher’s length header can give the size before the body arrives. For multi-file sources such as GTR and Orphadata, the total becomes available once every file’s size is known. If the fetch stops before BioMCP can read or count all the lengths, the notice says the size is unknown.

`sync_timeout_seconds` sets how long, in positive whole seconds, one `sync` command may take to download, check and store a source bundle; the default is 600. GTR and WikiPathways then read their new stored copy under a second limit of the same length, so their sync can take up to about twice the setting.

Most syncs finish in a few seconds. On a fast connection, a release build took 49 seconds for `sync gtr` (252 MB, 782,774 rows), 69 seconds for `sync ddinter` and 30 seconds for `sync fda-safety-signals`; a debug build took 181 seconds for `sync gtr`. At 1 MB/s, GTR's download alone takes about four minutes, so the 600-second default fits it with room to spare; raise the setting on a slower connection.

A sync that runs out of time fails with `deadline-exceeded`, keeps any earlier copy, and its reply names the limit and this setting and offers the sync again. Files it finished downloading are kept, and the next sync reuses them, keeping their download date, while that date is within the source's refresh period.

`transcript_fit_seconds` sets how long, in positive whole seconds, `variant normalize` waits for each VariantValidator call that asks on which of the gene's transcripts a mismatched reference base fits. The check first lists the gene's transcripts, then asks about them in groups of 20, MANE Plus Clinical first and then by accession number, and stops at the first group that fits; each call has this limit. The command budget still applies.

In hosted mode, waiting in the shared VariantValidator queue counts against the limit. When a call runs out of time or fails, the check stops, and the reply keeps the service's own mismatch and offers no fit; if groups were left, a `collection.incomplete` problem says how many transcripts went unchecked.

`drug_approvals_limit` sets the number of Drugs@FDA submissions returned by the approvals section, from 1 through 50. An explicit `--section-limit` overrides this setting. Continue with the returned page action when more submissions remain.

`drug_label_bytes` sets the most label section text one `--label-section` reply returns, in JSON-escaped bytes, from 6144 through 32768. The default 16,384-byte budget keeps typical label replies under 18 KiB so MCP clients do not truncate them. Text comes in whole fragments of up to 6,144 bytes, so a reply may stop short of the budget; a larger section says how many fragments remain and offers the next page. Sections named together in one call share the budget in the order given, so a later section may return no text; it then says so in its `hint`, counts all its fragments in `remaining`, and offers a page step to read it. An explicit `--section-limit` caps the fragments a reply returns.

`drug_batch_bytes` sets the serialized item byte budget for multi-drug `get drug` replies, from 4096 through 262144. The default is 40,960 bytes on the command line and 16,384 bytes over MCP; an explicit setting overrides both. Every batch reply reports `page` (`returned` and `total`) ahead of `result`. When a drug would pass the budget, BioMCP still returns later drugs that fit in caller order (always at least one drug), sets `page.truncated: true`, names every left-out ID in a source notice, and offers one `page` next step for all left-out drugs.

`trial_batch_bytes` sets the serialized item byte budget for multi-trial `get trial` replies, from 4096 through 262144. The default is 40,960 bytes on the command line and 16,384 bytes over MCP; an explicit setting overrides both. Every batch reply reports `page` (`returned` and `total`) ahead of `result`. When a trial would pass the budget, BioMCP still returns later trials that fit in caller order (always at least one trial), sets `page.truncated: true`, names every left-out ID in a source notice, and offers one `page` next step for all left-out trials. Multi-trial section reads keep identity, title, acronym, status, phases, sponsor, enrollment and dates while omitting long card prose (`brief_summary`, `official_title`, `conditions`, `interventions` and `secondary_ids`); single-trial reads keep the full card.

`drug_search_name_limit` limits how many names BioMCP picks for one drug in a trial or article search, as a positive whole number; the default is 30. Official names come first, and up to ten of them are kept even when the limit is lower. Then come the record's preferred name and the shortest other names. The typed name is kept unless the source can't take it. For a single drug, the reply says how many names were left out. Semantic Scholar and LitSense are sent at most four of the names picked. ClinicalTrials.gov refuses a name of more than 12 words, so a trial search also leaves those out and counts them.

`drug_name_lookup_seconds` sets the longest a search spends finding which drug a typed name means and that drug's other names, as a positive whole number of seconds. The default is 8 seconds; a lookup never takes more than two fifths of the time left in the command, which is 8 seconds of the default 20-second command. When the lookup runs out of time, the search falls back to the names stated by whichever source first answers for the typed name, and the reply is `partial` with the reason "name lookup ran out of time".

`article_access_lookup` set to `false` stops `search article` pages from asking NCBI which rows are in PubMed Central's open-access subset; rows then say `open_access_not_checked`. It defaults to `true`. `--no-access-lookup` skips the lookup for one search. The lookup is one NCBI request per page, sent beside the PubMed title read under NCBI's request pacing, and waits at most 3 seconds. `--license-lookup` also asks Europe PMC for each row's licence and its own open-access flag, waiting at most 10 seconds; without it, rows say `license_not_checked`. When a lookup fails or runs out of time, the page names its source with that state and offers a fresh retry.

## Reading shorter replies

Use `biomcp get trial NCT02987543 results --record-type serious-event --find cardiac` to select posted serious events whose term or organ system contains “cardiac”. In typed MCP, call `trial` with `{"action":"get","get":{"id":"NCT02987543","section":["results"],"record_type":"serious-event","find":"cardiac"}}`. The record type matches the row’s `record` tag. The case-insensitive substring also matches record titles, including outcome and adverse-event group titles. Filters apply before counting and paging. Follow the returned page command to keep both filters. Filtered results allow 12,000 bytes for whole records and always include the first matching record even if it is larger. Posted outcomes appear primary before secondary; when outcomes do not all fit on one results page, `remaining_outcomes` lists up to 20 remaining outcome titles with type and time frame (primary first) and reports how many were left unlisted in `not_listed`, and the `find` step appears before the `page` step in `next`.

Each `get article` card keeps up to 8,000 bytes of abstract text. If the text exceeds that limit or the parts exceed 16,000 bytes of compact JSON, the card returns an excerpt that fits in 8,000 bytes including headings and JSON escapes. The item’s `abstract_truncated` message links to the full source. When a reader ID is available, it also suggests `article text` for open full text. PMC and preprint IDs use `--part 1` to open the first body part.

In `variant population --detail`, one `population_group` warning covers unrecognized group labels. `result.unknown_population_groups` counts them across all pages.

Replies offer up to five `disambiguate` steps. Use the IDs on later rows for other lookups.

## MCP reply form

See [MCP reply form](reference/mcp-tools.md#mcp-reply-form) for the settings and wire format.

## Hosted servers

Use `biomcp serve --hosted --http` for a shared server behind a hosting front end. Hosted mode runs only over HTTP, because every per-caller control (`x-biomcp-use`, `x-biomcp-exclude-sources`, caller keys and the account header) is an HTTP request header; `serve --hosted` without `--http` exits with a `usage.arguments` error before it serves anything.

Hosted mode refuses MCP file saves, `health`, `sync`, `store clean`, `--fresh` and `key` commands. Each refusal returns `usage.mcp_unavailable` and names hosted mode. Read-only queries keep the shared request cache and query pools.

Public replies stay shared across callers. Replies from no-fallback sources remain available only to callers with the same key, including recorded replies and stored continuations. Hosted mode refuses older licensed recordings and stored continuations that lack caller ownership. A local bundle past its refresh date still answers as complete in hosted mode, and the reply states the date its copy was retrieved; elsewhere that reply is partial until refreshed. The HTTP `GET /health` endpoint remains available for local server checks.

Hosted HTTP calls may supply source credentials through the header names reported by `biomcp key list`. The list also reports each source's fallback tier. Caller headers override server credentials for that request only. Sources in the no-fallback tier require the caller's credential even when the server has a configured key. Other sources may use the server credential when the caller supplies none. Missing required credentials direct callers to their account settings. Tool arguments never accept keys. Ordinary HTTP mode ignores these headers.

Set `"hosted_bundle_refresh": true` to refresh eligible stored bundles on a hosted HTTP server. Each bundle defaults to its source's declared refresh period. Set `hosted_bundle_refresh_interval_seconds` to a positive integer to override the period for all eligible bundles. Bundles with zero or no declared refresh period stay outside the schedule, including when an override is set, because the override cannot give a refresh date to a copy that never expires; at startup the server reports each one on stderr as a `hosted_bundle_refresh` event with `outcome: "skipped"` and `reason: "no-refresh-period"`.

In BioMCP 1.0.2 or later, the scheduler first checks for due copies five minutes after startup, so a server that keeps restarting does not keep downloading. Set `hosted_bundle_start_delay_seconds` to change the wait. It uses the ordinary sync time and size limits. The first live read acquires a missing bundle. The scheduler checks for that copy after `hosted_bundle_recheck_seconds` (60 seconds by default) or after the bundle's refresh interval if it is shorter. DDInter, WHO-PQ, WHO-IVD and the manually imported Purple Book are outside the schedule. Server source exclusions apply.

Readers continue using the admitted snapshot during downloads and say when their copy was retrieved. A failed refresh preserves the last good copy. In BioMCP 1.0.2 or later, it is tried again after an hour, later if the source asks for a longer wait, or sooner if the refresh period is shorter. A copy is replaced in one step, so readers see the whole old copy or the whole new one. While a large copy such as GTR's goes in, the store cannot be written for some seconds. Questions and `/health` do not wait for it: a question that cannot save its result is answered without saving, says so with a `cache-problem` notice of reason `busy`, and offers the same search again instead of a link to the next page. The server writes a JSON line to stderr with `event: "hosted_bundle_refresh"`, `outcome: "failed"`, `source`, `bundle`, `reason` and `http_status` when known. A successful refresh emits the same event with `outcome: "published"`. A refresh that finds another process already replacing the same bundle, such as a concurrent `biomcp sync`, reports `outcome: "failed"` with `reason: "syncing"`; that process publishes the replacement.

A hosting front end can check a caller's credential with `POST /internal/key-check` on the hosted loopback listener. Send a JSON body containing only the source name, such as `{"source":"ncbi"}`, and the corresponding credential header from `biomcp key list`. The response contains the source and a status, with a reason for `rejected` or `could-not-check`. Other statuses are `working` and `no-key-required`. The route uses only the selected header for that request. Keep the route behind the hosting front end.

When several `--hosted` servers answer behind one address, every server process needs the same `BIOMCP_TRIAL_CONTINUATION_KEY`. Set it, outside public configuration, to the URL-safe unpadded Base64 encoding of 32 random bytes. Hosted startup refuses an invalid value. The key lets each server verify ClinicalTrials.gov continuations across independent stores and recheck the current source and credential policy. It is separate from OAuth and source credentials.

A hosted process without this setting uses task-local trial continuations, as does the ordinary CLI. Task-local continuations require their original store. After upgrading from a version that omitted prior-page source dependencies, begin again from the first page. Replacing the shared key makes its existing portable continuations unverifiable. Begin the search again if the binding is unavailable or the registry rejects the cursor. The portable binding is valid for up to one day, and the registry can reject its underlying cursor sooner.

Hosted HTTP requests accept `x-biomcp-use: restricted`, `commercial` or `academic`. Missing headers select `restricted`. Restricted use admits open and attribution sources and commercially permitted records from per-record sources. A paper whose license cannot be checked in time, or that falls past the lookup limit of 20 papers, stays in the results without body text, marked `unavailable` rather than `disabled`; that reply is partial and is not stored. Sources without explicit noncommercial terms remain enabled. Caller keys never widen restricted use.

Commercial use also admits a noncommercial or licensed source only with its required caller key; optional rate-limit keys never enable blocked sources. AlphaGenome stays disabled at commercial use even with a key, because its terms bar every commercial entity; OncoKB, whose key is itself a licence, is admitted with its key. Academic use retains every configured source. Server exclusions always apply, including for cached and stored replies. Invalid declarations are refused before source access. Ordinary HTTP and stdio ignore the header.

The JSON setting `hosted_max_use` selects the highest hosted HTTP mode (`restricted`, `commercial` or `academic`, default `academic`). Deployments serving only commercially safe sources set `"hosted_max_use": "restricted"`. Higher caller declarations are refused with an error naming the allowed modes. This setting applies only to hosted HTTP; the local CLI and stdio keep every configured source.

Hosted HTTP requests may send `x-biomcp-exclude-sources`, a comma-separated list of source names to leave out of that request. An empty value leaves nothing out. The list applies to every hosted use and can only narrow what the deployment serves: it never restores a source that the server, `hosted_max_use` or the declared use has turned off. A left-out source makes no call, is reported as disabled, and is left out of the tool list, help and follow-up steps for that request. Stored replies obey the same list, and follow-up steps do not repeat it, so the caller sends the header on each request. Keyed sources keep using the key sent with the request.

`biomcp source list` prints the accepted names as JSON. Names are source names only, not terms groups such as `noncommercial`. A repeated header or an unknown name is refused with HTTP 400 before source access, and the refusal lists the accepted names. Ordinary HTTP and stdio ignore the header.

The hosting front end must strip the client-sent `x-biomcp-use` header and set it from the authenticated account attestation. It must also strip all client-sent `x-biomcp-key-` headers before injecting credentials from the authenticated caller's account settings, and strip client-sent `x-biomcp-exclude-sources` headers before setting that header from the caller's account settings. BioMCP does not authenticate these headers itself.

Typed mode, the default, has a `saved` tool for saved searches, lists and notes, and clients can save a first-page search by passing a name and the original tool call to `save_search`. Search replies omit automatic save suggestions. Locally it uses `saved.sqlite` in the data folder, as the `saved` command does. A hosted server offers it only when started with `--saved-folder DIR`.

Each call then reads and writes `DIR/<account>/saved.sqlite`, where the account is the `x-biomcp-account` header: 1 to 128 letters, digits, `-` or `_`. No tool argument names a path. Without the header a `saved` call is refused with `usage.mcp_unavailable`, and a malformed or repeated header gets HTTP 400. The front end must strip any client-sent `x-biomcp-account` and set it from the verified user, and BioMCP knows nothing else of the user.

For each `saved` call the front end holds a lock for that account until the call has answered, so one account's calls run one at a time. Before the call it fetches the account's file only if the stored copy changed, and deletes any `saved.sqlite-journal` beside it before placing a fetched file, since SQLite would otherwise replay that journal onto the new file. After the reply, if the file changed, it writes the file back only if the stored copy is still the one it fetched, and only then returns the reply; on a conflict it fetches again and replays the call, up to three times, then answers unavailable.

BioMCP creates `DIR/<account>/` with mode 0700 when it is missing, so only the server's user can read it: the front end must run as the same user as BioMCP, or create `DIR/<account>/` itself before the call, or it cannot write back the first save of a new account. `DIR` must be on a case-sensitive filesystem: accounts are compared exactly, so on a case-insensitive one `Alice` and `alice` would share one folder.

When a client declares form elicitation, the `saved` tool asks for confirmation if the action is `delete` and `delete.all` is `true`. The form shows the counts of searches, lists and notes. Declining or cancelling leaves the saved file untouched. MCP 2026-07-28 supports confirmation over stdio and HTTP. Hosted workers with the same continuation key can complete each other's confirmations. The 2025-06-18 and 2025-11-25 revisions support the form over stdio. Clients without form support, legacy HTTP clients and the command line delete directly.

Hosted source pacing follows each effective key. Keyless calls share one bucket per source. Set `--rate-share` to the fraction of each keyed source rate assigned to this server, such as `--rate-share 0.25` for each of four instances. Keyless hosted buckets and ordinary process buckets keep the source's full rate. The front end chooses these shares; servers do not coordinate rates with each other.

### Hosted calls

A hosted HTTP call has `command_timeout_seconds` from arrival to read its sources, 20 seconds by [default](../crates/biomcp/src/config.rs). A command that calls a [source with a longer budget](#command-deadlines-and-drug-approvals) gets that longer budget. A batched trial get adds one ClinicalTrials.gov pacing interval per trial after the first, 19 seconds for 20 trials at the default pacing, up to 60 seconds. Concurrent hosted batches share one ClinicalTrials.gov queue, so they can still run out of time. Each failed trial then says why.

At the deadline, the server stops source requests and waits up to one more second for the command to finish its reply. A partial reply keeps the answers that arrived in time. If all sources failed, the command returns a failed reply. In either case, look in `sources` for the names of sources that ran out of time and the reason `deadline-exceeded`.

If the command still has no reply, the server returns JSON-RPC error `-32000` with `error.data.reason` set to `deadline-exceeded`. The message starts with `Tool deadline exceeded` and gives the call's time limit. Retrying may help if the server cached replies from earlier in the call. A timed-out worker counts against the server's capacity until it stops.

At most `http_max_calls` calls run at once, [8 by default](../crates/biomcp/src/config.rs); a call over the limit waits up to `mcp_queue_wait_seconds`, [10 seconds by default](../crates/biomcp/src/config.rs), and that wait counts against its deadline.

A client cancels a call by closing its connection: a waiting call leaves the queue, and a running call stops at once, closing its source requests, and frees its slot when its worker stops; work that is not reading a source stops at its next cancellation check. Over HTTP, `notifications/cancelled` gets HTTP 202 and is ignored, because each call has its own connection and a request ID, chosen by each client, names no single caller. A client that sends `notifications/cancelled` but keeps its request open keeps its slot until the deadline.

A front end must keep its connection to BioMCP open in both directions until the reply arrives, and should close it when its client leaves. A connection whose write side is shut down counts as a client that left. Server shutdown cancels every running call.

In hosted `restricted` mode, [cBioPortal study flags](cbioportal-study-terms.md) also withhold studies with noncommercial terms or a reviewed purpose limit when reading the existing catalog, saved study pages and recurrence observations.

`GET /health` checks that the local cache/store opens with compatible metadata within two seconds. It makes no upstream requests, does not verify every stored table or row, and does not promise that sources are available or a query will succeed. Incompatible metadata or an unreadable store returns 503. A missing or damaged payload table can still return 200; this endpoint does not repair it.

HTTP tool calls write one JSON diagnostic with the registered tool name, duration in milliseconds, reply status and failed source names. Arguments, query text and credentials are excluded.
