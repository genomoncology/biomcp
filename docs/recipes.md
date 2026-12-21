# Worked commands

Generated with `make docs-generate`. The documentation check replays the same cases through the CLI and MCP. Each excerpt shows selected fields from a recorded reply. Live replies can differ.

## Which BioMCP version is installed?

```sh
biomcp version
```

```text
biomcp 1.0.0
```

## Which source record identifies KRAS?

```sh
biomcp get gene KRAS
```

```json
{
  "symbol": "KRAS",
  "hgnc_id": "HGNC:6407"
}
```

## Which PubMed articles match AKT1 E17K?

```sh
biomcp search article 'AKT1 E17K'
```

```json
{
  "total": 192,
  "pmid": "33377972"
}
```

## Which registered trials match melanoma?

```sh
biomcp search trial --condition melanoma
```

```json
{
  "total": 3780,
  "nct_id": "NCT04631731"
}
```
