# Release channels

BioMCP 1.0 keeps the 0.9 distribution names. GenomOncology publishes the distribution channels below. Local artifact production builds and checks files without uploading them or changing a release pointer.

| Channel | Artifact and platforms | Publisher and destination | How existing users move |
| --- | --- | --- | --- |
| PyPI `biomcp-cli` | Platform wheels containing the native executable for Linux x86_64 and arm64, macOS x86_64 and arm64, and Windows x86_64. | PyPI: `biomcp-cli`. | Upgrade the same package with the existing package manager. Both `biomcp` and `biomcp-cli` launch the installed executable. Keep `serve` in stdio client configuration. |
| PyPI `biomcp-python` | One pure Python wheel requiring the same Cargo version of `biomcp-cli` on its supported platforms. A small launcher forwards arguments to the adjacent `biomcp-cli` executable. | PyPI after all five CLI wheels. [Publisher setup](../../release/pypi.md). | Follow the [0.7.3 migration](../../docs/upgrade.md#move-from-biomcp-python-073). Stdio accepts `run`. HTTP needs `serve --http`. Imports require the old pin. |
| `https://biomcp.org/install.sh` | Download installer and checksummed native release archives for Linux and macOS on x86_64 and arm64, and Windows x86_64 through MSYS, MINGW or Cygwin shells using its ZIP archive. | The installer is at `biomcp.org/install.sh`; archives are in `genomoncology/biomcp` releases. | Rerun the installer for the selected version in the existing install directory. Retain the public download interface. `release/install.sh` retains the supplied archive, checksum and destination invocation and the public `--version` and environment interface. It selects the platform archive, downloads its checksum, verifies it and installs the executable. Windows shells select the ZIP. The release base URL can select a local mirror for isolated download checks. |
| Homebrew `biomcp` | Formula in `genomoncology/homebrew-biomcp`, selecting a checksummed macOS arm64 or x86_64 archive. | Homebrew tap: `genomoncology/homebrew-biomcp`. | Keep the existing tap and run `brew upgrade biomcp`. Published formulas use release URLs. |
| GHCR `ghcr.io/genomoncology/biomcp` | Container image for Linux amd64 and arm64. | GHCR: `ghcr.io/genomoncology/biomcp`, with version tags and `latest`. | Pull the selected version from the same image name. The image entry point remains `biomcp`; use `serve` for stdio or `serve --http` for HTTP. |
| Desktop extension `biomcp` | Platform-specific `.mcpb` archive containing `manifest.json` and the matching native executable. The desktop bundles support macOS and Windows. The local producer can also create a Linux bundle; that does not establish desktop client support. | The desktop extension directory or manual installation. | Update the extension through its existing distribution path. The manifest still starts the bundled executable with `serve`. Replace old per-tool client bindings with the single `biomcp` tool. Reconfigure credentials using the upgrade note. |
| MCP registry `io.github.genomoncology/biomcp` | Versioned `server.json` selecting the `biomcp-cli` PyPI package and stdio `serve`, and naming the hosted service `https://biomcp.org/mcp` as its remote. Platforms follow the published wheels. | MCP registry: `io.github.genomoncology/biomcp`. | Refresh the same registry entry. Keep the package identifier, the `serve` argument and the remote. The registry-selected executable and normal CLI use the same executable bytes. |
| Claude Code plugin `biomcp` | Plugin in the `genomoncology/biomcp` marketplace whose MCP entry starts the installed `biomcp serve` and ships the 1.0 skill guide. | Plugin marketplace: `genomoncology/biomcp`. | Update the plugin from the same marketplace. Replace old per-tool bindings with the single `biomcp` tool. |

## Artifact checks

The channel producers live in [release/](../../release/), [manifest.json](../../manifest.json) and [server.json](../../server.json). They derive versions from Cargo and retain the distribution names and platform families above.

`make release-artifacts` builds local artifacts without publication. The install gate exercises both PyPI installs, supplied-archive and local-server download installer, local formula where Homebrew exists, container, desktop manifest command and registry-selected package command outside the checkout. It checks the installed executable, MCP lifecycle, replay and concurrent ordinary-cache use. Results identify unavailable native platforms and Homebrew explicitly. Generated manifests and cross-builds do not establish native platform execution.

The installer verifies archive checksums and extracts Windows ZIP archives in supported shells. Published formulas select release URLs. Versioned releases remain available when a new release replaces the channel's current version.

Read the [0.9 upgrade note](upgrade.md) before changing client configuration. Its generated command list comes from the same slice accounting as the roadmap ledger. `make docs-check` rejects drift in either generated view and rejects a deferred or dropped leaf that appears in the generated command reference.

## Manual checks

- Confirm that the `biomcp-research` MCP skill appears and loads in an interactive Claude Code session (v2.1.331 or later) and in claude.ai with the BioMCP connector.
