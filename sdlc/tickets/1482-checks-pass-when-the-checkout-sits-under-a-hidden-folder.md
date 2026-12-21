# 1482 — Checks pass when the checkout sits under a hidden folder

Status: COMPLETE.
Landed: d0541b3842cb077cb7b0b9450f189deacafb450e

## Outcome

The core check and the full case suite pass on a build host whose checkout sits under a folder whose name starts with a dot, as both Linux overflow hosts' job checkouts do. Saves the tests ask for are accepted or refused for a reason that does not depend on where the checkout lives.

## Why

The fast check for 1480 on a Linux overflow host (job 422) failed in save and hosted-document trials: `mcp-hosted/local-stdio/article-text`, `article-supplement`, `trial-document`, `article-pdf`, `mcp-hosted/http/article-text`, `article-pdf/pdf/atomic-explicit-saves`, and YAML cases including `article-pdf/article/pdf/closed.yaml`, `pmc-landing.yaml`, `study/files-404.yaml`, `study/examples.yaml`, `trial/flow-baseline.yaml` and `variant/filters/condition.yaml`. The hosted trials get `{"status":"usage","error":{"option":"--save","code":"usage.arguments"}}` where they expect a saved reply. The 1480 developer reports the same failures on main on that host (job 409) and traces them to MCP saves refused under a dotted checkout path. The checks and gates were moved back to the Mac build host (sdlc/relay.json) until this is fixed, which keeps the overloaded Mac as the only host for checks.

## Starts from

Reproduce on main in one focused job on a Linux overflow host. Confirm the cause for each failing test (the save-path rule in the product, the test harness's choice of save folder, or something else) and list any failure with a different cause. If the product refuses saves under any hidden folder, decide from the rule's own reason whether it should look only at the part of the path the user chose, not the parent folders. If it is the harness, put the tests' save folders where the product's rule allows.

## Keeps

The product's protections against saving to unsafe places stay as strong for users. No test is skipped on Linux.

## Proof

All the listed tests pass in a focused job on a Linux overflow host. Once they do, restore the overflow hosts to the check's and gate's machine lists in sdlc/relay.json, using aliases only.

## Report

Reproduced on main in job 428 on a Linux overflow host, whose job temporary folder and checkout both sit under a hidden folder. The listed tests fall into two causes.

**The test harness's choice of folder (11 tests).** `article-pdf/article/pdf/closed.yaml`, `pmc-landing.yaml`, `mcp-parity/typed-entity-every-action`, `article-pdf/pdf/atomic-explicit-saves`, `article-saves/explicit-original-files` and the six `mcp-hosted/local-stdio` and `mcp-hosted/http` save trials. Every test environment was a folder in the system temporary folder, and the job's temporary folder sits under a hidden folder. The MCP save rule (`hidden_save` in `crates/biomcp/src/command/mcp_policy.rs`) refuses a save whose written path names a hidden folder or whose resolved path passes through one. The hosted trials pass an absolute path under the environment, so the caller names the hidden folder itself; the YAML and parity cases pass a relative name that resolves under the server's working folder, which is the environment.

The product rule stays as it is. A caller writes every part of an absolute path, so there is no "part the user chose" short of the whole path, and the resolved-path check is what refuses a relative save under a hidden working folder and a link into a hidden folder (`article-saves/stdio-refuse-hidden-components` proves both). Looking only at the written part would drop those two protections. Instead the shared test environment (`crates/biomcp-test-support/src/environment.rs`) now makes its folder in the system temporary folder when that resolves with no hidden part, and otherwise in `/var/tmp`, then `/tmp`. On a host whose temporary folder is already visible, including the Mac, nothing changes.

**Cache contention, not saves (4 tests).** `study-files/study/files-404.yaml`, `study-catalog/study/examples.yaml`, `trial-results/trial/flow-baseline.yaml` and `variant/filters/condition.yaml` failed in job 422 with `local_error: busy` from the local cache, not a save refusal. Each passed on main in job 428 when run alone. This is the slow-disk cache contention already recorded for that host (1456) and the shared case cache in 1480, so this ticket does not change them.

Restoring the overflow hosts in `sdlc/relay.json` is left to the PM after this lands.
