//! Repository structure is part of the build contract.
#[path = "ratchets/content_types.rs"]
mod content_types;
#[path = "ratchets/dependencies.rs"]
mod dependencies;
#[path = "ratchets/dependency_sources.rs"]
mod dependency_sources;
#[path = "ratchets/errors.rs"]
mod errors;
#[path = "runner/features.rs"]
mod feature_contract;
#[path = "ratchets/label_section_placement.rs"]
mod label_section_placement;
#[path = "ratchets/lints.rs"]
mod lints;
#[path = "ratchets/noncommercial_replies.rs"]
mod noncommercial_replies;
#[path = "ratchets/openfda_owner.rs"]
mod openfda_owner;
#[path = "ratchets/placement.rs"]
mod placement;
#[path = "ratchets/process_setup.rs"]
mod process_setup;
#[path = "ratchets/proof.rs"]
mod proof;
#[path = "ratchets/proof_support.rs"]
mod proof_support;
#[path = "ratchets/reasons.rs"]
mod reasons;
#[path = "runner/saved_terms.rs"]
mod saved_terms;
#[path = "ratchets/source.rs"]
mod source;
#[path = "ratchets/source_declaration_proof.rs"]
mod source_declaration_proof;
#[path = "ratchets/source_declarations.rs"]
mod source_declarations;
#[path = "ratchets/spellings.rs"]
mod spellings;
#[path = "ratchets/test_programs.rs"]
mod test_programs;
#[path = "ratchets/transport_sources.rs"]
mod transport_sources;
#[path = "ratchets/unread_replies.rs"]
mod unread_replies;

#[path = "ratchets/required.rs"]
mod required;

use std::{fs, path::Path};

type Check = Result<(), Box<dyn std::error::Error>>;

fn check(root: &Path) -> Check {
    diagnostics(vec![
        dependencies::check(root),
        reasons::check(root),
        spellings::check(root),
        source::check(root),
        process_setup::check(root),
        source_declarations::check(root),
        noncommercial_replies::check(root),
        noncommercial_replies::ids(root),
        openfda_owner::check(root),
        unread_replies::check(root),
    ])
}

fn diagnostics(results: Vec<Check>) -> Check {
    let failures: Vec<_> = results
        .into_iter()
        .filter_map(Result::err)
        .map(|error| error.to_string())
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n").into())
    }
}

fn rust_files(path: &Path) -> Result<Vec<std::path::PathBuf>, std::io::Error> {
    let mut files = Vec::new();
    if path.exists() {
        for entry in fs::read_dir(path)? {
            let path = entry?.path();
            if path.is_dir() {
                files.extend(rust_files(&path)?);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "The repository contract test owns its Cargo working directory boundary"
)]
fn repository_obeys_structural_contract() -> Check {
    let root = std::env::current_dir()?.join("../..");
    diagnostics(vec![
        lints::check(&root),
        test_programs::check(&root),
        check(&root),
    ])
}

#[test]
#[ignore = "ratchet self-proof"]
fn a_test_file_outside_its_crates_programs_is_rejected() -> Check {
    let root = tempfile::tempdir()?;
    let put = |path: &str, text: &str| proof_support::put(root.path(), path, text);
    let failure = || {
        test_programs::check(root.path())
            .err()
            .map(|error| error.to_string())
            .ok_or("a planted test program layout passed")
    };
    put(
        "crates/a/Cargo.toml",
        "[package]\nautotests = false\n[[test]]\nname = 'a'\n",
    )?;
    put("crates/a/tests/a.rs", "#[path = \"one.rs\"]\nmod one;\n")?;
    put("crates/a/tests/one.rs", "#[test]\nfn one() {}\n")?;
    test_programs::check(root.path())?;
    put("crates/a/tests/two.rs", "#[test]\nfn two() {}\n")?;
    let unlisted = failure()?;
    assert!(
        unlisted.contains("crates/a/tests/two.rs: not a module"),
        "{unlisted}"
    );
    put(
        "crates/a/Cargo.toml",
        "[package]\n[[test]]\nname = 'a'\n[[test]]\nname = 'two'\n",
    )?;
    let separate = failure()?;
    assert!(separate.contains("autotests = false"), "{separate}");
    assert!(
        separate.contains("one libtest program, not a, two"),
        "{separate}"
    );
    Ok(())
}

/// Every type in core is a listed wrapper; publisher content lives in BioData (1437).
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "The repository contract test owns its Cargo working directory boundary"
)]
fn content_types_in_core_are_listed() -> Check {
    content_types::check(&std::env::current_dir()?.join("../.."))
}

