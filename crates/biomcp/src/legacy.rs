//! The Python client's launch command belongs only at the process boundary.
use std::ffi::OsString;

pub(crate) fn launch(args: &mut Vec<OsString>) -> Result<(), crate::exit::Status> {
    if args.first().is_none_or(|word| word != "run") {
        return Ok(());
    }
    let parsed = clap::Command::new("run")
        .disable_help_flag(true)
        .arg(clap::Arg::new("mode").long("mode").value_parser([
            "stdio",
            "worker",
            "streamable_http",
        ]))
        .arg(clap::Arg::new("host").long("host"))
        .arg(
            clap::Arg::new("port")
                .long("port")
                .value_parser(clap::value_parser!(u16)),
        )
        .try_get_matches_from(args.iter());
    let Ok(parsed) = parsed else {
        crate::output::diagnostic(
            b"biomcp: use biomcp serve for stdio or biomcp serve --http HOST:PORT for HTTP.\n",
        );
        return Err(crate::exit::Status::Usage);
    };
    if parsed
        .get_one::<String>("mode")
        .is_none_or(|mode| mode == "stdio")
    {
        *args = vec!["serve".into()];
        return Ok(());
    }
    let host = parsed
        .get_one::<String>("host")
        .map_or("127.0.0.1", String::as_str);
    let port = parsed.get_one::<u16>("port").copied().unwrap_or(8000);
    let host = match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V6(ip)) => format!("[{ip}]"),
        Ok(ip) => ip.to_string(),
        Err(_) if host == "localhost" => "127.0.0.1".to_owned(),
        Err(_) => "IP".to_owned(),
    };
    crate::output::diagnostic(format!("biomcp: BioMCP 1.0 uses biomcp serve --http {host}:{port} and Streamable HTTP at /mcp. Non-loopback binds require --allow-host HOST. Legacy /sse is unavailable.\n").as_bytes());
    Err(crate::exit::Status::Usage)
}
