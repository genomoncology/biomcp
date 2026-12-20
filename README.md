# BioMCP

BioMCP retrieves source records about genes, variants, drugs, trials, articles and more for biomedical research. It does not make treatment decisions or run bioinformatics tools.

## Use with Claude or ChatGPT (no terminal)

Add `https://biomcp.org/mcp` as a custom connector in Claude, ChatGPT or another AI app to use the hosted service with nothing to install; see [how to use the MCP](https://biomcp.org/getting-started/use-the-mcp/) for step-by-step setup. To run BioMCP locally in Claude Desktop on macOS or Windows without a terminal, download the desktop extension (`biomcp-macosx_11_0_arm64.mcpb` for Apple silicon, `biomcp-macosx_11_0_x86_64.mcpb` for Intel, or `biomcp-win_amd64.mcpb` for Windows) and open it with Claude Desktop; see [Add BioMCP to Claude Desktop](https://biomcp.org/getting-started/mcp-clients/claude-desktop/).

Once connected, BioMCP lists two tools: `search_tools` finds BioMCP tools by task and loads their input schemas, and `call_tool` runs the selected tool. Together they reach every BioMCP data tool without loading every schema upfront.

## Install

<!--fact:install.script-->
```sh
curl -fsSL https://biomcp.org/install.sh | bash
```
<!--/fact-->

Other channels, including PyPI (`uv tool install biomcp-cli`), Homebrew, a container and the Claude Desktop extension, are on the [install page](https://biomcp.org/getting-started/installation/). Before commercial use, [configure local source exclusions](docs/configuration.md#local-source-exclusions).

## Look up a gene

For the script install, add the default install folder to this shell's search path first.

```sh
export PATH="$HOME/.local/bin:$PATH"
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

New to MCP or prefer no terminal? [How to use the MCP](https://biomcp.org/getting-started/use-the-mcp/) connects Claude, ChatGPT or another AI app to the hosted service at `https://biomcp.org/mcp`, or installs the Claude Desktop `.mcpb` extension.

To connect a local CLI install, run `biomcp mcp-config` and add the generated configuration to your client. See the [MCP client setup guide](https://biomcp.org/getting-started/mcp-clients/) for client-specific steps. Plain `biomcp serve` lists two tools: `search_tools` finds BioMCP tools by task and loads their input schemas, and `call_tool` runs the selected tool. Together they reach every BioMCP data tool without loading every schema upfront. For a research client that needs `search` and `fetch`, or prompts written for the `biomcp` tool, start `biomcp serve --tool-mode single`.

See [MCP tools](docs/reference/mcp-tools.md) for entity tools and example calls, and [HTTP setup](docs/configuration.md#http-listener) for network clients. The [release notes](release/notes.md#typed-tool-names-for-0x-and-hosted-users) map older tool names to their replacements.

## Develop

Run `make handoff-check` after a change. It updates reference pages and schemas, lists changed files and reports quick failures together. Review any generated changes before committing. Run `make docs-check` to execute documented examples against recordings. See [ROADMAP.md](ROADMAP.md) for scope and source availability and [development](docs/development.md) for the other checks.

`make schema-release-check` compares generated schemas with the portable snapshot named in `release/schema-baseline.json`. It enforces schema major-version compatibility and rejects missing, malformed or incomplete baselines. Release artifact checks install and exercise the produced package in an isolated environment.
