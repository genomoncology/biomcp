//! Execute canonical case steps and assert their actual emitted bytes.
use super::{
    Step, Value, assertions, launch, mcp, pathway_budgets, protocol::typed_followups, research,
    schema,
};
use std::{io::Write, process::Stdio};
#[path = "next_values.rs"]
pub(super) mod next_values;
pub(super) fn run_step(
    step: &Step,
    environment: &launch::Environment,
    expectations: &assertions::Expectations<'_>,
    registry: &schema::Registry,
    replay: Option<&std::path::Path>,
    paired_json: Option<&Value>,
) -> Result<Value, String> {
    let globals = environment.globals(replay, step.offline);
    let cli = step
        .run
        .as_ref()
        .map(|args| {
            cli(
                args,
                step,
                environment,
                expectations,
                registry,
                &globals,
                paired_json,
            )
        })
        .transpose()?;
    if let (Some(cli), Some(args)) = (&cli, &step.run) {
        names_argument(cli, args)?;
        line_breaks_read_as_text(cli)?;
        name_reads_recorded(cli)?;
        next_values::check(&Value::from(args.clone()), cli, registry.words(), replay)?;
    }
    let mut answer = if let Some(args) = &step.mcp {
        Some(run_mcp(
            args,
            step,
            environment,
            expectations,
            registry,
            &globals,
            cli.as_ref(),
        )?)
    } else {
        cli
    };
    if let (Some(args), Some(result)) = (&step.mcp, &answer) {
        next_values::check(&Value::from(args.clone()), result, registry.words(), replay)?;
    }
    if let Some(call) = &step.mcp_call {
        let value = named(call, step, environment, expectations, &globals)?;
        names_argument(&value, &call.name)?;
        line_breaks_read_as_text(&value)?;
        name_reads_recorded(&value)?;
        next_values::check(&call.arguments, &value, registry.words(), replay)?;
        answer = Some(value);
    }
    answer.ok_or_else(|| "step requires run, mcp or mcp_call".into())
}

fn run_mcp(
    args: &[String],
    step: &Step,
    environment: &launch::Environment,
    expectations: &assertions::Expectations<'_>,
    registry: &schema::Registry,
    globals: &[String],
    cli: Option<&Value>,
) -> Result<Value, String> {
    let (result, text) = if step.hosted {
        mcp::call_text_hosted(environment, args, step.is_error, globals)?
    } else if step.http {
        mcp::call_text_http(environment, args, step.is_error, globals)?
    } else {
        mcp::call_text_with_globals(environment, args, step.is_error, globals)?
    };
    let typed = cli.is_some() && environment.typed_mcp().map_err(|error| error.to_string())?;
    if typed {
        let tools = research::catalog(environment, globals)?;
        research::validate_reply_schema(&tools, "biomcp", &result)?;
        typed_followups::check_next(&result, &tools, &mut 0)?;
    } else {
        registry.validate(&result, args, !step.is_error)?;
        if step.is_error || !narrowed(args) {
            super::reply_readback::check(text.as_bytes(), &result, true)?;
        }
    }
    pathway_budgets::help(&result, args, "mcp")?;
    assertions::check(text.as_bytes(), step, expectations)?;
    if step.full_output_bytes {
        writeln!(
            std::io::stderr(),
            "RAW_OUTPUT mcp-text {:?} {}",
            args,
            text.len()
        )
        .map_err(|e| e.to_string())?;
    }
    names_argument(&result, args)?;
    line_breaks_read_as_text(&result)?;
    name_reads_recorded(&result)?;
    if let Some(cli) = cli {
        if typed {
            parity(
                &typed_followups::data(cli),
                &typed_followups::data(&result),
                args,
            )?;
        } else {
            parity(cli, &result, args)?;
        }
    }
    Ok(result)
}

