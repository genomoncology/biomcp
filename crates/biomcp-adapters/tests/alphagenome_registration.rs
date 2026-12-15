//! Feature alphagenome-registration: source admission retains required-key policy and terms.
use biomcp_adapters::{alphagenome::SPEC, key_check, registry};
use biomcp_fetch::{
    Certificates, Credential, Fetch, FetchConfig, KeyPlace, KeyUse, Network, Secret, SecretName,
    Secrets,
};
use biomcp_test_support::{network_stub, wait::machine_wait};
use biomcp_types::{KeyCheckStatus, Reason, Source, Use};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use std::{
    io::{Read, Write},
    sync::Arc,
    time::Duration,
};
type Check<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
#[test]
fn restricted_source_requires_its_own_key_before_any_provider_request()
-> Result<(), Box<dyn std::error::Error>> {
    let source = Source::AlphaGenome;
    let terms = registry::terms(source).ok_or("missing terms")?;
    assert_eq!(terms.usage, Use::Licensed);
    assert_eq!(terms.url, "https://alphagenome.google/terms");
    assert_eq!(SPEC.base, "https://gdmscience.googleapis.com");
    assert!(matches!(
        SPEC.key,
        KeyUse::Required(Credential {
            tier: biomcp_types::KeyTier::NoFallback,
            secret: SecretName::AlphaGenomeApiKey,
            place: KeyPlace::Header("x-goog-api-key")
        })
    ));
    assert!(registry::disabled(&["licensed".into()])?.contains(&source));
    let fetch = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Offline,
        ..Default::default()
    })?;
    let request = biomcp_adapters::alphagenome::ScoreRequest::human_legacy(
        biodata::Build::GRCh38,
        "7".parse().unwrap(),
        140753336,
        "A",
        "T",
    )?;
    let leg = fetch.leg(
        &SPEC,
        fetch.deadline(machine_wait(std::time::Duration::from_secs(1))),
    );
    let result = biomcp_adapters::alphagenome::score(&leg, &request);
    assert!(
        matches!(result,Err(biomcp_fetch::RequestError::Source(error)) if error.reason == Reason::NoKey && error.source == source)
    );
    Ok(())
}

fn write_h2_frame(
    stream: &mut impl Write,
    kind: u8,
    flags: u8,
    stream_id: u32,
    payload: &[u8],
) -> Check {
    let len = payload.len();
    let header = [
        ((len >> 16) & 0xff) as u8,
        ((len >> 8) & 0xff) as u8,
        (len & 0xff) as u8,
        kind,
        flags,
        ((stream_id >> 24) & 0x7f) as u8,
        ((stream_id >> 16) & 0xff) as u8,
        ((stream_id >> 8) & 0xff) as u8,
        (stream_id & 0xff) as u8,
    ];
    stream.write_all(&header)?;
    stream.write_all(payload)?;
    Ok(())
}

fn hpack_literal(out: &mut Vec<u8>, name: &[u8], value: &[u8]) {
    assert!(
        name.len() < 128 && value.len() < 128,
        "synthetic HPACK field must fit in 7-bit length"
    );
    out.push(0x00);
    out.push(name.len() as u8);
    out.extend_from_slice(name);
    out.push(value.len() as u8);
    out.extend_from_slice(value);
}

