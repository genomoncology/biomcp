# Prepare both existing PyPI projects

Ian checks these settings before approving the tag. This checklist makes no upload. The 1.0 [release workflow](../.github/workflows/release.yml) uses one GitHub Actions identity for two separate projects. The [0.7.3 attestation](https://pypi.org/integrity/biomcp-python/0.7.3/biomcp_python-0.7.3-py3-none-any.whl/provenance) names `on-release-main.yml` and environment `release`. That identity does not match the 1.0 workflow.

1. Sign in to PyPI and check [biomcp-cli collaborators](https://pypi.org/manage/project/biomcp-cli/collaboration/) and [biomcp-python collaborators](https://pypi.org/manage/project/biomcp-python/collaboration/). Confirm Owner access for each project. Maintainers can upload releases. An Owner manages access. If needed, ask an existing Owner to configure the publisher or invite your PyPI username as Owner, then accept the invitation. See [PyPI collaborator roles](https://docs.pypi.org/project-management/managing-collaborators/).
2. Open [biomcp-cli publishing](https://pypi.org/manage/project/biomcp-cli/settings/publishing/) and [biomcp-python publishing](https://pypi.org/manage/project/biomcp-python/settings/publishing/). Compare each registered GitHub publisher with the table. If the exact entry is missing, use the GitHub form under **Add a new publisher** for that project. These projects already exist. Use the project page described in [PyPI’s setup guide](https://docs.pypi.org/trusted-publishers/adding-a-publisher/).
3. Confirm all four fields before clicking **Add**. Reload both pages and check the entries. Leave unrelated entries alone. No long-lived upload token is needed.

| GitHub publisher field | Value for both projects |
| --- | --- |
| Owner | `genomoncology` |
| Repository name | `biomcp` |
| Workflow name | `release.yml` |
| Environment name | `pypi` |

The approved tag job publishes the five platform wheels first. Only after that succeeds does it publish the version-matched `biomcp-python` wheel. Separate clean installs from PyPI must both report the candidate version. The compatibility install must also answer MCP initialization and list tools through `biomcp run` before promotion. A rehearsal skips these public operations.

## Review the project pages

Before approving the release, Ian reviews the exact page text for [biomcp-python](biomcp-python.md) and [biomcp-cli](biomcp-cli.md). The CLI wheel also ends with the MCP registry identifier in an HTML comment, which the page does not show. The staged check renders the descriptions from the wheels, opens their links and runs each displayed command. After publication, open [biomcp-python on PyPI](https://pypi.org/project/biomcp-python/) and [biomcp-cli on PyPI](https://pypi.org/project/biomcp-cli/). Check the version, installation instructions, code formatting and links on each page. Confirm the old name explains client migration and shows the unsupported 0.7.3 pin.

## Check that the MCP registry accepts the version

The [MCP registry](https://registry.modelcontextprotocol.io/) proves we own `biomcp-cli` by finding `mcp-name: io.github.genomoncology/biomcp` in PyPI's raw description. Version 1.0.1 is the first to hide that line in a comment. Until it is published, nobody has seen the registry accept it.

1. Before approving the tag, run the registry's own check on the built description. In a checkout of the [registry source](https://github.com/modelcontextprotocol/registry), pass the text below the headers of the staged wheel's `METADATA` and the name `io.github.genomoncology/biomcp` to `containsMCPNameToken`, which `internal/validators/registries/pypi.go` calls. It must return true. PyPI never takes the same version twice, so a refusal after publication needs a new version number.
2. After publication, confirm that the tag workflow's `publish-registry` job passed. Then run `python3 release/published.py registry --version "$VERSION"`, which must find the new version in the registry and install it.
