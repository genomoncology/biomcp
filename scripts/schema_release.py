"""Generate checked-in schemas or compare them with the release schema set.

Print a baseline summary and the selected Rust contract test result.
Generation checks compatibility before writing. Only --cut and --recut write a baseline.

With --cut COMMIT, as each release does once before its tag (release/qualification.md), write the
baseline from the checked-in schemas and empty the reviews. The cut refuses unless COMMIT's schemas
are the same bytes and the schemas pass the comparison with the previous baseline and its reviews.
With --exact, as the tag workflow runs it, also fail unless the baseline names the workspace
version and an ancestor of HEAD, no review remains, and the generated schemas equal the baseline
byte for byte. Once the baseline names the workspace version, the gates' comparison is exact.

With --recut, as a ticket that changes a schema after the cut runs it on its branch (1511), write
the baseline again from the checked-in schemas. It refuses unless the baseline already names the
workspace version and the schemas pass the comparison with that baseline and the branch's reviews,
so a major bump still needs its review. The new baseline names the branch's merge base with main
as its source commit, which stays an ancestor once the branch is squashed onto main, and records
the source commit it replaced; the reviews are emptied.

With --same-major, as make compatibility-check runs it against 1.0.0's own schemas (1654), only
compare, and refuse a raised major number too.

With --changed, as the landing gate runs it (0997), compare only when the branch changed
the comparison's inputs since it left main: the reply types and their checked-in schemas
(crates/biomcp-types/), the baseline and reviews (release/schema-*), this script, or the
workspace manifest, lock file, toolchain or Makefile. When no base can be found, or HEAD is the
base itself, as main is at release, it compares (1415).
"""
import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_BASELINE = ROOT / "release/schema-baseline.json"
SCHEMAS = "crates/biomcp-types/schemas"
# The schema checks are the schemas module of the types crate's one test program (1454).
GENERATION_TEST = "schemas::checked_in_schemas_match_types"
BASE_REF = os.environ.get("SCHEMA_RELEASE_BASE", "origin/main")
INPUTS = ("crates/biomcp-types/", "release/schema-", "scripts/schema_release.py", "scripts/test_schema_release.py", ".cargo/")
WORKSPACE_FILES = ("Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml", "Makefile")


def changed():
    """Whether the branch changed an input of the comparison since it left main."""
    try:
        base = subprocess.run(["git", "merge-base", "HEAD", BASE_REF], check=True,
                              capture_output=True, text=True).stdout.strip()
        # Names only, without rename detection, so a partial clone fetches no file contents.
        listed = subprocess.run(["git", "diff", "-z", "--name-only", "--no-renames", base, "HEAD"],
                                check=True, capture_output=True).stdout
    except subprocess.CalledProcessError as error:
        detail = os.fsdecode(error.stderr or b"").strip()
        print(f"schema-release: no base from {BASE_REF} ({detail}); comparing", flush=True)
        return True
    head = subprocess.run(["git", "rev-parse", "HEAD"], check=True, capture_output=True,
                          text=True).stdout.strip()
    if base == head:
        print(f"schema-release: HEAD is {BASE_REF} itself, so no branch narrows the inputs; comparing",
              flush=True)
        return True
    paths = [os.fsdecode(path) for path in listed.split(b"\0") if path]
    inputs = [path for path in paths if path in WORKSPACE_FILES or path.startswith(INPUTS)]
    print(f"schema-release base={base} inputs={','.join(inputs[:5]) or 'none'}"
          f"{',...' if len(inputs) > 5 else ''}", flush=True)
    return bool(inputs)


