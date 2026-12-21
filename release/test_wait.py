"""Wall-clock budgets for machine waits in the test harness."""

import math
import os

WAIT_MULTIPLIER = "BIOMCP_TEST_WAIT_MULTIPLIER"
DEFAULT_WAIT_MULTIPLIER = 2


def machine_wait(seconds):
    """Scale a harness wait, leaving product deadlines to their callers."""
    multiplier = float(os.environ.get(WAIT_MULTIPLIER, DEFAULT_WAIT_MULTIPLIER))
    if not math.isfinite(multiplier) or multiplier < 1:
        raise ValueError(f"{WAIT_MULTIPLIER} must be finite and at least 1")
    return seconds * multiplier
