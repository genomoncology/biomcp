//! Feature variant-alphagenome: required keys stop before variant resolution or any provider request.
use super::launch::Environment;
use serde_json::Value;

pub(super) fn invoke(env: &Environment, args: &[String], exit: i32) -> Result<Value, String> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.code() != Some(exit) || output.stderr.is_empty() != (exit == 0) {
        return Err(format!(
            "AlphaGenome command failed: {:?}; {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}
