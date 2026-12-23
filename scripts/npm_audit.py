"""Screen both npm locks using the registry's bulk advisory API, including SDK aliases."""

import json
import urllib.request
from pathlib import Path

SITE = Path("site/package-lock.json")
INTEROP = Path("tests/interop/package-lock.json")

# The registry returns advisories per package, so query these exact test pins separately.
LEGACY = {
    "@modelcontextprotocol/sdk": {"1.0.4", "1.11.0", "1.13.3", "1.25.3"},
    "@hono/node-server": {"1.19.19"},
    "zod": {"3.25.76"},
}
ACCEPTED = {
    "@modelcontextprotocol/sdk": {
        "GHSA-345p-7cg4-v4c7": "Each local client gets its own replay process.",
        "GHSA-w48q-cv73-mx4w": "Stdio clients open no HTTP listener.",
        "GHSA-8r9q-7v3j-jr4g": "Only a fixed local fixture supplies client input.",
        "GHSA-22jm-h49p-29qw": "The test never requests experimental tasks.",
        "GHSA-46jr-4wx8-v453": "No SDK HTTP server validates incoming requests.",
        "GHSA-rvq5-wwqv-78pq": "No SDK bearer authentication runs.",
        "GHSA-f897-62hf-6gxq": "No SDK HTTP server accepts request bodies.",
        "GHSA-6prh-2h8m-c8cw": "Stdio transport follows no HTTP redirects.",
        "GHSA-6qxp-vccf-f47h": "The local replay uses no OAuth or credentials.",
    },
    "@hono/node-server": {"GHSA-rmxm-3fg6-px4f": "The clients serve no static files."},
    "zod": {"GHSA-mrhx-c7xc-m3w5": "Client validation reads a fixed local replay."},
}


def advisories(packages):
    payload = {name: sorted(versions) for name, versions in packages.items()}
    request = urllib.request.Request(
        "https://registry.npmjs.org/-/npm/v1/security/advisories/bulk",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)


def audit(lock):
    regular, legacy = {}, {}
    for path, entry in json.loads(lock.read_text())["packages"].items():
        if path:
            name = entry.get("name", path.rsplit("node_modules/", 1)[-1])
            version = entry["version"]
            exempt_pin = lock == INTEROP and version in LEGACY.get(name, ())
            packages = legacy if exempt_pin else regular
            packages.setdefault(name, set()).add(version)
    if not regular and not legacy:
        raise ValueError(f"{lock} contains no packages")
    failures = 0
    for packages, accepted in ((regular, {}), (legacy, ACCEPTED)):
        if not packages:
            continue
        for name, alerts in advisories(packages).items():
            if name not in packages or not isinstance(alerts, list) or not alerts:
                raise ValueError(f"Unexpected npm audit response for {name}")
            for alert in alerts:
                advisory = alert["url"].removeprefix("https://github.com/advisories/")
                reason = accepted.get(name, {}).get(advisory)
                print(lock, name, advisory, "accepted" if reason else "failed", reason or alert["title"])
                if not reason:
                    failures += 1
    return failures


if __name__ == "__main__":
    raise SystemExit(int(bool(sum(audit(lock) for lock in (SITE, INTEROP)))))
