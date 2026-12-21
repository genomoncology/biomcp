//! Gene-section sources: a program that is not BioMCP turns a saved reply or downloaded file into
//! BioData records by calling one public function, with no network and no BioMCP settings.
use crate::support;

use biomcp_adapters::{civic, clingen, gencc, gnomad, hgnc, oncokb};
use serde_json::{Value, json};
use std::path::Path;
use support::{Failure, record, reply};

/// The body of one recorded exchange, for a recording whose first exchange is a refusal.
fn exchange(path: &str, index: usize) -> Result<Vec<u8>, Failure> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(path);
    let recorded: Value = serde_json::from_slice(&std::fs::read(&file)?)?;
    match recorded.pointer(&format!("/exchanges/{index}/body/value")) {
        Some(Value::String(text)) => Ok(text.clone().into_bytes()),
        _ => Err(format!("{path}: no text body in exchange {index}").into()),
    }
}

#[test]
fn gnomad_gene_becomes_its_constraint() -> Result<(), Failure> {
    let constraint = gnomad::to_constraint(&reply(
        "gene/constraint/gnomad/16ad9fd9f7f584b3a61dcf5dae2077bf7ba3dd4ad5175a6e0fae75fece584618.json",
    )?)?
    .ok_or("TP53 has constraint metrics")?;
    let constraint = record(constraint)?;
    assert_eq!(
        constraint["transcript"], "ENST00000269305",
        "{constraint:#}"
    );
    assert_eq!(constraint["version"], "v4", "{constraint:#}");
    assert!(constraint["pli"].is_number(), "{constraint:#}");
    let unknown = br#"{"data":{"g0":null},"errors":[{"message":"Gene not found"}]}"#;
    assert_eq!(
        gnomad::to_constraint(unknown)?,
        None,
        "an unknown gene has none"
    );
    assert!(
        gnomad::to_constraint(br#"{"data":{"g0":null}}"#).is_err(),
        "a null gene needs gnomAD's own not-found error"
    );
    Ok(())
}

#[test]
fn clingen_downloads_become_validity_and_dosage_records() -> Result<(), Failure> {
    let validity = record(clingen::to_validity(&reply(
        "gene/clingen/clingen/28dc43879841858d45a9b24bc647b549f240403b88ad3ecb0057bb667a5cf96d.json",
    )?)?)?;
    assert_eq!(validity[0][0], "HGNC:11529", "{validity:#}");
    assert_eq!(validity[0][1]["disease"], "Lynch syndrome", "{validity:#}");
    assert_eq!(
        validity[0][1]["classification"], "Definitive",
        "{validity:#}"
    );
    let dosage = record(clingen::to_dosage(&reply(
        "gene/clingen/clingen/e2e3c16667068aeb83740719435456a4e43ed312c5236b47bf9489fcbf96d2e4.json",
    )?)?)?;
    assert_eq!(dosage[1][0], "HGNC:7127", "{dosage:#}");
    assert_eq!(
        dosage[1][1]["haploinsufficiency"], "Sufficient Evidence for Haploinsufficiency",
        "{dosage:#}"
    );
    Ok(())
}

/// The conversion checks report links with the same function the live adapter uses: a port
/// past 65535 is refused (the record stays, without its link), and an upper-case scheme is
/// kept in ClinGen's spelling.
#[test]
fn clingen_report_links_pass_the_shared_url_check() -> Result<(), Failure> {
    let file = "\"CLINGEN GENE DISEASE VALIDITY CURATIONS\"\n\"FILE CREATED: 2026-10-24\"\n\
        \"WEBPAGE: https://search.clinicalgenome.org/kb/gene-validity\"\n\"+++\"\n\
        \"GENE ID (HGNC)\",\"DISEASE ID (MONDO)\",\"MOI\",\"ONLINE REPORT\"\n\
        \"HGNC:11529\",\"MONDO:0005835\",\"AD\",\"https://search.clinicalgenome.org:99999/kb\"\n\
        \"HGNC:11529\",\"MONDO:0016419\",\"AD\",\"HTTPS://search.clinicalgenome.org/kb\"\n";
    let validity = record(clingen::to_validity(file.as_bytes())?)?;
    assert_eq!(validity[0][0], "HGNC:11529", "{validity:#}");
    assert_eq!(validity[0][1].get("report_url"), None, "{validity:#}");
    assert_eq!(
        validity[1][1]["report_url"], "HTTPS://search.clinicalgenome.org/kb",
        "{validity:#}"
    );
    Ok(())
}

#[test]
fn gencc_export_becomes_separate_submissions() -> Result<(), Failure> {
    let rows = record(gencc::to_submissions(&exchange(
        "gene/gencc/gencc/27cb978c0b827c039619c5a849e69876f34c036ecfcd710b6d5249566b7074f8.json",
        1,
    )?)?)?;
    let rows = rows.as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 3, "{rows:#?}");
    assert_eq!(rows[0][0], "HGNC:8109", "{rows:#?}");
    assert_eq!(rows[0][1]["id"], "SGC-113621", "{rows:#?}");
    assert_eq!(rows[0][1]["classification"], "Strong", "{rows:#?}");
    Ok(())
}

