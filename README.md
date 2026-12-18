# BioMCP

BioMCP retrieves source records about genes, variants, drugs, trials, articles and more for biomedical research. It does not make treatment decisions or run bioinformatics tools.

## Install

<!--fact:install.uv-->
```sh
uv tool install biomcp-cli
```
<!--/fact-->

Before commercial use, [configure local source exclusions](docs/configuration.md#local-source-exclusions).

## Look up a gene

```sh
biomcp get gene KRAS
```

The recorded JSON reply identifies KRAS as HGNC:6407. This excerpt shows where to find the gene symbol and ID.

```json
{
  "status": "complete",
  "result": {
    "items": [
      {
        "answer": {
          "gene": {"symbol": "KRAS", "hgnc_id": "HGNC:6407"}
        }
      }
    ]
  }
}
```

See [biomcp.org](https://biomcp.org/) for documentation or [llms.txt](https://biomcp.org/llms.txt) for the Markdown index.

## Upgrade from 0.9

For an installation managed by uv, run `uv tool upgrade biomcp-cli`. For other installations, use the package manager or verified installer that owns your installation. Read the [upgrade guide](docs/upgrade.md) and [1.0 release notes](release/notes.md) before changing scripts or MCP clients. Check which version is installed.

```sh
biomcp version
```

## Search articles and trials

Find PubMed articles that match AKT1 E17K.

```sh
biomcp search article 'AKT1 E17K'
```

Find registered trials that match melanoma.

```sh
biomcp search trial --condition melanoma
```

Live replies can change. Check the outcome for each source in `sources` and use the commands in `next` to read another page, open a section or resolve an ambiguous identity. An empty search returns zero in `page.total` and `page.returned` and an empty `result.items` array. Use `--format md` for Markdown at the command line. MCP returns JSON.

See the [command reference](docs/reference/commands.md), [worked commands](docs/recipes.md), [cautions that apply across sources](docs/cautions.md) and [configuration guide](docs/configuration.md).

## Connect an MCP client

New to MCP? [How to use the MCP](https://biomcp.org/getting-started/use-the-mcp/) goes from connecting an AI app to a first answer.

Run `biomcp mcp-config` and add the generated configuration to your client. See the [MCP client setup guide](https://biomcp.org/getting-started/mcp-clients/) for client-specific steps. The client starts `biomcp serve`, finds the tool it needs with `search_tools` and runs it with `call_tool`. For a research client that needs `search` and `fetch`, or prompts written for the `biomcp` tool, start `biomcp serve --tool-mode single`.

See [MCP tools](docs/reference/mcp-tools.md) for entity tools and example calls, and [HTTP setup](docs/configuration.md#http-listener) for network clients. The [release notes](release/notes.md#typed-tool-names-for-0x-and-hosted-users) map older tool names to their replacements.

## Develop

Run `make docs-generate` after command changes and `make docs-check` to check generated documentation and execute documented examples against recordings. Run `make landing-gate` for the short landing check: formatting, lint, rights, dependency and secret checks, then the CLI and MCP cases. See [ROADMAP.md](ROADMAP.md) for scope and source availability and [development](docs/development.md) for the other checks.

`make schema-release-check` compares generated schemas with the portable snapshot named in `release/schema-baseline.json`. It enforces schema major-version compatibility and rejects missing, malformed or incomplete baselines. Release artifact checks install and exercise the produced package in an isolated environment.
