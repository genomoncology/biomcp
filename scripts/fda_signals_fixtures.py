"""Make public-surface replay fixtures for a synthetic FDA archive."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FDA = "https://www.fda.gov/drugs/fda-adverse-event-monitoring-system-aems/"
CURRENT = FDA + "new-safety-information-or-potential-signals-serious-risks-identified-fda-adverse-event-monitoring"
ARCHIVE = FDA + "archived-quarterly-reports-new-safety-information-or-potential-signals-serious-risks-identified-fda"
REPORT = "https://web.archive.org/web/20251214084339/https://www.fda.gov/drugs/example-report"


def put(root, url, body):
    digest = hashlib.sha256(b"GET\0" + url.encode()).hexdigest()
    record = {"method": "GET", "source": "fda-safety-signals", "url": url,
              "exchanges": [{"status": 200, "content_type": "text/html", "delay_ms": 0,
                             "body": {"kind": "text", "value": body}}]}
    (root / f"{digest}.json").write_text(json.dumps(record, indent=2) + "\n")


def main():
    root = ROOT / "tests/replies/drug/safety-signals-archive/fda-safety-signals"
    root.mkdir(parents=True, exist_ok=True)
    active = FDA + "example-current-report"
    put(root, CURRENT, f'<a href="{active}">July - September 2026</a>')
    put(root, ARCHIVE, f'<a href="{REPORT}">October - December 2026</a>')
    put(root, active, """<table><tr><th>Product Name</th><th>Potential Signal</th><th>Additional Information</th></tr>
<tr><td>Active medicine</td><td>Active signal</td><td>Follow-up.</td></tr></table>""")
    put(root, REPORT, """<table><tr><th>Product Name</th><th>Potential Signal</th><th>Additional Information</th></tr>
<tr><td>Example archive medicine</td><td>Example archive signal</td><td>Follow-up.</td></tr></table>""")


if __name__ == "__main__":
    main()