#[test]
#[ignore = "ratchet self-proof"]
fn content_types_reject_a_new_struct_holding_plain_content() -> Check {
    content_types::proof::plain_content_fails()
}

#[test]
#[ignore = "ratchet self-proof"]
fn content_types_accept_a_wrapper_of_biodata_items_and_a_total() -> Check {
    content_types::proof::biodata_wrapper_passes()
}

#[test]
#[ignore = "ratchet self-proof"]
fn content_types_reject_text_whatever_its_field_name() -> Check {
    content_types::proof::named_text_fails()
}

#[test]
#[ignore = "ratchet self-proof"]
fn content_types_named_by_a_macro_argument_are_read_or_refused() -> Check {
    content_types::proof::unseen_types_fail()
}

#[test]
fn outbound_registry_lists_only_request_hosts_and_explicit_publisher_policy() -> Check {
    use biomcp_fetch::Destinations;
    let mut rows = std::collections::BTreeSet::new();
    let mut publisher_policies = 0;
    for spec in biomcp_query::sources::requests() {
        for host in request_hosts(spec)? {
            rows.insert(format!("{} {host}", spec.source));
        }
        if matches!(spec.destinations, Destinations::PublisherPdf) {
            assert!(spec.base.is_empty());
            assert!(matches!(spec.key, biomcp_fetch::KeyUse::None));
            rows.insert(format!(
                "{} publisher-pdf-public-address-policy",
                spec.source
            ));
            publisher_policies += 1;
        } else {
            assert!(!request_hosts(spec)?.is_empty());
        }
    }
    assert_eq!(publisher_policies, 1);
    assert!(rows.contains("ctgov cdn.clinicaltrials.gov"));
    assert!(rows.contains("cbioportal api.github.com"));
    assert!(
        !rows
            .iter()
            .any(|row| row.ends_with(" raw.githubusercontent.com"))
    );
    use std::io::Write;
    let mut output = std::io::stdout().lock();
    for row in rows {
        writeln!(output, "{row}")?;
    }
    Ok(())
}

#[test]
#[ignore = "ratchet self-proof"]
fn registry_declarations_reject_unsafe_additional_origins() -> Check {
    const INVALID: &[&[&str]] = &[
        &["https://user@cdn.example"],
        &["https://user:password@cdn.example"],
        &["https://cdn.example/path"],
        &["https://cdn.example?x=1"],
        &["https://cdn.example#fragment"],
        &["https://*.example"],
        &["ftp://cdn.example"],
    ];
    let template = biomcp_query::sources::requests()
        .find(|spec| matches!(spec.destinations, biomcp_fetch::Destinations::Additional(_)))
        .ok_or("missing registry declaration with additional origins")?;
    request_hosts(template)?;
    for &origins in INVALID {
        let changed = biomcp_fetch::SourceSpec {
            destinations: biomcp_fetch::Destinations::Additional(origins),
            ..*template
        };
        assert!(
            request_hosts(&changed).is_err(),
            "unsafe registry origins: {origins:?}"
        );
    }
    Ok(())
}

// Validate actual registry declarations before listing their admitted hosts.
fn request_hosts(
    spec: &biomcp_fetch::SourceSpec,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut origins = Vec::new();
    if !spec.base.is_empty() {
        origins.push((spec.base, false));
    }
    if let biomcp_fetch::Destinations::Additional(additional) = spec.destinations {
        origins.extend(additional.iter().map(|origin| (*origin, true)));
    }
    let mut hosts = Vec::new();
    for (origin, additional) in origins {
        let parsed = url::Url::parse(origin)?;
        let host = parsed.host_str().ok_or("declared origin needs a host")?;
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.fragment().is_some()
            || host.is_empty()
            || host.contains('*')
            || additional && (parsed.path() != "/" || parsed.query().is_some())
        {
            return Err(format!("invalid request origin declaration for {}", spec.source).into());
        }
        hosts.push(host.to_owned());
    }
    hosts.sort();
    hosts.dedup();
    Ok(hosts)
}

