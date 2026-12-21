"""Capture FDA-owned archive tables, excluding the archive carrier's page furniture."""
import base64
import gzip
import html
import json
import re
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "crates/biomcp-adapters/src/fda_signals"
TABLE = re.compile(r"<table\b[^>]*>.*?</table>", re.IGNORECASE | re.DOTALL)
ROW = re.compile(r"<tr\b[^>]*>(.*?)</tr>", re.IGNORECASE | re.DOTALL)
CELL = re.compile(r"<(th|td)\b([^>]*)>(.*?)</\1>", re.IGNORECASE | re.DOTALL)
SPAN = re.compile(r"\b(rowspan|colspan)\s*=\s*['\"]?(\d+)", re.IGNORECASE)


def text(value):
    return " ".join(html.unescape(re.sub(r"<[^>]+>", " ", value)).split())


def table_from(body):
    for table in TABLE.findall(body):
        rows = [CELL.findall(row) for row in ROW.findall(table)]
        headings = [text(cell).lower() for _, _, cell in rows[0]] if rows else []
        if len(headings) != 3 or not (
            headings[0].startswith("product name")
            and "potential signal" in headings[1]
            and headings[2].startswith("additional information")
        ):
            continue
        def cell_markup(cell):
            tag, attrs, value = cell
            tag = tag.lower()
            spans = "".join(f' {name.lower()}="{count}"' for name, count in SPAN.findall(attrs))
            return f"<{tag}{spans}>{html.escape(text(value), quote=False)}</{tag}>"
        data_rows = [
            row for row in rows
            if not (len(row) == 1 and text(row[0][2]) == "No new safety information to report at this time.")
        ]
        return "<table>" + "".join(
            "<tr>" + "".join(cell_markup(cell) for cell in row) + "</tr>" for row in data_rows
        ) + "</table>"
    raise ValueError("FDA quarterly table was not found")


def main():
    label = lambda quarter: quarter.replace("–", "-")
    seed = json.loads((ROOT / "seed.json").read_text())
    known = {label(report["quarter"]) for report in seed["reports"]}
    missing = [report for report in json.loads((ROOT / "archive.json").read_text())["reports"]
               if label(report["quarter"]) not in known]
    captured = []
    for report in missing:
        try:
            with urllib.request.urlopen(report["path"], timeout=15) as response:
                contents = response.read(2 * 1024 * 1024 + 1)
                if len(contents) > 2 * 1024 * 1024:
                    raise ValueError("source body exceeded the report ceiling")
            captured.append(dict(report, table=table_from(contents.decode("utf-8", "replace"))))
            print(report["quarter"], "captured", flush=True)
        except (OSError, ValueError) as error:
            print(report["quarter"], type(error).__name__, str(error), flush=True)
        time.sleep(1)
    print("FDA_ARCHIVE_CAPTURE " + base64.b64encode(
        gzip.compress(json.dumps(captured, ensure_ascii=False).encode())
    ).decode(), flush=True)
    if len(captured) != len(missing):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
