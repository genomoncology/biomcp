//! Indel population lookups derive left-aligned gnomAD IDs from NCBI nuccore when CAR has no gnomAD v4 cross-reference.
use super::environment;
use crate::runner::{
    launch::Environment,
    mcp::{exchange, request},
    network_stub::Stub,
    transcript::trial as transcript_trial,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("variant-population/indel-reference-lookup", || {
            indel_reference_lookup().map_err(Into::into)
        }),
        transcript_trial("variant-population/indel-reference-unavailable", || {
            indel_reference_unavailable().map_err(Into::into)
        }),
    ]
}

fn run_cli(env: &Environment, args: &[&str]) -> Result<(Option<i32>, Value), String> {
    let args = args.iter().map(|s| (*s).into()).collect::<Vec<_>>();
    let out = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_slice(&out.stdout).map_err(|e| {
        format!(
            "invalid JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })?;
    Ok((out.status.code(), value))
}

fn indel_reference_lookup() -> Result<(), String> {
    let stub = Stub::for_sources(
        &[
            "myvariant.info",
            "reg.genome.network",
            "eutils.ncbi.nlm.nih.gov",
            "gnomad.broadinstitute.org",
        ],
        content_type,
        reply,
    )?;
    let env = environment(&stub)?;
    check_cli_indels(&env)?;
    check_cli_snv_and_card(&env)?;
    check_typed_mcp(&env, &stub)?;
    let _ = stub.finish()?;
    Ok(())
}

fn check_cli_indels(env: &Environment) -> Result<(), String> {
    // 1. Insertion (VCV003068742 / RNU4-2 n.64_65insT -> 12-120291839-T-TA, absent in gnomAD r4).
    let (code, ins) = run_cli(env, &["variant", "population", "VCV003068742", "--detail"])?;
    if code != Some(1)
        || ins.get("status") != Some(&json!("absent"))
        || ins.pointer("/result/population/state") != Some(&json!("empty"))
        || ins.pointer("/result/population/record/namespace") != Some(&json!("gnomad_r4"))
        || ins.pointer("/result/population/record/id") != Some(&json!("12-120291839-T-TA"))
    {
        return Err(format!("VCV003068742 insertion lookup failed: {ins}"));
    }

    // 2. Insertion in repeat (CA608059006 without CAR gnomAD_4 -> left-aligned to 12-120291844-T-TA).
    let (code, dup) = run_cli(
        env,
        &["variant", "population", "NC_000012.12:g.120291845dup"],
    )?;
    if code != Some(0)
        || dup.get("status") != Some(&json!("complete"))
        || dup.pointer("/result/population/state") != Some(&json!("data"))
        || dup.pointer("/result/population/data/variant") != Some(&json!("12-120291844-T-TA"))
        || dup.pointer("/result/population/data/genome/ac") != Some(&json!(2))
        || dup.pointer("/result/population/data/genome/an") != Some(&json!(152170))
    {
        return Err(format!("left-aligned insertion lookup failed: {dup}"));
    }

    // 3. Deletion in repeat (CA118639 / CFTR F508del without CAR gnomAD_4 -> left-aligned to 7-117559590-ATCT-A).
    let (code, del) = run_cli(
        env,
        &[
            "variant",
            "population",
            "NC_000007.14:g.117559592_117559594del",
        ],
    )?;
    if code != Some(0)
        || del.get("status") != Some(&json!("complete"))
        || del.pointer("/result/population/state") != Some(&json!("data"))
        || del.pointer("/result/population/data/variant") != Some(&json!("7-117559590-ATCT-A"))
        || del.pointer("/result/population/data/exome/ac") != Some(&json!(18037))
    {
        return Err(format!("left-aligned deletion lookup failed: {del}"));
    }

    // 4. Homopolymer deletion (CA3022186385 -> left-aligned across AAAA to 12-120291830-GA-G).
    let (code, hdel) = run_cli(
        env,
        &["variant", "population", "NC_000012.12:g.120291834del"],
    )?;
    if code != Some(1)
        || hdel.get("status") != Some(&json!("absent"))
        || hdel.pointer("/result/population/state") != Some(&json!("empty"))
        || hdel.pointer("/result/population/record/id") != Some(&json!("12-120291830-GA-G"))
    {
        return Err(format!("homopolymer deletion lookup failed: {hdel}"));
    }
    Ok(())
}

fn check_cli_snv_and_card(env: &Environment) -> Result<(), String> {
    // 5. Substitution (SNV: NC_000012.12:g.120291838T>C -> 12-120291838-T-C, no NCBI fetch needed).
    let (code, snv) = run_cli(
        env,
        &["variant", "population", "NC_000012.12:g.120291838T>C"],
    )?;
    if code != Some(0)
        || snv.get("status") != Some(&json!("complete"))
        || snv.pointer("/result/population/state") != Some(&json!("data"))
        || snv.pointer("/result/population/data/variant") != Some(&json!("12-120291838-T-C"))
        || snv.pointer("/result/population/data/genome/ac") != Some(&json!(1))
    {
        return Err(format!("substitution lookup failed: {snv}"));
    }
    if snv
        .get("sources")
        .and_then(Value::as_array)
        .is_some_and(|sources| {
            sources
                .iter()
                .any(|s| s.get("source") == Some(&json!("clinvar")))
        })
    {
        return Err(format!(
            "SNV unexpectedly called NCBI reference source: {snv}"
        ));
    }

    // 6. get variant VCV003068742 population section also resolves via NCBI nuccore to 12-120291839-T-TA.
    let (code, card) = run_cli(env, &["get", "variant", "VCV003068742", "population"])?;
    if code != Some(0)
        || card.get("status") != Some(&json!("complete"))
        || card.pointer("/result/candidates/0/sections/population/state") != Some(&json!("empty"))
        || card.pointer("/result/candidates/0/sections/population/record/id")
            != Some(&json!("12-120291839-T-TA"))
    {
        return Err(format!("get variant population section failed: {card}"));
    }
    Ok(())
}

fn check_typed_mcp(env: &Environment, stub: &Stub) -> Result<(), String> {
    let ca = env.root().join("ca.pem");
    env.config(&json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "mcp_tool_mode": "typed",
        "mcp_typed_output_schema": true
    }))
    .map_err(|e| e.to_string())?;
    let frames = vec![
        mcp_population_call(1, json!({"id": "VCV003068742", "detail": true})),
        mcp_population_call(2, json!({"id": "NC_000007.14:g.117559592_117559594del"})),
        mcp_population_call(3, json!({"id": "NC_000012.12:g.120291838T>C"})),
    ];
    let replies = exchange(env, &frames)?;
    check_mcp_field(
        &replies,
        1,
        "/result/population/record/id",
        "12-120291839-T-TA",
    )?;
    check_mcp_field(
        &replies,
        2,
        "/result/population/data/variant",
        "7-117559590-ATCT-A",
    )?;
    check_mcp_field(
        &replies,
        3,
        "/result/population/data/variant",
        "12-120291838-T-C",
    )
}

fn mcp_population_call(id: i64, population: Value) -> Value {
    request(
        json!(id),
        "tools/call",
        json!({
            "name": "variant",
            "arguments": {"action": "population", "population": population}
        }),
    )
}

fn check_mcp_field(
    replies: &[Value],
    id: i64,
    pointer: &str,
    expected: &str,
) -> Result<(), String> {
    let body = replies
        .iter()
        .find(|r| r.get("id") == Some(&json!(id)))
        .and_then(|r| r.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing typed MCP reply {id}"))?;
    if body.pointer(pointer) != Some(&json!(expected)) {
        return Err(format!(
            "typed MCP reply {id} mismatch at {pointer}: {body}"
        ));
    }
    Ok(())
}

fn indel_reference_unavailable() -> Result<(), String> {
    let stub = Stub::for_sources(
        &[
            "myvariant.info",
            "reg.genome.network",
            "eutils.ncbi.nlm.nih.gov",
            "gnomad.broadinstitute.org",
        ],
        content_type,
        reply_ambiguous_base,
    )?;
    let env = environment(&stub)?;
    check_disabled_reference(&env)?;
    check_ambiguous_reference(&env)?;
    let requests = stub.finish()?;
    if requests
        .iter()
        .any(|(connect, _)| connect.contains("gnomad.broadinstitute.org"))
    {
        return Err(format!(
            "gnomAD was unexpectedly queried when no valid preceding base existed: {requests:?}"
        ));
    }
    Ok(())
}

fn check_disabled_reference(env: &Environment) -> Result<(), String> {
    let (code, disabled) = run_cli(
        env,
        &[
            "--disable-sources",
            "clinvar",
            "variant",
            "population",
            "VCV003068742",
            "--detail",
        ],
    )?;
    let clinvar_disabled = disabled
        .get("sources")
        .and_then(Value::as_array)
        .is_some_and(|sources| {
            sources.iter().any(|source| {
                source.get("source") == Some(&json!("clinvar"))
                    && source.get("state") == Some(&json!("skipped"))
                    && source.get("reason") == Some(&json!("disabled"))
            })
        });
    if code != Some(4) || disabled.get("status") != Some(&json!("failed")) || !clinvar_disabled {
        return Err(format!(
            "disabled reference source should fail and name disabled clinvar: {disabled}"
        ));
    }
    let problems = disabled
        .get("problems")
        .map(Value::to_string)
        .unwrap_or_default();
    if !problems.contains("reference") {
        return Err(format!(
            "disabled reference source should explain missing reference base: {disabled}"
        ));
    }
    Ok(())
}

fn check_ambiguous_reference(env: &Environment) -> Result<(), String> {
    let (code, ambig) = run_cli(
        env,
        &[
            "variant",
            "population",
            "NC_000012.12:g.120291839_120291840insA",
        ],
    )?;
    if code != Some(4)
        || ambig.get("status") != Some(&json!("failed"))
        || ambig.pointer("/result/population/state") != Some(&json!("unavailable"))
        || ambig.pointer("/result/population/reason") != Some(&json!("no-join-id"))
    {
        return Err(format!(
            "ambiguous reference base should refuse without inventing a base: {ambig}"
        ));
    }
    let problems = ambig
        .get("problems")
        .map(Value::to_string)
        .unwrap_or_default();
    if !problems.contains("reference") {
        return Err(format!(
            "ambiguous reference base should explain why: {ambig}"
        ));
    }
    Ok(())
}

fn content_type(req: &str) -> &'static str {
    if req.contains("efetch.fcgi") {
        "text/plain"
    } else {
        "application/json"
    }
}

fn reply(request: &str) -> Result<String, String> {
    if request.contains("myvariant.info") || request.starts_with("GET /v1/query") {
        return Ok(json!({
            "took": 4,
            "total": 1,
            "hits": [{
                "_id": "chr12:g.120291839_120291840insA",
                "chrom": "12",
                "clinvar": {"variant_id": 3068742},
                "hg38": {"start": 120291839, "end": 120291840}
            }]
        })
        .to_string());
    }
    if request.starts_with("GET /alleles?ClinVar.variationId=3068742") {
        return Ok(json!([car_vcv3068742()]).to_string());
    }
    if request.starts_with("GET /allele/CA658785330") {
        return Ok(json!({"@id": "http://reg.genome.network/allele/CA658785330"}).to_string());
    }
    if request.starts_with("GET /allele?hgvs=NC_000012.12%3Ag.120291845dup") {
        return Ok(car_dup_120291845().to_string());
    }
    if request.starts_with("GET /allele/CA608059006") {
        return Ok(json!({"@id": "http://reg.genome.network/allele/CA608059006"}).to_string());
    }
    if request.starts_with("GET /allele?hgvs=NC_000007.14%3Ag.117559592_117559594del") {
        return Ok(car_cftr_del().to_string());
    }
    if request.starts_with("GET /allele/CA118639") {
        return Ok(json!({"@id": "http://reg.genome.network/allele/CA118639"}).to_string());
    }
    if request.starts_with("GET /allele?hgvs=NC_000012.12%3Ag.120291834del") {
        return Ok(car_homopolymer_del().to_string());
    }
    if request.starts_with("GET /allele/CA3022186385") {
        return Ok(json!({"@id": "http://reg.genome.network/allele/CA3022186385"}).to_string());
    }
    if request.starts_with("GET /allele?hgvs=NC_000012.12%3Ag.120291838T%3EC") {
        return Ok(car_snv().to_string());
    }
    if request.contains("efetch.fcgi") && request.contains("db=nuccore") {
        return fasta_reply(request, false);
    }
    if request.starts_with("POST /api") {
        return gnomad_reply(request);
    }
    Err(format!("unexpected stub request: {request}"))
}

fn reply_ambiguous_base(request: &str) -> Result<String, String> {
    if request.starts_with("GET /allele?hgvs=NC_000012.12%3Ag.120291839_120291840insA") {
        return Ok(car_vcv3068742().to_string());
    }
    if request.contains("efetch.fcgi") && request.contains("db=nuccore") {
        return fasta_reply(request, true);
    }
    reply(request)
}

fn fasta_reply(request: &str, ambiguous_last: bool) -> Result<String, String> {
    if request.contains("id=NC_000012.12") && request.contains("seq_stop=120291839") {
        let seq = if ambiguous_last {
            "TGTCAAAAATTGCCAATGCCGACTATATTTCAAGTCGTCATGGCGGGGTATTGGGAAAAGTTTN"
        } else {
            "TGTCAAAAATTGCCAATGCCGACTATATTTCAAGTCGTCATGGCGGGGTATTGGGAAAAGTTTT"
        };
        return Ok(format!(
            ">NC_000012.12:120291776-120291839 Homo sapiens chromosome 12, GRCh38.p14\n{seq}\n\n"
        ));
    }
    if request.contains("id=NC_000012.12") && request.contains("seq_stop=120291845") {
        return Ok(concat!(
            ">NC_000012.12:120291782-120291845 Homo sapiens chromosome 12, GRCh38.p14\n",
            "AAATTGCCAATGCCGACTATATTTCAAGTCGTCATGGCGGGGTATTGGGAAAAGTTTTCAATTA\n\n"
        )
        .into());
    }
    if request.contains("id=NC_000012.12") && request.contains("seq_stop=120291833") {
        return Ok(concat!(
            ">NC_000012.12:120291770-120291833 Homo sapiens chromosome 12, GRCh38.p14\n",
            "AGAGACTGTCAAAAATTGCCAATGCCGACTATATTTCAAGTCGTCATGGCGGGGTATTGGGAAA\n\n"
        )
        .into());
    }
    if request.contains("id=NC_000007.14") && request.contains("seq_stop=117559591") {
        return Ok(concat!(
            ">NC_000007.14:117559528-117559591 Homo sapiens chromosome 7, GRCh38.p14\n",
            "GAAGAATTTCATTCTGTTCTCAGTTTTCCTGGATTATGCCTGGCACCATTAAAGAAAATATCAT\n\n"
        )
        .into());
    }
    Err(format!("unexpected nuccore request: {request}"))
}

fn gnomad_reply(request: &str) -> Result<String, String> {
    if request.contains("\"12-120291839-T-TA\"") || request.contains("\"12-120291830-GA-G\"") {
        return Ok(json!({
            "errors": [{"message": "Variant not found"}],
            "data": {"variant": null}
        })
        .to_string());
    }
    if request.contains("\"12-120291844-T-TA\"") {
        return Ok(gnomad_genome_variant(
            "12-120291844-T-TA",
            2,
            152170,
            "amr",
            1,
            15262,
        ));
    }
    if request.contains("\"12-120291838-T-C\"") {
        return Ok(gnomad_genome_variant(
            "12-120291838-T-C",
            1,
            152248,
            "nfe",
            1,
            68000,
        ));
    }
    if request.contains("\"7-117559590-ATCT-A\"") {
        return Ok(gnomad_cftr_variant());
    }
    Err(format!("unexpected gnomAD request: {request}"))
}

fn gnomad_genome_variant(
    id: &str,
    ac: u64,
    an: u64,
    pop: &str,
    pop_ac: u64,
    pop_an: u64,
) -> String {
    json!({
        "data": {
            "variant": {
                "variant_id": id,
                "exome": null,
                "genome": {
                    "ac": ac,
                    "an": an,
                    "homozygote_count": 0,
                    "filters": [],
                    "populations": [{"id": pop, "ac": pop_ac, "an": pop_an}]
                },
                "joint": {"ac": ac, "an": an, "homozygote_count": 0},
                "va": {
                    "exome": null,
                    "genome": [{
                        "derivedFrom": {"version": "4.1.0"},
                        "focusAlleleCount": ac,
                        "locusAlleleCount": an,
                        "cohort": {"id": "ALL"}
                    }]
                }
            }
        }
    })
    .to_string()
}

fn gnomad_cftr_variant() -> String {
    json!({
        "data": {
            "variant": {
                "variant_id": "7-117559590-ATCT-A",
                "exome": {
                    "ac": 18037,
                    "an": 1461234,
                    "homozygote_count": 20,
                    "filters": [],
                    "populations": [{"id": "nfe", "ac": 16000, "an": 1100000}]
                },
                "genome": {
                    "ac": 1200,
                    "an": 152170,
                    "homozygote_count": 2,
                    "filters": [],
                    "populations": [{"id": "nfe", "ac": 1000, "an": 68000}]
                },
                "joint": {"ac": 19237, "an": 1613404, "homozygote_count": 22},
                "va": {
                    "exome": [{
                        "derivedFrom": {"version": "4.1.0"},
                        "focusAlleleCount": 18037,
                        "locusAlleleCount": 1461234,
                        "cohort": {"id": "ALL"}
                    }],
                    "genome": [{
                        "derivedFrom": {"version": "4.1.0"},
                        "focusAlleleCount": 1200,
                        "locusAlleleCount": 152170,
                        "cohort": {"id": "ALL"}
                    }]
                }
            }
        }
    })
    .to_string()
}

fn car_vcv3068742() -> Value {
    json!({
        "@id": "http://reg.genome.network/allele/CA658785330",
        "communityStandardTitle": ["NC_000012.12:g.120291839_120291840insA"],
        "externalRecords": {
            "ClinVarVariations": [{"variationId": 3068742}]
        },
        "genomicAlleles": [{
            "chromosome": "12",
            "coordinates": [{"start": 120291839, "end": 120291839, "referenceAllele": "", "allele": "A"}],
            "hgvs": ["NC_000012.12:g.120291839_120291840insA", "CM000674.2:g.120291839_120291840insA"],
            "referenceGenome": "GRCh38"
        }]
    })
}

fn car_dup_120291845() -> Value {
    json!({
        "@id": "http://reg.genome.network/allele/CA608059006",
        "genomicAlleles": [{
            "chromosome": "12",
            "coordinates": [{"start": 120291845, "end": 120291845, "referenceAllele": "", "allele": "A"}],
            "hgvs": ["NC_000012.12:g.120291845dup"],
            "referenceGenome": "GRCh38"
        }]
    })
}

fn car_cftr_del() -> Value {
    json!({
        "@id": "http://reg.genome.network/allele/CA118639",
        "genomicAlleles": [{
            "chromosome": "7",
            "coordinates": [{"start": 117559591, "end": 117559594, "referenceAllele": "CTT", "allele": ""}],
            "hgvs": ["NC_000007.14:g.117559592_117559594del"],
            "referenceGenome": "GRCh38"
        }]
    })
}

fn car_homopolymer_del() -> Value {
    json!({
        "@id": "http://reg.genome.network/allele/CA3022186385",
        "genomicAlleles": [{
            "chromosome": "12",
            "coordinates": [{"start": 120291833, "end": 120291834, "referenceAllele": "A", "allele": ""}],
            "hgvs": ["NC_000012.12:g.120291834del"],
            "referenceGenome": "GRCh38"
        }]
    })
}

fn car_snv() -> Value {
    json!({
        "@id": "http://reg.genome.network/allele/CA482074253",
        "genomicAlleles": [{
            "chromosome": "12",
            "coordinates": [{"start": 120291837, "end": 120291838, "referenceAllele": "T", "allele": "C"}],
            "hgvs": ["NC_000012.12:g.120291838T>C"],
            "referenceGenome": "GRCh38"
        }]
    })
}