def run_schema_test(name, environment, nocapture=False):
    command = [
        "cargo", "test", "--locked", "-p", "biomcp-types", "--features", "schema",
        "--test", "types", name, "--", "--exact",
    ]
    if nocapture:
        command.append("--nocapture")
    result = subprocess.run(command, cwd=ROOT, env=environment,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(result.stdout, end="", flush=True)
    result.check_returncode()
    passed = re.findall(rf"^test {re.escape(name)} \.\.\. ok$", result.stdout, re.MULTILINE)
    summaries = re.findall(
        r"^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; [0-9]+ filtered out",
        result.stdout, re.MULTILINE,
    )
    if len(passed) != 1 or len(summaries) != 1:
        raise ValueError(f"{name} must run and pass exactly once; check the schema feature and test target")


def generate():
    run_schema_test(GENERATION_TEST, dict(os.environ, UPDATE_SCHEMAS="1"))


def load_baseline(path):
    metadata = json.loads(path.read_text())
    if not isinstance(metadata, dict):
        raise ValueError("baseline manifest must be an object")
    required = {"version", "status", "source_commit", "archive", "sha256", "schemas"}
    if set(metadata) - {"recut_from"} != required:
        raise ValueError("baseline manifest fields differ")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", str(metadata.get("version"))):
        raise ValueError("invalid baseline version")
    if metadata.get("status") not in ("provisional-candidate", "release-candidate", "released"):
        raise ValueError("baseline status must identify a provisional candidate, release candidate or released set")
    if not re.fullmatch(r"[0-9a-f]{40}", str(metadata.get("source_commit"))):
        raise ValueError("invalid baseline source commit")
    if "recut_from" in metadata and not re.fullmatch(r"[0-9a-f]{40}", str(metadata["recut_from"])):
        raise ValueError("invalid baseline re-cut source commit")
    archive = metadata.get("archive")
    if not isinstance(archive, str) or Path(archive).name != archive:
        raise ValueError("baseline archive must be a sibling filename")
    names = metadata.get("schemas")
    if (not isinstance(names, list) or not names or
            any(not isinstance(name, str) or not re.fullmatch(r"[a-z0-9-]+\.json", name)
                for name in names) or len(set(names)) != len(names)):
        raise ValueError("invalid baseline schema inventory")
    data = (path.parent / archive).read_bytes()
    if hashlib.sha256(data).hexdigest() != metadata.get("sha256"):
        raise ValueError("baseline archive checksum differs")
    return metadata, data


def extract_baseline(metadata, data, destination):
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        members = archive.getmembers()
        names = [member.name for member in members]
        if sorted(names) != sorted(metadata.get("schemas")):
            raise ValueError("baseline archive inventory differs")
        for member in members:
            if not member.isfile():
                raise ValueError("baseline archive must contain only schema files")
            stream = archive.extractfile(member)
            if stream is None:
                raise ValueError("baseline schema cannot be read")
            schema = stream.read()
            if not isinstance(json.loads(schema), dict):
                raise ValueError("baseline schema must be an object")
            (destination / member.name).write_bytes(schema)


def check(path, skip_generation=False, same_major=False):
    metadata, data = load_baseline(path)
    with tempfile.TemporaryDirectory(prefix="biomcp-schema-baseline-") as folder:
        extract_baseline(metadata, data, Path(folder))
        print(f"Schema baseline: {metadata.get('version')} "
              f"({metadata.get('status')}, {metadata.get('source_commit')})", flush=True)
        environment = dict(os.environ, BIOMCP_SCHEMA_BASELINE=folder)
        reviews = path.with_name("schema-reviews.json")
        environment.pop("BIOMCP_SCHEMA_REVIEWS", None)
        if reviews.exists():
            environment["BIOMCP_SCHEMA_REVIEWS"] = str(reviews.resolve())
        environment.pop("BIOMCP_SCHEMA_SAME_MAJOR", None)
        if same_major:
            environment["BIOMCP_SCHEMA_SAME_MAJOR"] = "1"
        # Run the release comparison, and the default generation/drift check unless an earlier gate stage ran it.
        environment.pop("UPDATE_SCHEMAS", None)
        run_schema_test("schemas::generated_schemas_preserve_release_contracts", environment, nocapture=True)
        if not skip_generation:
            run_schema_test(GENERATION_TEST, environment)


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout


def folder_schemas(folder):
    """Every file in a schema folder, by name."""
    return {path.name: path.read_bytes() for path in sorted(folder.iterdir()) if path.is_file()}


def committed_schemas(commit):
    """Every file in a commit's schema folder, by name."""
    data = git("archive", "--format=tar", commit, SCHEMAS)
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as tree:
        return {Path(member.name).name: tree.extractfile(member).read()
                for member in tree.getmembers() if member.isfile()}


def workspace_version():
    with (ROOT / "Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest).get("workspace", {}).get("package", {}).get("version")
    if not isinstance(version, str):
        raise ValueError("Cargo.toml names no workspace package version")
    return version


def differences(old, new):
    names = sorted(name for name in old.keys() | new.keys() if old.get(name) != new.get(name))
    return f"{len(names)} differ: {', '.join(names[:5])}{', ...' if len(names) > 5 else ''}"


def pack(schemas):
    """A tar.gz of the schemas whose bytes depend only on their names and contents."""
    raw = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as packed:
        with tarfile.open(fileobj=packed, mode="w", format=tarfile.USTAR_FORMAT) as tree:
            for name, data in sorted(schemas.items()):
                member = tarfile.TarInfo(name)
                member.size, member.mode = len(data), 0o644
                tree.addfile(member, io.BytesIO(data))
    return raw.getvalue()


def cut(path, commit):
    if not commit:
        raise ValueError("the cut needs the main commit whose schemas it holds; pass SOURCE_COMMIT")
    source = git("rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
    schemas, committed = folder_schemas(ROOT / SCHEMAS), committed_schemas(source)
    if not schemas or committed != schemas:
        raise ValueError(f"the checked-in schemas are not those of {source}; {differences(committed, schemas)}")
    print("schema-release: comparing with the previous baseline before the cut", flush=True)
    check(path)
    write_baseline(path, schemas, source)
    print(f"Schema baseline cut: {len(schemas)} schemas from {source}; reviews emptied", flush=True)


def recut(path):
    """Cut this version's baseline again on a branch whose schemas changed after the cut (1511)."""
    previous = load_baseline(path)[0]
    if previous["version"] != workspace_version():
        raise ValueError(f"baseline version {previous['version']} is not the workspace version "
                         f"{workspace_version()}; a re-cut follows this version's cut, so cut instead")
    schemas = folder_schemas(ROOT / SCHEMAS)
    if not schemas:
        raise ValueError(f"no checked-in schemas in {SCHEMAS}")
    base = git("merge-base", "HEAD", BASE_REF).decode().strip()
    print(f"schema-release: comparing with the {previous['version']} baseline and the branch's "
          "reviews before the re-cut", flush=True)
    check(path)
    write_baseline(path, schemas, base, recut_from=previous["source_commit"])
    print(f"Schema baseline re-cut: {len(schemas)} schemas, source commit {base} (merge base with "
          f"{BASE_REF}), replacing {previous['source_commit']}; reviews emptied", flush=True)


def write_baseline(path, schemas, source, recut_from=None):
    archive = pack(schemas)
    name = f"{path.stem}.tar.gz"
    (path.parent / name).write_bytes(archive)
    metadata = {
        "version": workspace_version(), "status": "release-candidate", "source_commit": source,
        "archive": name, "sha256": hashlib.sha256(archive).hexdigest(), "schemas": sorted(schemas),
    }
    if recut_from is not None:
        metadata["recut_from"] = recut_from
    path.write_text(json.dumps(metadata, indent=2) + "\n")
    path.with_name("schema-reviews.json").write_text("{}\n")
    load_baseline(path)


def released_here(path):
    """Refuse a baseline that is not this version's cut, made from this commit's history, with no review."""
    metadata, _ = load_baseline(path)
    if metadata["version"] != workspace_version():
        raise ValueError(f"baseline version {metadata['version']} is not the workspace version "
                         f"{workspace_version()}; cut the release baseline")
    reviews = path.with_name("schema-reviews.json")
    if not reviews.exists() or json.loads(reviews.read_text()) != {}:
        raise ValueError(f"{reviews.name} must be {{}} once the baseline is cut; cut the release baseline")
    source = metadata["source_commit"]
    found = subprocess.run(["git", "merge-base", "--is-ancestor", source, "HEAD"], cwd=ROOT,
                           capture_output=True, text=True)
    if found.returncode == 1:
        raise ValueError(f"baseline source commit {source} is not an ancestor of HEAD")
    if found.returncode:
        raise ValueError(f"cannot tell whether {source} is an ancestor of HEAD: {found.stderr.strip()}; "
                         "fetch the full history")


def exact(path, skip_generation=False):
    released_here(path)
    check(path, skip_generation=skip_generation)
    metadata, data = load_baseline(path)
    with tempfile.TemporaryDirectory(prefix="biomcp-schema-baseline-") as folder:
        extract_baseline(metadata, data, Path(folder))
        baseline, generated = folder_schemas(Path(folder)), folder_schemas(ROOT / SCHEMAS)
    # The check above (or the gate's biomcp-types library tests) showed the checked-in schemas are the generated ones.
    if baseline != generated:
        raise ValueError(f"generated schemas are not the baseline's; {differences(baseline, generated)}")
    print(f"Schema baseline equals the generated schemas: {len(generated)} files", flush=True)


def compare(path, skip_generation=False):
    """The gates' comparison: exact once the baseline names the workspace version (1495)."""
    if load_baseline(path)[0]["version"] == workspace_version():
        exact(path, skip_generation=skip_generation)
    else:
        check(path, skip_generation=skip_generation)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, default=DEFAULT_BASELINE)
    parser.add_argument("--check-generation", action="store_true", help="compare checked-in schemas with types")
    parser.add_argument("--generate", action="store_true", help="regenerate checked-in schemas")
    parser.add_argument("--changed", action="store_true",
                        help="compare only when the branch changed the comparison's inputs")
    parser.add_argument("--with-tests", action="store_true",
                        help="also run scripts/test_schema_release.py when the comparison runs")
    parser.add_argument("--cut", metavar="COMMIT",
                        help="write the baseline from the checked-in schemas, which must equal COMMIT's")
    parser.add_argument("--recut", action="store_true",
                        help="cut this version's baseline again from a branch whose schemas changed")
    parser.add_argument("--exact", action="store_true",
                        help="also require the generated schemas to equal the baseline")
    parser.add_argument("--same-major", action="store_true",
                        help="compare only, and also refuse a raised major number")
    args = parser.parse_args()
    try:
        if args.generate:
            generate()
        elif args.check_generation:
            environment = os.environ.copy()
            environment.pop("UPDATE_SCHEMAS", None)
            run_schema_test(GENERATION_TEST, environment)
        elif args.same_major:
            check(args.baseline, skip_generation=True, same_major=True)
        elif args.cut is not None:
            cut(args.baseline, args.cut)
        elif args.recut:
            recut(args.baseline)
        elif args.exact:
            exact(args.baseline)
        elif not args.changed or changed():
            compare(args.baseline, skip_generation=os.environ.get("BIOMCP_SCHEMAS_MATCHED") == "1")
            if args.with_tests:
                test_env = dict(os.environ)
                test_env.pop("BIOMCP_SCHEMAS_MATCHED", None)
                subprocess.run([sys.executable, str(ROOT / "scripts/test_schema_release.py")],
                               cwd=ROOT, env=test_env, check=True)
    except (OSError, ValueError, tarfile.TarError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"schema release gate: {error}\n")


if __name__ == "__main__":
    main()
