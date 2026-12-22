# 1629 PyPI page describes BioMCP and hides the registry line

Status: COMPLETE.
Kind: bug
Caused by: unknown
Milestone: 1.0.1.
Found in: 1.0.0.
Files: release/artifacts.py, release/notices.py, release/check_pypi.py, release/biomcp-cli.md, release/pypi.md, release/test_licenses.py, release/test_docs.py, release/test_artifacts.py

## Outcome

The `biomcp-cli` page on PyPI has search keywords, categories and a summary that says what BioMCP is, and no longer ends with a line meant for machines.

## Evidence

The live 1.0.0 page ends with the visible text `mcp-name: io.github.genomoncology/biomcp`. Ian noticed it. The MCP registry reads it to prove we own the package.

The registry accepts it hidden. Checked 2026-12-21 at registry commit `4fff315d9`: its [package docs](https://github.com/modelcontextprotocol/registry/blob/main/docs/modelcontextprotocol-io/package-types.mdx) show `<!-- mcp-name: … -->` for PyPI, and `internal/validators/registries/pypi.go` looks for the text in PyPI's raw description, allowing a space or `-->` after it.

PyPI's 0.9.3 record has five keywords and six categories. `METADATA` in the released `biomcp_cli-1.0.0` Linux wheel has neither, and its summary is "BioMCP CLI and MCP server".

## Decisions

- The page ends with `<!-- mcp-name: io.github.genomoncology/biomcp -->`, on its own line.
- Summary: "Biomedical MCP server and command line tool: PubMed, ClinicalTrials.gov, ClinVar, openFDA and more".
- Keywords: mcp, biomedical, bioinformatics, pubmed, clinical-trials, clinvar, openfda, genomics, ai-agents.
- Categories: restore 0.9.3's: Development Status :: 4 - Beta becomes 5 - Production/Stable; Environment :: Console; Intended Audience :: Science/Research; License :: OSI Approved :: MIT License; Programming Language :: Rust; Topic :: Scientific/Engineering :: Bio-Informatics.
- Leave the registry entry alone. 1647 adds the hosted address there.

## Starts from

`release/artifacts.py` (the `biomcp-cli` metadata), `release/biomcp-cli.md`, `release/notices.py` (`MARKER`), `release/test_licenses.py`, `release/test_docs.py`, `release/test_artifacts.py`, `release/check_pypi.py`, `release/pypi.md`.

## Keeps

The exact `mcp-name` text the registry matches, license files, page text and `biomcp-python`'s own metadata.

## Proof

- `release/test_docs.py` reads the built wheel's metadata and expects the exact summary, nine keywords, six categories and the hidden line. It fails today.
- Rendering the page as PyPI does (`readme_renderer`) shows no `mcp-name` text, and the raw description still holds it.
- **Left open when this lands:** after 1.0.1 is published, the registry accepts the new version. Nobody can prove that before the release, so don't claim it. Write the step in `release/pypi.md`, where whoever publishes will see it, because this page is deleted at landing. If it refuses, republish needs a new version number, so run the registry's own check against the built description first.
- `python -m twine check` accepts the wheel.