#[test]
fn synthetic_oncokb_gene_becomes_its_card_and_section() -> Result<(), Failure> {
    let genes = record(oncokb::to_gene(&reply(
        "gene/oncokb-synthetic/data/oncokb/9d8b227cb867f6f08cd10c25fa4ed6d734504dadc351cbb8ca814c80ac758f5f.json",
    )?)?)?;
    assert_eq!(
        genes[0][0].to_string().trim_matches('"'),
        "7157",
        "{genes:#}"
    );
    assert_eq!(genes[0][1]["gene_type"], "TSG", "{genes:#}");
    assert_eq!(genes[0][2]["summary"], "Synthetic summary.", "{genes:#}");
    // A gene type outside OncoKB's documented list keeps its wording.
    let unlisted = oncokb::to_gene(
        br#"[{"hugoSymbol":"SYN1","entrezGeneId":1,"geneType":"SYNTHETIC_NEW_TYPE"}]"#,
    )?;
    assert_eq!(record(unlisted)?[0][1]["gene_type"], "SYNTHETIC_NEW_TYPE");
    Ok(())
}

#[test]
fn civic_gene_becomes_its_gene_entry() -> Result<(), Failure> {
    let gene = civic::to_gene(&reply(
        "gene/civic/civic/8d9a011fbaf4497c5d5f2038927539332fa4a73e4d1c66af3c0b18e808572116.json",
    )?)?
    .ok_or("TP53 has a CIViC entry")?;
    let gene = record(gene)?;
    assert_eq!(gene["url"], "https://civicdb.org/features/45", "{gene:#}");
    assert!(
        gene["description"]
            .as_str()
            .is_some_and(|text| text.starts_with("TP53 mutations")),
        "{gene:#}"
    );
    assert!(
        civic::to_gene(br#"{"data":{"g0":null},"errors":[{"message":"synthetic"}]}"#).is_err(),
        "a reply with GraphQL errors states nothing"
    );
    Ok(())
}

#[test]
fn hgnc_withdrawn_file_becomes_withdrawn_genes() -> Result<(), Failure> {
    let withdrawn = record(hgnc::to_withdrawn(&reply(
        "gene/withdrawn-symbol/hgnc/22878e5e68ac51896f2dc0b9b73db2d72851de7db5d4136bf37693b87ce5a4d6.json",
    )?)?)?;
    let cbbm = withdrawn
        .as_array()
        .ok_or("rows")?
        .iter()
        .find(|row| row["symbol"] == "CBBM")
        .ok_or("CBBM")?;
    assert_eq!(cbbm["hgnc_status"], "merged_split", "{cbbm:#}");
    assert_eq!(
        cbbm["merged_into"],
        json!(["HGNC:4206", "HGNC:9936"]),
        "{cbbm:#}"
    );
    // HGNC ends a withdrawn row with no merge target with an empty last cell; the row is kept.
    let brca3 = withdrawn
        .as_array()
        .ok_or("rows")?
        .iter()
        .find(|row| row["symbol"] == "BRCA3")
        .ok_or("BRCA3")?;
    assert_eq!(brca3["hgnc_id"], "HGNC:18617", "{brca3:#}");
    assert_eq!(brca3["hgnc_status"], "entry_withdrawn", "{brca3:#}");
    assert_eq!(brca3.get("merged_into"), None, "{brca3:#}");
    // A line with the wrong number of cells is never left out unseen: the conversion fails.
    let header =
        "HGNC_ID\tSTATUS\tWITHDRAWN_SYMBOL\tMERGED_INTO_REPORT(S) (i.e HGNC_ID|SYMBOL|STATUS)";
    for line in [
        "HGNC:18617\tEntry Withdrawn\tBRCA3",
        "HGNC:18617\tEntry Withdrawn\tBRCA3\t\textra",
    ] {
        let file =
            format!("{header}\nHGNC:9\tMerged/Split\tA2MR\tHGNC:6692|LRP1|Approved\n{line}\n");
        assert!(
            hgnc::to_withdrawn(file.as_bytes()).is_err(),
            "a line of the wrong width fails the conversion: {line:?}"
        );
    }
    Ok(())
}
