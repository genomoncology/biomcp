"""Remake the Purple Book roster that BioMCP ships from FDA's monthly CSV.

Usage: python3 scripts/purple_book_seed.py MONTHLY_CSV

Download the newest month's CSV from https://purplebooksearch.fda.gov/downloads. The script keeps
every row and both sections, and drops the columns BioMCP doesn't read. It names the applicant on
biosimilar rows only.
"""

import csv
import io
from pathlib import Path
import sys

SEED = Path(__file__).resolve().parents[1] / "crates/biomcp-adapters/src/purple_book/seed.csv"


def project(monthly, columns):
    rows = list(csv.reader(io.StringIO(monthly)))
    headers = [row for row in rows if row and row[0] == columns[0]]
    if len(headers) != 2 or headers[0] != headers[1]:
        raise ValueError("expected the same header above the changes and above the full roster")
    kept = [headers[0].index(column) for column in columns]
    license_type = headers[0].index("License Type")
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    for row in rows:
        values = [row[index] if index < len(row) else "" for index in kept]
        if row and row[0] != columns[0] and not row[license_type].startswith("351(k)"):
            values[columns.index("Applicant")] = ""
        writer.writerow(values)
    return out.getvalue()


def main():
    current = SEED.read_text(encoding="utf-8")
    columns = next(row for row in csv.reader(io.StringIO(current)) if row and row[0] == "N/R/U")
    monthly = Path(sys.argv[1]).read_bytes().decode("utf-8-sig")
    SEED.write_text(project(monthly, columns), encoding="utf-8")
    print(monthly.splitlines()[0].rstrip(","))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main()
