# BioMCP

Install the BioMCP command line and MCP server from PyPI.

```sh
pip install biomcp-cli
biomcp version
```

BioMCP retrieves biomedical source records for research. It does not make treatment decisions. Explore the available commands and the options for searching articles.

```sh
biomcp help
biomcp help search article
```

To connect a local MCP client, configure it to start this command over stdio.

```sh
biomcp serve
```

The client lists two tools. Use `search_tools` to discover a tool and its inputs, then `call_tool` to run it.

[BioMCP documentation](https://biomcp.org/)
