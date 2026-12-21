//! Held connections fill the hosted connection cap; a probe past it is refused.
use super::http::Server;
use super::http_limits::hold_settings_reader;
use biomcp_test_support::wait::machine_wait;
use std::{
    io::{Read, Write},
    net::TcpStream,
    time::{Duration, Instant},
};
type Check = Result<(), String>;

pub(super) fn busy_health() -> Check {
    busy_capacity(false, false)
}

pub(super) fn configured_capacity() -> Check {
    busy_capacity(true, false)?;
    busy_capacity(true, true)
}

// The server deadlines a held connection can reach: an unfinished header ends at
// wire::READ_BUDGET, a hosted tool call at the default command budget.
const HEADER_BUDGET: Duration = Duration::from_secs(2);
const CALL_BUDGET: Duration = Duration::from_secs(20);

/// When the held tool calls and the first held header were opened, taken before connecting,
/// so the server's own deadline for each starts no earlier.
struct Held {
    calls: Instant,
    header: Option<Instant>,
}
impl Held {
    fn header(&mut self, server: &Server) -> Result<TcpStream, String> {
        self.header.get_or_insert_with(Instant::now);
        hold_header(server)
    }
    /// A held connection's deadline may have ended and freed its slot by now.
    fn late(&self) -> bool {
        self.calls.elapsed() >= CALL_BUDGET
            || self
                .header
                .is_some_and(|opened| opened.elapsed() >= HEADER_BUDGET)
    }
}

// A loaded machine can take longer than a held connection's server deadline to reach the
// next probe, and that slot is then rightly free. Only such an attempt runs again.
fn busy_capacity(configured: bool, flags: bool) -> Check {
    let mut attempt = 1;
    loop {
        let server = capacity_server(configured, flags)?;
        let mut clock = Held {
            calls: Instant::now(),
            header: None,
        };
        match fill_capacity(&server, configured, &mut clock) {
            Err(_) if clock.late() && attempt < 3 => attempt += 1,
            Err(error) if clock.late() => {
                return Err(format!(
                    "{error} (each of {attempt} attempts outlasted a held connection's deadline)"
                ));
            }
            result => return result,
        }
    }
}

fn capacity_server(configured: bool, flags: bool) -> Result<Server, String> {
    let config = if flags {
        serde_json::json!({"http_max_calls":6, "http_max_connections":1,
            "mcp_queue_wait_seconds":1})
    } else if configured {
        serde_json::json!({"http_max_calls":2, "http_max_connections":4,
            "mcp_queue_wait_seconds":1})
    } else {
        // The hosted default leaves room for waiting calls; this case fills every connection.
        serde_json::json!({"http_max_connections":8})
    };
    let mut globals = vec!["--hosted".into()];
    if flags {
        globals.extend([
            "--http-max-calls".into(),
            "2".into(),
            "--http-max-connections".into(),
            "4".into(),
        ]);
    }
    Server::configured_globals("127.0.0.1:0", Some(config), None, None, None, &globals)
}

fn fill_capacity(server: &Server, configured: bool, clock: &mut Held) -> Check {
    let mut held = Vec::new();
    let mut writers = Vec::new();
    for index in 1..=if configured { 2 } else { 8 } {
        let body = super::mcp::request(
            serde_json::json!(index),
            "tools/call",
            serde_json::json!({
                "name":"biomcp", "arguments":{"args":["get","protein",format!("P0000{index}")]}
            }),
        )
        .to_string();
        let (socket, writer) = hold_settings_reader(server, &body)?;
        held.push(socket);
        writers.push(writer);
    }
    if configured {
        // Finish the queue wait before opening headers with a two-second lifetime.
        refuse_queued_call(server)?;
        held.push(clock.header(server)?);
    }
    // Every FIFO open witnesses a real admitted tool call before this probe competes.
    let probe =
        super::mcp::request(serde_json::json!(9), "tools/list", serde_json::json!({})).to_string();
    let status = server.request("POST", "/mcp", &probe)?.0;
    if status != if configured { 200 } else { 503 } {
        return Err(format!(
            "admitted long calls did not retain capacity: {status}; held={}",
            held_outcomes(&mut held)
        ));
    }
    if configured {
        refuse_over_capacity(server, &probe, &mut held, clock)?;
    } else {
        refused_call_diagnostic(server)?;
    }
    let (status, body) = server.request("GET", "/health", "")?;
    if status != 200 || body.get("store") != Some(&serde_json::json!(true)) {
        return Err(format!("busy server failed health: {status} {body}"));
    }
    drop(writers);
    drop(held);
    Ok(())
}

