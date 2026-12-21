//! Wall-clock budgets for machine waits in the test harness.
use std::time::Duration;

const WAIT_MULTIPLIER: &str = "BIOMCP_TEST_WAIT_MULTIPLIER";
const DEFAULT_WAIT_MULTIPLIER: f64 = 2.0;

/// Scale a harness wait. Keep deadlines or timings asserted by a test fixed.
#[must_use]
pub fn machine_wait(duration: Duration) -> Duration {
    let multiplier = match std::env::var(WAIT_MULTIPLIER) {
        Err(std::env::VarError::NotPresent) => Some(DEFAULT_WAIT_MULTIPLIER),
        Err(std::env::VarError::NotUnicode(_)) => None,
        Ok(value) => value.parse::<f64>().ok(),
    }
    .filter(|multiplier| multiplier.is_finite() && *multiplier >= 1.0);
    assert!(
        multiplier.is_some(),
        "{WAIT_MULTIPLIER} must be a finite number of at least 1"
    );
    duration.mul_f64(multiplier.unwrap_or(DEFAULT_WAIT_MULTIPLIER))
}
