//! Start one isolated HTTP process and retain its validated readiness address.
use super::{Environment, Server};
use biomcp_test_support::wait::machine_wait;
use serde_json::Value;
#[cfg(unix)]
use serde_json::json;
use std::{net::SocketAddr, process::Stdio, time::Duration};
// Bound child initialization before a trial begins sending HTTP requests.
const HTTP_STARTUP_GUARD: Duration = Duration::from_secs(15);

pub(super) fn errors() -> super::Check {
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let busy = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .to_string();
    let env = Environment::new().map_err(|error| error.to_string())?;
    for (options, code, error_code, option, fix) in [
        (
            vec!["--http", &busy],
            5,
            "local.failure",
            "--http",
            "available IP address and port",
        ),
        (
            vec!["--http", "localhost:8080"],
            2,
            "usage.arguments",
            "--http",
            "an IP address and port",
        ),
        (
            vec!["--http", "--allow-host", "bad host"],
            2,
            "usage.arguments",
            "--allow-host",
            "hostname or IP address",
        ),
    ] {
        let args = std::iter::once("serve")
            .chain(options)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let output = env
            .command(env!("CARGO_BIN_EXE_biomcp"), &args)
            .output()
            .map_err(|error| error.to_string())?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reply: Value =
            serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
        if output.status.code() != Some(code)
            || reply.pointer("/error/code").and_then(Value::as_str) != Some(error_code)
            || reply.pointer("/error/option").and_then(Value::as_str) != Some(option)
            || !stderr.contains(error_code)
            || !stderr.contains(fix)
            || stderr.lines().count() != 1
        {
            return Err(format!(
                "{args:?}: expected exit {code} and guidance mentioning {fix:?}; got {} and {stderr:?}",
                output.status
            ));
        }
    }
    Ok(())
}

impl Server {
    pub(super) fn configured_key(
        bind: &str,
        config: Option<Value>,
        replay: Option<std::path::PathBuf>,
        key: Option<(&str, &str)>,
        allowed_host: Option<&str>,
    ) -> Result<Self, String> {
        Self::configured_globals(bind, config, replay, key, allowed_host, &[])
    }
    pub(in crate::runner) fn configured_globals(
        bind: &str,
        config: Option<Value>,
        replay: Option<std::path::PathBuf>,
        key: Option<(&str, &str)>,
        allowed_host: Option<&str>,
        globals: &[String],
    ) -> Result<Self, String> {
        Self::configured_launch(
            bind,
            config,
            replay,
            key,
            allowed_host,
            globals,
            |env, args| env.command(env!("CARGO_BIN_EXE_biomcp"), args),
        )
    }
    #[expect(
        clippy::disallowed_types,
        reason = "Own the HTTP diagnostic receiver shared by concurrent test callers"
    )]
    pub(in crate::runner) fn configured_launch(
        bind: &str,
        config: Option<Value>,
        replay: Option<std::path::PathBuf>,
        key: Option<(&str, &str)>,
        allowed_host: Option<&str>,
        globals: &[String],
        launch: impl FnOnce(&Environment, &[String]) -> crate::runner::capture::Capture,
    ) -> Result<Self, String> {
        let environment = Environment::new().map_err(|e| e.to_string())?;
        if let Some(config) = config {
            environment.config(&config).map_err(|e| e.to_string())?;
        }
        let address: SocketAddr = bind.parse().map_err(|_| "local address")?;
        let mut args = vec!["serve".into(), "--http".into(), address.to_string()];
        args.extend_from_slice(globals);
        if let Some(host) = allowed_host {
            args.extend(["--allow-host".into(), host.into()]);
        }
        if let Some(path) = replay {
            args.extend(environment.globals(Some(&path), false));
        }
        let mut command = launch(&environment, &args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // Installed services must also start without a console window.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        if let Some((name, key)) = key {
            command.env(name, key);
        }
        let child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("HTTP child spawn: {e}"))?;
        let (diagnostics, messages) = std::sync::mpsc::channel();
        let mut server = Self {
            child,
            address,
            _environment: environment,
            diagnostics: std::sync::Mutex::new(messages),
            diagnostic_reader: None,
        };
        let stderr = server.child.stderr.take().ok_or("HTTP stderr missing")?;
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        server.diagnostic_reader = Some(std::thread::spawn(move || {
            use std::io::BufRead;
            let mut input = std::io::BufReader::new(stderr);
            let mut line = String::new();
            let result = input.read_line(&mut line).map(|_| line);
            let _ = sender.send(result);
            for line in input.lines().map_while(Result::ok) {
                let _ = diagnostics.send(line);
            }
        }));
        let event = receiver
            .recv_timeout(machine_wait(HTTP_STARTUP_GUARD))
            .map_err(|_| "HTTP readiness event timed out")?
            .map_err(|e| e.to_string())?;
        let event: Value =
            serde_json::from_str(&event).map_err(|e| format!("HTTP readiness: {e}"))?;
        server.address = event
            .get("listening")
            .and_then(Value::as_str)
            .ok_or("missing listening address")?
            .parse()
            .map_err(|_| "invalid listening address")?;
        Ok(server)
    }
}

tool_only! {
#[expect(
    clippy::disallowed_methods,
    reason = "The proof caller supplies its Python interpreter explicitly"
)]
pub(super) fn readiness_proof() -> super::Check {
    let python = std::env::var_os("BIOMCP_TEST_PYTHON")
        .filter(|value| !value.is_empty())
        .ok_or("HTTP readiness proof requires BIOMCP_TEST_PYTHON from its caller")?;
    let python = std::path::PathBuf::from(python);
    for (script, expected) in [
        ("pass", "HTTP readiness: EOF"),
        (
            "import threading; threading.Event().wait()",
            "HTTP readiness event timed out",
        ),
    ] {
        let result = Server::configured_launch(
            "127.0.0.1:0", None, None, None, None, &[],
            |env, _| env.command(&python, &["-c".into(), script.into()]),
        );
        let error = match result {
            Ok(_) => return Err("HTTP startup accepted a child without readiness".into()),
            Err(error) => error,
        };
        if !error.starts_with(expected) {
            return Err(format!("HTTP child readiness: expected {expected}; actual {error}"));
        }
    }
    Ok(())
}
}

#[cfg(unix)]
pub(super) fn ignored_interrupt() -> super::Check {
    let mut server = Server::configured_launch(
        "127.0.0.1:0",
        None,
        None,
        None,
        None,
        &["--hosted".into()],
        |env, args| {
            let binary = crate::runner::launch::executable(std::path::Path::new(env!(
                "CARGO_BIN_EXE_biomcp"
            )));
            let mut shell = vec![
                "-c".into(),
                "trap '' INT; exec \"$@\"".into(),
                "sh".into(),
                binary.to_string_lossy().into_owned(),
            ];
            shell.extend_from_slice(args);
            env.command("sh", &shell)
        },
    )?;
    let request = crate::runner::mcp::request(json!(1), "ping", json!({}));
    let (status, reply) = server.request("POST", "/mcp", &request.to_string())?;
    if status != 200
        || reply.get("id") != Some(&json!(1))
        || !reply.get("result").is_some_and(Value::is_object)
        || reply.get("error").is_some()
    {
        return Err(format!("ignored SIGINT MCP ping: {status} {reply}"));
    }
    server.shutdown(true)
}