fn cli(
    args: &[String],
    step: &Step,
    environment: &launch::Environment,
    expectations: &assertions::Expectations<'_>,
    registry: &schema::Registry,
    globals: &[String],
    paired_json: Option<&Value>,
) -> Result<Value, String> {
    let command_args = launch::arguments(args, globals);
    let mut command = environment.command(env!("CARGO_BIN_EXE_biomcp"), &command_args);
    let output = output(&mut command, step.stdin.as_deref())?;
    if output.status.code() != Some(step.exit) {
        return Err(format!(
            "exit: expected {}, actual {:?}; command: {:?}; stderr: {}; stdout: {}",
            step.exit,
            output.status.code(),
            args,
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
                .chars()
                .take(2000)
                .collect::<String>()
        ));
    }
    let markdown = assertions::markdown(step);
    if step.exit == 0 && !output.stderr.is_empty() {
        return Err("successful command wrote to stderr".into());
    }
    let error_view = markdown && step.exit != 0;
    if error_view && !output.stdout.is_empty() {
        return Err("Markdown error wrote to stdout".into());
    }
    if markdown {
        let view = if error_view {
            &output.stderr
        } else {
            &output.stdout
        };
        assertions::check_markdown(view, step, expectations, paired_json)?;
    } else if step.exit != 0 && String::from_utf8_lossy(&output.stderr).lines().count() != 1 {
        return Err("failed JSON command must write one diagnostic line".into());
    }
    if let Some(expected) = &step.stdout {
        return literal_stdout(&output.stdout, expected);
    }
    if markdown {
        let view = if error_view {
            output.stderr
        } else {
            output.stdout
        };
        return String::from_utf8(view)
            .map(Value::String)
            .map_err(|error| error.to_string());
    }
    let value =
        serde_json::from_slice::<Value>(&output.stdout).map_err(|error| error.to_string())?;
    if value.get("schema").is_none()
        && (args.first().is_some_and(|arg| arg == "mcp-config")
            || args.first().is_some_and(|arg| arg == "skill")
                && args
                    .get(1)
                    .is_some_and(|arg| matches!(arg.as_str(), "install" | "status")))
    {
        assertions::check(&output.stdout, step, expectations)?;
        return Ok(value);
    }
    registry.validate(&value, args, output.status.success())?;
    if !output.status.success() || !narrowed(args) {
        super::reply_readback::check(&output.stdout, &value, false)?;
    }
    pathway_budgets::help(&value, args, "cli")?;
    assertions::check(&output.stdout, step, expectations)?;
    if step.full_output_bytes {
        writeln!(
            std::io::stderr(),
            "RAW_OUTPUT cli {:?} {}",
            args,
            output.stdout.len()
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(value)
}
fn literal_stdout(actual: &[u8], expected: &str) -> Result<Value, String> {
    if serde_json::from_slice::<Value>(actual).is_ok() {
        return Err("literal stdout requires plain text, not a JSON reply".into());
    }
    if actual != expected.as_bytes() {
        return Err(format!(
            "stdout: expected {expected:?}, actual {:?}",
            String::from_utf8_lossy(actual)
        ));
    }
    Ok(Value::String(expected.to_owned()))
}

pub(super) fn output(
    command: &mut super::capture::Capture,
    input: Option<&str>,
) -> Result<std::process::Output, String> {
    if let Some(input) = input {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| error.to_string())?;
        child
            .stdin
            .take()
            .ok_or("missing CLI input pipe")?
            .write_all(input.as_bytes())
            .map_err(|error| error.to_string())?;
        command.wait_with_output(child)
    } else {
        command.output()
    }
    .map_err(|error| error.to_string())
}

fn parity(cli: &Value, result: &Value, args: &[String]) -> Result<(), String> {
    let mut comparable = result.clone();
    // Repeated explicit syncs may acquire the same source in different seconds.
    if args.first().is_some_and(|verb| verb == "sync")
        && let Some(acquired) = cli.pointer("/result/snapshot/acquired")
        && let Some(value) = comparable.pointer_mut("/result/snapshot/acquired")
    {
        *value = acquired.clone();
    }
    if let Some(diff) = assertions::difference(cli, &comparable, "") {
        return Err(format!("CLI/MCP parity: unequal results at {diff}"));
    }
    Ok(())
}

/// A successful reply with chosen row fields validates against its schema but need not
/// read back into the Rust row type, whose fields it may leave out; its errors still do.
fn narrowed(args: &[String]) -> bool {
    args.iter()
        .any(|arg| arg == "--fields" || arg.starts_with("--fields="))
}

fn named(
    call: &super::case_data::McpCall,
    step: &Step,
    environment: &launch::Environment,
    expectations: &assertions::Expectations<'_>,
    globals: &[String],
) -> Result<Value, String> {
    let value = super::research::call_checked(
        environment,
        &call.name,
        call.arguments.clone(),
        globals,
        Some(step.is_error),
    )?;
    assertions::check(
        &serde_json::to_vec(&value).map_err(|e| e.to_string())?,
        step,
        expectations,
    )?;
    Ok(value)
}

/// Every argument refusal names the option or argument at fault, so the caller knows what
/// to change.
fn names_argument(reply: &Value, call: &(impl std::fmt::Debug + ?Sized)) -> Result<(), String> {
    if reply.pointer("/error/code") == Some(&Value::from("usage.arguments"))
        && reply.pointer("/error/option").is_none()
    {
        return Err(format!(
            "usage.arguments names no option or argument: {call:?}"
        ));
    }
    Ok(())
}

/// A recorded case reaches the drug-name resolver's record read: a reply whose lookup fell back
/// because that read has no recorded reply fails here, so the case is re-recorded rather than
/// passing on the fallback's names (1420 review).
fn name_reads_recorded(reply: &Value) -> Result<(), String> {
    if reply
        .to_string()
        .contains("name lookup has no recorded record read")
    {
        return Err(
            "the drug-name lookup's record read has no recorded reply; record it for this case"
                .into(),
        );
    }
    Ok(())
}

/// Source line breaks read as text: no reply prints one as a literal `\u{000a}` or
/// `\u{000d}` escape (0961).
fn line_breaks_read_as_text(reply: &Value) -> Result<(), String> {
    let text = reply.to_string();
    match ["u{000a}", "u{000d}"]
        .into_iter()
        .find(|escape| text.contains(escape))
    {
        Some(escape) => Err(format!(
            "reply prints a line break as the literal \\{escape}"
        )),
        None => Ok(()),
    }
}
