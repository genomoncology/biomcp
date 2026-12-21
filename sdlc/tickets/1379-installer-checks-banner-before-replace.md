# 1379 — installer-checks-banner-before-replace

Status: COMPLETE.
Landed: 7a6ffc26d307dc6b91cd2ba299d64487220917cf

Milestone: 10

## Outcome

On the automatic native download path, `release/install.sh` starts the staged executable and checks its version banner before it replaces a working executable. An explicitly requested version is checked the same way. A staged file that won't start, for example because its Linux loader is missing, leaves the existing executable in place and makes the installer exit non-zero with a plain message. Supplied-archive staging keeps its intentional behavior.

## Why

Finding 10 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md), medium, accepted as a cheaper fix before the next installer update. After checksum and archive checks, a nonempty file can replace a working executable without ever having run on that machine. The 0.9.3 installer ran the staged version first. Job j52799 reproduced success, replacement and then failure to start with a correctly checksummed synthetic archive whose loader was absent.

## Proof

- Proof: regression witness on 56f25ca7e: job j52799's synthetic archive, checksummed correctly with an absent interpreter, installs over a working stub, the installer exits 0 and the replacement can't start.
- Proof: outside-in installer cases with local inputs: a staged file that fails to start leaves the old executable and exits non-zero; a good staged file installs and reports its version; an explicitly requested version is checked; the existing installer interface cases (j52796) still pass.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `release/install.sh:115–145,185–204`, `release/artifacts.py:74–81`; the public 0.9 installer at `5641de7d7:install.sh:346–365` shows the earlier check.

## Keeps

- Keeps: checksum and archive checks; supplied-archive staging; the glibc 2.28 floor.

## Defers

- Defers: nothing.

## Changes

- Changes: `release/install.sh` and its installer cases.
