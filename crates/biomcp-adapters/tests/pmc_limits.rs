//! PMC response boundary checks with synthetic inputs.
use biomcp_adapters::{pmc_oa, sheet};
use biomcp_fetch::{Fetch, FetchConfig, Mode, RequestError};
use biomcp_test_support::wait::machine_wait;
use biomcp_types::{Reason, SupplementFileKind};
use serde_json::Value;
use std::{fs, io::Write, path::Path, time::Duration};
use zip::{ZipWriter, write::SimpleFileOptions};
type Error = Box<dyn std::error::Error>;
#[expect(
    clippy::disallowed_methods,
    reason = "Public adapter proof edits response exchanges in an isolated replay directory"
)]
fn fixture(change: impl FnOnce(&mut Value), xml: &str) -> Result<tempfile::TempDir, Error> {
    let directory = tempfile::tempdir()?;
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies/article/fulltext/live-introduction/pmc-oa");
    let target = directory.path().join("pmc-oa");
    fs::create_dir(&target)?;
    let mut change = Some(change);
    for file in fs::read_dir(source)? {
        let file = file?;
        let mut record: Value = serde_json::from_slice(&fs::read(file.path())?)?;
        let url = record
            .get("url")
            .and_then(Value::as_str)
            .ok_or("missing native URL")?
            .to_owned();
        let body = record
            .pointer_mut("/exchanges/0/body/value")
            .ok_or("missing exchange")?;
        if url.ends_with(".json") {
            change.take().ok_or("duplicate metadata recording")?(body);
        } else if url.contains(".xml?") {
            *body = Value::String(xml.to_owned());
        }
        fs::write(target.join(file.file_name()), serde_json::to_vec(&record)?)?;
    }
    Ok(directory)
}
fn read(
    change: impl FnOnce(&mut Value),
    xml: &str,
) -> Result<Result<Option<pmc_oa::Document>, RequestError>, Error> {
    let directory = fixture(change, xml)?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().into(),
        },
        ..FetchConfig::default()
    })?;
    let leg = fetch.leg(
        &pmc_oa::SPEC,
        fetch.deadline(machine_wait(Duration::from_secs(20))),
    );
    Ok(
        pmc_oa::read(&leg, "PMC5606870".parse()?, Some("28944238".parse()?))
            .map(|mapped| mapped.value),
    )
}
fn article(front: &str, body: &str) -> String {
    format!(
        "<article><front><article-meta>{front}</article-meta></front><body>{body}</body></article>"
    )
}
fn bad(result: Result<Option<pmc_oa::Document>, RequestError>) -> Result<(), Error> {
    match result {
        Err(RequestError::Source(error)) if error.reason == Reason::BadReply => Ok(()),
        _ => Err("invalid source response did not produce bad_reply".into()),
    }
}
#[test]
fn table_spans_are_bounded_before_expansion() -> Result<(), Error> {
    for span in ["0", "257", "99999999999999999999999999999999", "no"] {
        let body = format!(
            "<table-wrap id=\"T1\"><table><tr><td colspan=\"{span}\">invented</td></tr></table></table-wrap>"
        );
        bad(read(|_| {}, &article("", &body))?)?;
    }
    bad(read(
        |_| {},
        &article("", "<table-wrap id=\"T1\"/><table-wrap id=\"T1\"/>"),
    )?)?;
    Ok(())
}

#[test]
fn xlsx_reader_refuses_ods_bytes() -> Result<(), Error> {
    let mut ods = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    ods.start_file("mimetype", options)?;
    ods.write_all(b"application/vnd.oasis.opendocument.spreadsheet")?;
    ods.start_file("content.xml", options)?;
    ods.write_all(
        br#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
            office:version="1.3"><office:body><office:spreadsheet/></office:body></office:document-content>"#,
    )?;
    let bytes = ods.finish()?.into_inner();
    let directory = tempfile::tempdir()?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().into(),
        },
        ..FetchConfig::default()
    })?;
    let deadline = fetch
        .deadline(machine_wait(Duration::from_secs(20)))
        .local();
    let reply = sheet::read(&bytes, SupplementFileKind::Xlsx, deadline);
    assert!(matches!(reply, Err(Reason::BadReply)), "{reply:?}");
    Ok(())
}

#[test]
fn workbook_sheets_without_a_clean_name_keep_their_rows() -> Result<(), Error> {
    // The recorded synthetic workbook: an unnamed sheet, then "Synthetic variants".
    let recorded = include_bytes!(
        "../../../tests/replies/article/supplements/synthetic-unnamed-sheet/pmc-oa/51c9ef213345bdbc7ed493ea19928bd900d5791413a6c5a65b60f2c50eac690f-0.bin"
    );
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(recorded.as_slice()))?;
    let mut workbook = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.into_owned();
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes)?;
        if name == "xl/workbook.xml" {
            // Surrounding spaces and a bidi control in the second sheet's name.
            bytes = String::from_utf8(bytes)?
                .replace(
                    "name=\"Synthetic variants\"",
                    "name=\" Synthetic\u{202e}variants \"",
                )
                .into_bytes();
        }
        workbook.start_file(name, options)?;
        workbook.write_all(&bytes)?;
    }
    let bytes = workbook.finish()?.into_inner();
    let directory = tempfile::tempdir()?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().into(),
        },
        ..FetchConfig::default()
    })?;
    let deadline = fetch
        .deadline(machine_wait(Duration::from_secs(20)))
        .local();
    let sheets = sheet::read(&bytes, SupplementFileKind::Xlsx, deadline)
        .map_err(|reason| format!("workbook not read: {reason:?}"))?;
    let [unnamed, named] = sheets.as_slice() else {
        return Err(format!("expected two sheets, got {}", sheets.len()).into());
    };
    assert!(
        unnamed.sheet.is_none(),
        "an empty name gives no sheet record"
    );
    assert!(
        unnamed.rows.iter().any(|row| row
            .cells
            .iter()
            .any(|cell| cell.as_str() == "F1761I unnamed sheet")),
        "the unnamed sheet keeps its rows: {:?}",
        unnamed.rows
    );
    assert_eq!(
        named.name().map(biodata::Text::as_str),
        Some("Synthetic\\u{202e}variants"),
        "the name is trimmed and its control shown as a visible escape"
    );
    assert_eq!(
        named.sheet.as_ref().map(|sheet| sheet.rows),
        named.rows.last().map(|row| row.row),
        "the sheet record counts to its last row"
    );
    Ok(())
}
