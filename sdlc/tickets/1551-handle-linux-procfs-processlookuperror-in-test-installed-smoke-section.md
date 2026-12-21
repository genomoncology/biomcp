# 1551 — Handle Linux procfs ProcessLookupError in test_installed_smoke_section

Status: COMPLETE.
Landed: 03523805478c3e3808b0df5b79b8f3915aebfbe8

# Handle Linux procfs ProcessLookupError in test_installed_smoke_section

## Problem

`scripts/test_installed_smoke_section.py:68` reads `/proc/<descendant>/status` after `cleanup(child.pid)` and only catches `FileNotFoundError`:

```python
status = Path('/proc') / str(descendant) / 'status'
try:
    state = next(line for line in status.read_text().splitlines() if line.startswith('State:'))
except FileNotFoundError:
    pass
```

On Linux, when a killed process disappears between `open()` and `read()` on `/proc/<pid>/status`, procfs raises `ProcessLookupError` (`[Errno 3] No such process`), not `FileNotFoundError`. `scripts/installed_smoke_section.py:37` already catches `(FileNotFoundError, ProcessLookupError)`, but the test missed `ProcessLookupError`.

After ticket 1550 restored `scripts/test_installed_smoke_section.py` to `Makefile` `script-tests`, this failed `release.yml` `source-checks` 2 for 2 on GitHub Actions `ubuntu-24.04` (public rehearsal `genomoncology/biomcp-release-rehearsal` run `49743140950`, jobs `153238137680` and `153297771059`) and reproduced 1/20 locally on Linux.

## Goal

- Update `scripts/test_installed_smoke_section.py` to catch `(FileNotFoundError, ProcessLookupError)` when checking `/proc/<descendant>/status` after `cleanup(child.pid)`.
- Add a deterministic regression test proving that `ProcessLookupError` from reading `/proc/<descendant>/status` is accepted as a terminated descendant without error (while still asserting that a still-running state like `S (sleeping)` fails).
- Verify `scripts/test_installed_smoke_section.py` passes cleanly across repeated Linux runs and passes `make handoff-check`.
- Touch no Rust code, schemas, release dates, or `release/install.sh`.
