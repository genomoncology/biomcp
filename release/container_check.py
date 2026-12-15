#!/usr/bin/env python3
"""Exercise the runtime container, including installed process and MCP proofs."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from toolchain import manifest
from smoke import SCHEMA_ID, case_suite, mcp_probe, require

RUNNER_SETUP = ('mkdir /tmp/check && '
                'cp /proof/case-runner /proof/tool-runner /tmp/check/ && '
                'cp -R /proof/fixtures /tmp/check/fixtures && exec "$@"')


def container_cpus():
    host = os.cpu_count() or 4
    requested = os.environ.get("BIOMCP_JOB_WORKERS", "").strip()
    if requested:
        try:
            value = int(requested)
        except ValueError:
            raise ValueError("BIOMCP_JOB_WORKERS must be a positive integer") from None
        if value < 1:
            raise ValueError("BIOMCP_JOB_WORKERS must be a positive integer")
        return max(1, min(value, host))
    return min(4, host)


def main():
    image, arch, proof, version, *extra_args = sys.argv[1:]
    cpus = container_cpus()
    common = ["docker", "run", "--rm", "--memory", "2g", "--cpus", str(cpus), "--platform", "linux/" + arch] + extra_args
    checksum = subprocess.check_output(common + ["--entrypoint", "/usr/bin/sha256sum", image, "/usr/local/bin/biomcp"], text=True).split()[0]
    require(checksum == hashlib.sha256((Path(proof) / "biomcp").read_bytes()).hexdigest(), "container binary differs from the candidate")
    pin = manifest()['runtime-zlib']
    installed = subprocess.check_output(common + ['--entrypoint', '/usr/bin/dpkg-query', image,
                                                 '-W', '-f=${Version}', 'zlib1g'], text=True).strip()
    require(installed == pin['package'].split('=', 1)[1], 'container zlib version differs from the fixed pin')
    receipt = subprocess.check_output(common + ['--entrypoint', '/bin/cat', image,
                                               '/usr/share/doc/biomcp/runtime-zlib.sha256'], text=True).strip()
    require(receipt == pin['sha256'][arch], 'container zlib archive digest differs from the fixed pin')
    checks = ["candidate-bytes", "runtime-zlib"]
    for name in ('LICENSE', 'THIRD-PARTY-NOTICES.txt'):
        contents = subprocess.check_output(common + ['--entrypoint', '/bin/cat', image,
                                                    '/usr/share/doc/biomcp/' + name])
        require(contents == (Path(proof) / name).read_bytes(), 'container ' + name + ' differs from candidate')
    checks.append('license-notices')
    for args, key in [(["schema", SCHEMA_ID], "$id"), (["help"], "commands")]:
        result = subprocess.run(common + [image] + args, capture_output=True, text=True, check=True)
        value = json.loads(result.stdout)
        require(not result.stderr, "container command wrote stderr")
        require(value["result"][key] if key == "commands" else value[key] == SCHEMA_ID, "container command contract differs")
        checks.append("help" if key == "commands" else "schemas")
    with tempfile.TemporaryDirectory() as root:
        mcp_probe(common + ["-i", image, "serve"], os.environ.copy(), Path(root), version)
    checks.extend(["version", "mcp-all-stdout"])
    executable = common + ["-v", str(Path(proof).resolve()) + ":/proof:ro", "-e", "BIOMCP_TEST_EXECUTABLE=/usr/local/bin/biomcp", "-e", "BIOMCP_TEST_FIXTURES=/tmp/check/fixtures",
                           "--entrypoint", "/bin/sh", image, "-ec", RUNNER_SETUP, "installed-runner"]
    metadata = json.loads(subprocess.check_output(
        executable + ["/tmp/check/tool-runner", "--proof-metadata"], text=True))
    exclusions = [row["name"] for row in metadata if row["requires_repository_python"]]
    require(len(metadata) > len(exclusions), "container selection has no runtime proofs")
    selection = ["/tmp/check/tool-runner", "--proofs", "--exact"]
    for name in exclusions:
        selection.extend(["--skip", name])
    proofs = case_suite(executable + selection, os.environ.copy(), Path.cwd(),
                        Path(proof) / "fixtures", expected_filtered=len(exclusions), threads=cpus)
    require(proofs["trials"] == len(metadata) - len(exclusions),
            "container proof count differs from declared selection")
    checks.append("runner-proofs")
    executable += ["/tmp/check/case-runner"]
    summary = case_suite(executable, os.environ.copy(), Path.cwd(), Path(proof) / "fixtures", threads=cpus)
    checks.append("all-cases-and-trials")
    print(json.dumps({"artifact": "docker", "platform": "linux/" + arch, "result": "pass", "checks": checks,
                      "runtime_zlib": {"package": pin["package"], "archive_sha256": receipt},
                      "proofs": {"ran": proofs["trials"], "excluded": exclusions,
                                 "excluded_count": len(exclusions)}, **summary}))


if __name__ == "__main__":
    main()