fn refused_call_diagnostic(server: &Server) -> Check {
    let call = super::mcp::request(
        serde_json::json!(10),
        "tools/call",
        serde_json::json!({"name":"fetch", "arguments":{"id":"protein private-query"}}),
    );
    let (status, _) = server.request("POST", "/mcp", &call.to_string())?;
    if status != 503 {
        return Err(format!("tool call escaped connection cap: {status}"));
    }
    let diagnostics = server
        .diagnostics
        .lock()
        .map_err(|_| "diagnostic receiver poisoned")?;
    let event = diagnostics
        .recv_timeout(machine_wait(Duration::from_secs(60)))
        .map_err(|e| e.to_string())?;
    let event: serde_json::Value = serde_json::from_str(&event).map_err(|e| e.to_string())?;
    if event.get("event") != Some(&serde_json::json!("mcp_call"))
        || event.get("tool") != Some(&serde_json::json!("fetch"))
        || event.get("status") != Some(&serde_json::json!("error"))
        || event.get("failed_sources") != Some(&serde_json::json!([]))
        || event.to_string().contains("private-query")
        || diagnostics.try_recv().is_ok()
    {
        return Err(format!(
            "unsafe, missing or repeated capacity diagnostic: {event}"
        ));
    }
    Ok(())
}

fn hold_header(server: &Server) -> Result<TcpStream, String> {
    let mut socket = TcpStream::connect(server.address).map_err(|e| e.to_string())?;
    socket
        .write_all(b"POST /mcp HTTP/1.1\r\n")
        .map_err(|e| e.to_string())?;
    Ok(socket)
}

fn refuse_queued_call(server: &Server) -> Check {
    let call = super::mcp::request(
        serde_json::json!(10),
        "tools/call",
        serde_json::json!({"name":"biomcp","arguments":{"args":["get","protein","P00003"]}}),
    )
    .to_string();
    let (status, body) = server.request("POST", "/mcp", &call)?;
    if status != 200
        || body.pointer("/error/code") != Some(&serde_json::json!(-31000))
        || !super::capacity_refusal(&body, 2)
    {
        return Err(format!("third tool got no timed refusal: {status} {body}"));
    }
    Ok(())
}

fn refuse_over_capacity(
    server: &Server,
    probe: &str,
    held: &mut Vec<TcpStream>,
    clock: &mut Held,
) -> Check {
    // Two tool connections plus two unfinished headers fill the normal budget.
    held.push(clock.header(server)?);
    let (status, body) = server.request("POST", "/mcp", probe)?;
    if status != 503 || body != serde_json::json!({"error":"Service unavailable"}) {
        return Err(format!(
            "fifth connection escaped connection cap: {status} {body}"
        ));
    }
    Ok(())
}

fn held_outcomes(held: &mut [TcpStream]) -> String {
    held.iter_mut()
        .map(|socket| {
            if let Err(error) = socket.set_nonblocking(true) {
                return error.to_string();
            }
            let mut response = String::new();
            let result = socket.take(8192).read_to_string(&mut response);
            if response.is_empty() {
                return format!("pending {result:?}");
            }
            let Some((head, body)) = response.split_once("\r\n\r\n") else {
                return format!("incomplete header: {} bytes", response.len());
            };
            let value = serde_json::from_str::<serde_json::Value>(body).ok();
            format!(
                "{} rpc_error={:?} tool_error={:?}",
                head.lines().next().unwrap_or_default(),
                value.as_ref().and_then(|value| value.get("error")),
                value
                    .as_ref()
                    .and_then(|value| value.pointer("/result/structuredContent/error"))
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}