#[expect(
    clippy::disallowed_types,
    reason = "Serve one local TLS HTTP/2 gRPC trailer over a loopback socket for key-check classification"
)]
fn serve_grpc_status(
    mut stream: std::net::TcpStream,
    tls: Arc<ServerConfig>,
    grpc_status: &'static str,
    grpc_message: &'static str,
) -> Check {
    stream.set_read_timeout(Some(machine_wait(Duration::from_secs(10))))?;
    stream.set_write_timeout(Some(machine_wait(Duration::from_secs(10))))?;
    let mut connect = Vec::new();
    while !connect.ends_with(b"\r\n\r\n") && connect.len() < 8192 {
        let mut byte = [0u8; 1];
        stream.read_exact(&mut byte)?;
        connect.push(byte[0]);
    }
    if !connect.starts_with(b"CONNECT gdmscience.googleapis.com:443 ") {
        return Err("unexpected CONNECT target for AlphaGenome key check".into());
    }
    stream.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")?;
    stream.flush()?;

    let mut tls = StreamOwned::new(ServerConnection::new(tls)?, stream);
    let mut preface = [0u8; 24];
    tls.read_exact(&mut preface)?;
    if &preface != b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n" {
        return Err("unexpected HTTP/2 client preface".into());
    }
    write_h2_frame(&mut tls, 0x04, 0x00, 0, &[])?;
    tls.flush()?;

    let mut header = [0u8; 9];
    loop {
        tls.read_exact(&mut header)?;
        let len = ((header[0] as usize) << 16) | ((header[1] as usize) << 8) | (header[2] as usize);
        let kind = header[3];
        let flags = header[4];
        let stream_id = u32::from_be_bytes([header[5] & 0x7f, header[6], header[7], header[8]]);
        if len > 65_536 {
            return Err("synthetic HTTP/2 frame exceeded bound".into());
        }
        let mut payload = vec![0u8; len];
        tls.read_exact(&mut payload)?;
        if kind == 0x04 && flags & 0x01 == 0 {
            write_h2_frame(&mut tls, 0x04, 0x01, 0, &[])?;
            tls.flush()?;
        } else if kind == 0x06 && flags & 0x01 == 0 {
            write_h2_frame(&mut tls, 0x06, 0x01, 0, &payload)?;
            tls.flush()?;
        } else if stream_id != 0 && matches!(kind, 0x00 | 0x01) && flags & 0x01 != 0 {
            let mut headers = vec![0x88];
            hpack_literal(&mut headers, b"content-type", b"application/grpc");
            write_h2_frame(&mut tls, 0x01, 0x04, stream_id, &headers)?;
            let mut trailers = Vec::new();
            hpack_literal(&mut trailers, b"grpc-status", grpc_status.as_bytes());
            hpack_literal(&mut trailers, b"grpc-message", grpc_message.as_bytes());
            write_h2_frame(&mut tls, 0x01, 0x05, stream_id, &trailers)?;
            tls.flush()?;
            let mut drain = [0u8; 64];
            while matches!(tls.read(&mut drain), Ok(n) if n > 0) {}
            return Ok(());
        }
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "Bind one ephemeral loopback listener for AlphaGenome key-check status classification"
)]
#[expect(
    clippy::disallowed_methods,
    reason = "Run one joined peer thread for AlphaGenome key-check status classification"
)]
fn run_key_check_against_status(
    certificate: &str,
    tls: Arc<ServerConfig>,
    grpc_status: &'static str,
    grpc_message: &'static str,
) -> Check<KeyCheckStatus> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let worker = std::thread::spawn(move || -> Check {
        let (stream, _) = listener.accept()?;
        serve_grpc_status(stream, tls, grpc_status, grpc_message)
    });
    let mut secrets = Secrets::default();
    secrets.insert(
        SecretName::AlphaGenomeApiKey,
        Secret::new("synthetic-alphagenome-placeholder"),
    );
    let fetch = Fetch::open(FetchConfig {
        proxy: Some(Secret::new(format!("http://{address}"))),
        network: Network::new(
            None,
            None,
            "",
            Certificates::from_pem(certificate.as_bytes())?,
        )?,
        secrets,
        ..Default::default()
    })?;
    let status = key_check::run(
        &fetch,
        SecretName::AlphaGenomeApiKey,
        machine_wait(Duration::from_secs(10)),
    );
    worker
        .join()
        .map_err(|_| "synthetic gRPC peer panicked")??;
    Ok(status)
}

#[test]
fn key_check_classifies_invalid_argument_only_for_publisher_invalid_key_messages() -> Check {
    let (certificate, base) = network_stub::identity(&["gdmscience.googleapis.com"])?;
    let mut tls = (*base).clone();
    tls.alpn_protocols = vec![b"h2".to_vec()];
    let tls = Arc::new(tls);

    for message in [
        "API key not valid. Please pass a valid API key.",
        "API%20key%20not%20valid.%20Please%20pass%20a%20valid%20API%20key.",
    ] {
        let status = run_key_check_against_status(&certificate, tls.clone(), "3", message)?;
        assert!(
            matches!(status, KeyCheckStatus::Rejected { .. }),
            "INVALID_ARGUMENT with {message:?} must classify as Rejected, got {status:?}"
        );
    }

    let unrelated =
        run_key_check_against_status(&certificate, tls, "3", "organism is not supported")?;
    assert!(
        matches!(
            &unrelated,
            KeyCheckStatus::CouldNotCheck { reason } if reason == &Reason::BadReply.to_string()
        ),
        "unrelated INVALID_ARGUMENT must not classify as Rejected, got {unrelated:?}"
    );
    Ok(())
}
