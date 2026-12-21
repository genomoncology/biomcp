# biomcp-python now installs BioMCP 1.0

BioMCP gives AI assistants and people source records about genes, variants, drugs, diseases, clinical trials and articles. Version 1.0 is a new program that runs on the command line and as an MCP server. This package installs the same version of [biomcp-cli](https://pypi.org/project/biomcp-cli/), and either name works.

```sh
pip install --upgrade biomcp-python
biomcp version
biomcp get gene BRAF
```

## Does your Python code import biomcp?

Stay on 0.7.3, the last version with the Python library:

```sh
pip install "biomcp-python==0.7.3"
```

Version 0.7.3 no longer gets updates. In 1.0, `import biomcp` stops with an error that gives this same command.

## Do you use it with Claude or another AI app?

- **If your app starts `biomcp run`,** it still works. Restart the app so it loads the new tools. `biomcp serve` is the new name for the same command.
- **If your prompts name old tools,** such as `think` or `article_searcher`, remove those names. The app now lists two tools, `search_tools` and `call_tool`, which reach everything.
- **If you run `biomcp run --mode streamable_http` or `--mode worker`,** change it to `biomcp serve --http 127.0.0.1:8000` and connect to `http://127.0.0.1:8000/mcp`. The old `/sse` address is gone.
- **If you would rather install nothing,** add `https://biomcp.org/mcp` as a connector in Claude or ChatGPT.

## Commands

The new commands put the action first: `biomcp search article "BRAF melanoma"` replaces `biomcp article search`. Replies are JSON; add `--format md` for text to read.

See the [upgrade guide](../docs/upgrade.md), the [documentation](https://biomcp.org) and the [source code](https://github.com/genomoncology/biomcp). BioMCP is for research. It does not make treatment decisions.
