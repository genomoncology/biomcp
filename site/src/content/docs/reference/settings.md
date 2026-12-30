---
title: Configuration settings
head:
  - tag: title
    content: BioMCP settings and default values
description: Every setting BioMCP accepts in its configuration file, with the
  default value and an example.
goal: Look up a configuration setting.
reader: A BioMCP operator or user
kind: reference
verified: 2026-12-21
---

All top-level settings are optional. [Write config.json](/getting-started/api-keys/config-file/) shows how to select and check a file.

| Setting | Value type | Default | Example JSON | Purpose |
| --- | --- | --- | --- | --- |
| `article_access_lookup` | boolean | true | `{"article_access_lookup":false}` | Look up available full text and article access information. |
| `auto_sync_max_bytes` | nonnegative integer | 33554432 | `{"auto_sync_max_bytes":67108864}` | Largest missing [bundle](/concepts/glossary/#bundle) a first live read may download. |
| `auto_sync_retry_seconds` | positive integer | 60 | `{"auto_sync_retry_seconds":120}` | Wait between automatic download attempts after a failure. |
| `ca_bundle` | string | Platform trust roots | `{"ca_bundle":"/etc/ssl/certs/company-root.pem"}` | PEM file of extra trust certificates. See [network settings](/getting-started/api-keys/config-file/#company-networks). |
| `command_timeout_seconds` | positive integer | 20 | `{"command_timeout_seconds":30}` | Overall command deadline, in seconds. |
| `disable_sources` | array of strings | `[]` | `{"disable_sources":["noncommercial","licensed"]}` | Source names or supported use groups to exclude. See [source exclusions](/sources/#turn-sources-off). |
| `drug_approvals_limit` | positive integer | 10 | `{"drug_approvals_limit":20}` | Default page size for drug approval records, from 1 to 50. |
| `drug_batch_bytes` | positive integer | 40960 on CLI, 16384 on MCP | `{"drug_batch_bytes":32768}` | Total item bytes allowed in one multi-drug get reply. |
| `drug_label_bytes` | positive integer | 16384 | `{"drug_label_bytes":24576}` | Total bytes allowed for drug label text in one reply. |
| `drug_name_lookup_seconds` | positive integer | 8 | `{"drug_name_lookup_seconds":12}` | Longest a search spends finding which drug a typed name means and its other names, in seconds. A lookup that runs out of time makes the reply `partial`. |
| `drug_search_name_limit` | positive integer | 30 | `{"drug_search_name_limit":12}` | Limit on the names picked for one drug in a search. Up to ten official names are kept even when it is lower. |
| `format` | `"json"`, `"md"` | json | `{"format":"md"}` | Default CLI reply format. The `--format` flag overrides it. |
| `hosted_bundle_recheck_seconds` | positive integer | 60 | `{"hosted_bundle_recheck_seconds":120}` | Check for a missing hosted bundle at this interval. |
| `hosted_bundle_refresh` | boolean | false | `{"hosted_bundle_refresh":true}` | Enable scheduled bundle refreshes on a hosted server. |
| `hosted_bundle_refresh_interval_seconds` | positive integer | Each bundle's declared refresh interval | `{"hosted_bundle_refresh_interval_seconds":86400}` | Override each hosted bundle's scheduled refresh interval. |
| `hosted_bundle_start_delay_seconds` | positive integer | 300 | `{"hosted_bundle_start_delay_seconds":600}` | In BioMCP 1.0.2 or later, wait this long after a hosted server starts before its first scheduled bundle refresh. |
| `hosted_max_use` | `"restricted"`, `"commercial"`, `"academic"` | academic | `{"hosted_max_use":"restricted"}` | Highest reviewed source use category admitted in hosted mode. |
| `http_max_calls` | positive integer | 8 | `{"http_max_calls":4}` | Maximum concurrent HTTP calls. |
| `http_max_connections` | positive integer | Twice http_max_calls | `{"http_max_connections":16}` | Maximum concurrent HTTP connections. |
| `http.allowed_hosts` | array of strings | `[]` | `{"http":{"allowed_hosts":["biomcp.example.org"]}}` | Host header allowlist inside the `http` object. See [HTTP setup](/getting-started/remote-http/#3-listen-beyond-loopback). |
| `keys` | object | Environment fallback where supported | `{"keys":{"ncbi_api_key":"REPLACE_WITH_YOUR_KEY"}}` | Source keys by configured provider name. Use [key set](/reference/commands/key-set/) to write them. |
| `mcp_catalog` | `"full"`, `"compact"` | compact | `{"mcp_catalog":"full"}` | List the two compact tools or the full tool catalog in typed mode. |
| `mcp_compact_research_tools` | boolean | false | `{"mcp_compact_research_tools":true}` | Add `search` and `fetch` to the compact MCP tool list. |
| `mcp_max_calls` | positive integer | 32 | `{"mcp_max_calls":16}` | Maximum calls executing concurrently over stdio. |
| `mcp_queue_max_calls` | nonnegative integer | 128 | `{"mcp_queue_max_calls":64}` | Maximum queued stdio calls. |
| `mcp_queue_wait_seconds` | nonnegative integer | 10 | `{"mcp_queue_wait_seconds":5}` | How long a queued stdio call may wait. |
| `mcp_reply_form` | `"once"`, `"both"`, `"structured-only"`, `"text-only"` | both | `{"mcp_reply_form":"once"}` | Where the MCP response carries its JSON reply. See [MCP reply form](/reference/mcp-server/#mcp-reply-form). |
| `mcp_skills` | boolean | true | `{"mcp_skills":false}` | Expose the BioMCP skill through MCP discovery and resources. |
| `mcp_tool_mode` | `"single"`, `"typed"` | typed | `{"mcp_tool_mode":"single"}` | Typed tools, or the single `biomcp` tool with `search` and `fetch`. See [MCP tool modes](/reference/mcp-server/#tool-modes). |
| `mcp_typed_definition_bytes` | positive integer | 196608 with output schemas enabled, 131072 otherwise | `{"mcp_typed_definition_bytes":180000}` | Maximum total bytes of advertised typed definitions. |
| `mcp_typed_enum_limit` | nonnegative integer | 30 | `{"mcp_typed_enum_limit":20}` | Largest choice list included inline in typed definitions. |
| `mcp_typed_output_schema` | boolean | true | `{"mcp_typed_output_schema":false}` | Include output schemas in on-demand typed definitions. |
| `mcp_typed_tool_limit` | positive integer | 20 | `{"mcp_typed_tool_limit":24}` | Maximum number of typed tool definitions in the full catalog. |
| `ncbi_email` | string | Unset | `{"ncbi_email":"researcher@example.org"}` | Email address identifying requests to NCBI E-utilities. |
| `pdf_max_reads` | positive integer | 1 on a hosted server | `{"pdf_max_reads":2}` | Maximum concurrent PDF readers. |
| `pdf_memory_limit_mib` | positive integer | 1024 | `{"pdf_memory_limit_mib":512}` | Memory cap for one PDF reader in MiB. |
| `pdf_slot_wait_seconds` | nonnegative integer | 30 | `{"pdf_slot_wait_seconds":15}` | How long a PDF read can wait for a slot. |
| `proxy` | string | Proxy environment variables | `{"proxy":"http://proxy.example.org:3128"}` | Explicit HTTP or HTTPS proxy. See [network settings](/getting-started/api-keys/config-file/#company-networks). |
| `reply_cache_max_bytes` | nonnegative integer | 2147483648 | `{"reply_cache_max_bytes":536870912}` | Byte budget for cached replies. |
| `source_data_max_age_days` | nonnegative integer | 365 | `{"source_data_max_age_days":90}` | Maximum publisher-data age used by [the store](/concepts/glossary/#store). |
| `source_pacing` | object | Each source's registered limits | `{"source_pacing":{"ncbi-eutils":{"rate":{"requests":1,"seconds":2},"keyed_rate":{"requests":5,"seconds":1},"in_flight":1}}}` | Source-specific limits for request rate, keyed rate and concurrent requests. |
| `source_timeout_seconds` | object | Each source's declared limit | `{"source_timeout_seconds":{"europepmc":40,"all":20}}` | Each source's request time limit, in seconds, by source name; `all` sets every source without its own entry. See [command deadlines](/getting-started/api-keys/config-file/#give-a-slow-source-more-time). |
| `sync_timeout_seconds` | positive integer | 600 | `{"sync_timeout_seconds":900}` | Time budget for a bundle sync, in seconds. |
| `transcript_fit_seconds` | positive integer | 8 | `{"transcript_fit_seconds":12}` | Per-request budget for VariantValidator transcript fitting, in seconds. |
| `trial_batch_bytes` | positive integer | 40960 on CLI, 16384 on MCP | `{"trial_batch_bytes":32768}` | Total item bytes allowed in one multi-trial get reply. |

## Source pacing

Use a source bucket name as the key. Each rate supplies a number of requests and an interval in seconds. Set `in_flight` for concurrency. Omitted fields keep the registered values.

```json
{
  "source_pacing": {
    "ncbi-eutils": {
      "rate": {
        "requests": 1,
        "seconds": 2
      },
      "keyed_rate": {
        "requests": 5,
        "seconds": 1
      },
      "in_flight": 1
    }
  }
}
```

## Source keys

Use the configuration property reported by `biomcp key list`. The value below is a placeholder. Run `biomcp key set ncbi` to store the credential without typing it into a shell command.

```json
{
  "keys": {
    "ncbi_api_key": "REPLACE_WITH_YOUR_KEY"
  }
}
```