#[test]
#[ignore = "ratchet self-proof"]
fn openfda_reply_checks_have_one_owner() -> Check {
    openfda_owner::proof()
}

#[test]
fn required_surface_has_asserted_calls() -> Check {
    required::required_surface_has_asserted_calls()
}

#[test]
#[ignore = "ratchet self-proof"]
fn required_coverage_rejects_planted_gaps() -> Check {
    required::controls()
}

#[path = "../build/front_map.rs"]
mod front_map;

const UNREAD_HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn unread_fails(root: &std::path::Path, built: &[(&str, &str)], folder: &str) -> Check {
    match unread_replies::unread(root, built) {
        Ok(()) => Err(format!("unread {folder} passed").into()),
        Err(error)
            if error
                .to_string()
                .contains(&format!("tests/replies/{folder} ")) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[test]
#[ignore = "ratchet self-proof"]
fn a_planted_recording_folder_fails_until_something_names_it() -> Check {
    let tree = tempfile::tempdir()?;
    let root = tree.path();
    proof_support::put(
        root,
        &format!("tests/replies/planted/case/pubmed/{UNREAD_HASH}.json"),
        "{}",
    )?;
    proof_support::put(
        root,
        &format!("tests/replies/planted/case/child/pubmed/{UNREAD_HASH}.json"),
        "{}",
    )?;
    proof_support::put(
        root,
        "tests/replies/planted/case/README.md",
        "replay: planted/case",
    )?;
    unread_fails(root, &[], "planted/case")?;
    // A parent path in a test and a child folder's replay never name the folder.
    proof_support::put(
        root,
        "crates/a/tests/parent.rs",
        "join(\"replies/planted\")",
    )?;
    proof_support::put(
        root,
        "tests/cases/child.yaml",
        "replay: planted/case/child\n",
    )?;
    unread_fails(root, &[], "planted/case")?;
    unread_fails(root, &[("planted/other", "x.rs")], "planted/other")?;
    unread_replies::unread(root, &[("planted/case", "crates/a/tests/built.rs")])?;
    for (file, text) in [
        ("tests/cases/case.yaml", "replay: planted/case\n"),
        (
            "tests/cases/case.json",
            "{\n  \"replay\": \"planted/case\",\n}",
        ),
        ("crates/a/tests/a.rs", "replay(\"planted/case\", |_| {})"),
        (
            "crates/a/tests/a.rs",
            "join(\"../../tests/replies/planted/case/pubmed\")",
        ),
        (
            "scripts/a.py",
            &format!("'tests/replies/planted/case/pubmed/{UNREAD_HASH}.json'"),
        ),
    ] {
        let named = tempfile::tempdir()?;
        proof_support::put(
            named.path(),
            &format!("tests/replies/planted/case/pubmed/{UNREAD_HASH}.json"),
            "{}",
        )?;
        proof_support::put(named.path(), file, text)?;
        unread_replies::unread(named.path(), &[])?;
    }
    Ok(())
}

/// A command that would send a drug search's typed name unresolved fails the ratchet (1420, 1426).
#[test]
#[ignore = "ratchet self-proof"]
fn a_drug_search_sent_unresolved_outside_the_resolver_is_rejected() -> Check {
    let path = "crates/biomcp-query/src/trial/drug_names.rs";
    for (planted, rule) in [
        (
            "fn send(query: TrialSearch) -> ResolvedSearch<TrialSearch> { ResolvedSearch::as_typed(query) }",
            "only the drug resolver sends a search as typed",
        ),
        (
            "fn name(typed: Text) -> SearchName { SearchName::stated(typed) }",
            "only the drug resolver states search names",
        ),
        (
            "use biomcp_types::ResolvedSearch as Sent;",
            "are not renamed",
        ),
    ] {
        proof_support::rejects(path, planted, rule)?;
    }
    // A file that is not a reviewed caller of the resolver's escape cannot reach it either.
    proof_support::rejects(
        "crates/biomcp-query/src/trial/site_count.rs",
        "fn send(query: TrialSearch) -> ResolvedSearch<TrialSearch> { crate::drug::search_names::typed_search(query) }",
        "only reviewed callers send a search as typed",
    )
}

#[test]
#[ignore = "ratchet self-proof"]
fn a_publisher_date_cannot_be_decoded_as_a_closed_calendar_date() -> Check {
    proof_support::rejects(
        "crates/biomcp-adapters/src/synthetic/receive.rs",
        "struct Record { date: Option<crate::raw::Field<biodata::PartialDate>> }",
        "publisher vocabulary read into closed PartialDate",
    )
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "The saved reply check owns its Cargo working directory boundary"
)]
fn saved_files_omit_public_callers() -> Check {
    saved_addresses(&std::env::current_dir()?.join("../.."))
}

#[test]
#[ignore = "ratchet self-proof"]
fn saved_caller_addresses_fail_without_echoing_them() -> Check {
    let tree = proof_support::tree()?;
    let root = tree.path();
    let put = |path: &str, text: &str| proof_support::put(root, path, text);
    put("tests/fixtures/hgnc.tsv", "HGNC:6407\tKRAS\t3.4.21.4\n")?;
    put(
        "tests/fixtures/safe.txt",
        "section 2.3.4.5 12:30:59 crate::item 12:34-12:45 2001:db8::2 fe80::1\n\
         ip: 192.168.0.1\nclient_ip: 127.0.0.1\nzip: 4.5.6.7\ndescription: 4.5.6.7\nversion: 4.5.6.7\nip: 4.5.6.7-beta",
    )?;
    saved_addresses(root)?;
    let v6 = std::net::Ipv6Addr::new(0x2abc, 0x1234, 0, 0, 0, 0, 0, 57).to_string();
    let v4 = format!("45.67.89.{}", 57);
    put(
        "tests/fixtures/nested/a.txt",
        &format!("ok\npeer [{v6}]:80"),
    )?;
    let fields = [
        "api-key",
        "api_key",
        "apiKey",
        "ip",
        "clientIp",
        "client_ip",
        "remote_addr",
        "X-Forwarded-For",
        "X-Real-IP",
        "CF-Connecting-IP",
        "X_real-iP_",
    ];
    let mut cases = fields
        .map(|field| format!(r#"{{"{field}":"{v4}"}}"#))
        .to_vec();
    let inner = format!(r#"{{"api-key":"{v4}"}}"#);
    let nested = serde_json::json!({"body": inner}).to_string();
    cases.extend([
        format!("X-Forwarded-For:{v6}"),
        format!("requests from {v6}: slow down"),
        format!(r#"{{"log":"api-key:\t{v4}"}}"#),
        serde_json::json!({"log": nested}).to_string(),
    ]);
    for (index, case) in cases.iter().enumerate() {
        put(
            &format!("tests/replies/{index}.txt"),
            &format!("ok\n{case}"),
        )?;
    }
    let error = saved_addresses(root)
        .err()
        .ok_or("caller addresses passed")?
        .to_string();
    assert!(
        !error.contains(&v4) && !error.contains(&v6),
        "diagnostic exposed a caller"
    );
    assert!(
        error.contains("tests/fixtures/nested/a.txt:2"),
        "missing IPv6 location"
    );
    let missing: Vec<_> = (0..cases.len())
        .filter(|index| !error.contains(&format!("tests/replies/{index}.txt:2")))
        .collect();
    assert!(missing.is_empty(), "missing caller locations {missing:?}");
    Ok(())
}

fn saved_addresses(root: &Path) -> Check {
    let mut problems = Vec::new();
    for folder in ["tests/replies", "tests/fixtures"] {
        let directory = root.join(folder);
        if !directory.exists() {
            continue;
        }
        for path in noncommercial_replies::all_files(&directory)? {
            let bytes = fs::read(&path)?;
            if let Some(offset) = biomcp_fetch::caller_address_offset(&bytes) {
                let line = bytes
                    .split_at(offset)
                    .0
                    .iter()
                    .filter(|b| **b == b'\n')
                    .count()
                    + 1;
                let file = path.strip_prefix(root)?.display();
                problems.push(Err(format!("{file}:{line}: public caller address").into()));
            }
        }
    }
    diagnostics(problems)
}
