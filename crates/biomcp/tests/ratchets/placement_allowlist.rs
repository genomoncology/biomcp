// One authoritative list; architecture 10.4 must reproduce each path and reason.
pub(super) const ALLOWED: &[(&str, &str)] = &[
    (
        "crates/biomcp-fetch/tests/record/data_age.rs",
        "Check Gregorian calendar arithmetic, including leap years and invalid dates, without adding a public clock control.",
    ),
    (
        "crates/biomcp/src/mcp/http/load_benchmark.rs",
        "Measure explicitly invoked bounded HTTP load against one owned service and Fetch.",
    ),
    (
        "crates/biomcp/tests/ratchets/source_declaration_proof.rs",
        "Plant source declaration omissions, identity mismatches, unnamed provider facts and transport source literals at the structural boundary.",
    ),
    (
        "crates/biomcp-adapters/tests/source_declarations.rs",
        "Check unique declared bundle command names and their stable public discovery order through the adapter registry.",
    ),
    (
        "crates/biomcp-fetch/src/hosts_tests.rs",
        "Check credential-free exact publisher origins at the private admission boundary without a product inventory helper.",
    ),
    (
        "crates/biomcp-fetch/tests/transport/tls_builds.rs",
        "Count TLS configuration builds across hosted calls at the private constructor boundary without exposing test controls.",
    ),
    (
        "crates/biomcp-fetch/tests/grpc_worker/shutdown.rs",
        "Prove cancellation joins active network work at the private worker boundary without exporting shutdown control.",
    ),
    (
        "crates/biomcp-fetch/tests/quotas/expiry.rs",
        "Check idle bucket expiry after scaled refill without sleeping or exposing transport state.",
    ),
    (
        "crates/biomcp/src/grammar/compatibility.rs",
        "Compare this build's command reference and cache file with 1.0.0's at the private parser and path boundaries.",
    ),
    (
        "crates/biomcp/src/grammar/reference.rs",
        "Generate and compare documentation at the private parser boundary without adding a public command.",
    ),
    (
        "crates/biomcp/src/grammar/reference_contract.rs",
        "Check that each generated command page describes itself and shows a usage line the private parser accepts.",
    ),
    (
        "crates/biomcp/src/mcp/worker_tests.rs",
        "Test worker panic completion and exact serialized tool result character boundaries that public requests cannot intentionally produce.",
    ),
    (
        "crates/biomcp/src/mcp/http/call.rs",
        "Prove HTTP failure recovery, safe diagnostic fields and hosted worker capacity and shutdown ownership at private boundaries.",
    ),
    (
        "crates/biomcp/src/config/credential_reads_tests.rs",
        "Observe forbidden credential environment reads at the private settings boundary while executing real commands.",
    ),
    (
        "crates/biomcp/src/mcp/hosted_tests.rs",
        "Count excluded-source computations per hosted help page at the private projection boundary without exporting a hook.",
    ),
    (
        "crates/biomcp/src/mcp/typed/reading_tests.rs",
        "Change every recorded typed call at the private reading boundary, thousands of calls that would take hours through a server.",
    ),
    (
        "crates/biomcp/src/view/tests.rs",
        "Put one hostile text in a paragraph, a list item and a table cell at the private Markdown view, which no recorded reply does.",
    ),
    (
        "crates/biomcp-adapters/tests/deferred_keys_tests.rs",
        "Exercise deferred credential admission through the public AlphaGenome adapter without reading binary settings.",
    ),
    (
        "crates/biomcp-types/tests/author_contracts.rs",
        "Exercise checked source-qualified author records and standalone native paper and work-group contracts before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/cell_line_contracts.rs",
        "Exercise checked cell identities, native variation members and provenance, and standalone consumer \
            contracts through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/gwas_contracts.rs",
        "Exercise checked GWAS identities, exact probabilities and standalone consumer contracts through the public \
        library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/phenotype_contracts.rs",
        "Exercise neutral phenotype records and checked standalone source and section contracts before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/pathway_contracts.rs",
        "Exercise neutral pathway identities and checked standalone consumer contracts through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/protein_contracts.rs",
        "Exercise neutral protein records and checked standalone consumer contracts through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/study_contracts.rs",
        "Exercise exact study identities, neutral source metadata and bounded standalone consumer contracts \
            through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/diagnostic_contracts.rs",
        "Exercise neutral diagnostic records, native identities and checked standalone consumer contracts \
            through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/variant_coordinates.rs",
        "Exercise VCF coordinate parser boundaries and assembly-qualified full-reference validation strings through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/variant_values.rs",
        "Exercise copied common variant values and constructor boundaries through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/article_ids.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/disease_contracts.rs",
        "Exercise neutral disease records and standalone consumer contracts through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/pgx_contracts.rs",
        "Exercise checked pharmacogenomics requests and neutral native record contracts before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/adverse_event_contracts.rs",
        "Exercise neutral report records and checked source-specific adverse event contracts before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/drug_contracts.rs",
        "Exercise published drug identifier, neutral record and consumer schema contracts through the public library API before adapters exist.",
    ),
    (
        "crates/biomcp-types/tests/drug_contracts/relations.rs",
        "Exercise native drug targets and indication relations through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/core.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/gene_ids.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/gene_model.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/rust_api.rs",
        "Exercise the external Rust API consumer compile/runtime contract.",
    ),
    (
        "crates/biomcp-types/tests/biodata_switch.rs",
        "Exercise reviewed shared identifier identity, selector wire text and refusal codes through the consumer API.",
    ),
    (
        "crates/biomcp-types/tests/query.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/response.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/schemas.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/schemas/disease.rs",
        "Exercise standalone disease option metadata and synthetic envelope schema contracts before command registration.",
    ),
    (
        "crates/biomcp-types/tests/schemas/compatibility_cases.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/schemas/compatibility_cases/evolution.rs",
        "Exercise reviewed schema transitions and extensible contracts through the compatibility checker.",
    ),
    (
        "crates/biomcp-types/tests/schemas/policy.rs",
        "Test reviewed schema pattern changes at exact paths and reject near misses.",
    ),
    (
        "crates/biomcp-types/tests/schemas/compatibility_recursive_cases.rs",
        "Exercise recursive public schema graphs and their compatibility constraints.",
    ),
    (
        "crates/biomcp-types/tests/schemas/compatibility_saved_cases.rs",
        "Hold saved-work schemas to added optional fields only.",
    ),
    (
        "crates/biomcp-types/tests/schemas/temporal.rs",
        "Exercise native timestamp schema spelling and temporal property consistency.",
    ),
    (
        "crates/biomcp-types/tests/schemas/drug.rs",
        "Exercise public drug header and card disclosure boundaries through their serialized values and schemas.",
    ),
    (
        "crates/biomcp-types/tests/schemas/ownership.rs",
        "Check published schema namespaces against the crate that defines each Rust type.",
    ),
    (
        "crates/biomcp-types/tests/schemas/values.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-types/tests/value_conventions/sweep.rs",
        "Exercise public text value construction, parsing, JSON and hashing through the Rust consumer boundary.",
    ),
    (
        "crates/biomcp-types/tests/value_conventions.rs",
        "Exercise checked values and schema contracts through the public library API.",
    ),
    (
        "crates/biomcp-adapters/tests/alphagenome_registration.rs",
        "Exercise restricted source registration and required-key admission before a product section exists.",
    ),
    (
        "crates/biomcp-adapters/tests/batch_bounds.rs",
        "Exercise literal indexed lookup inputs outside command validation and empty/oversized batches or chunks beyond command limits.",
    ),
    (
        "crates/biomcp-adapters/tests/ctgov_refusals.rs",
        "Inspect registry refusal facts, legacy snapshot defaults and native continuation fields omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/custom_refusals.rs",
        "Inspect adapter refusal facts and legacy snapshot codecs omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/custom_refusals/collections.rs",
        "Inspect retained native member refusal facts, snapshot round trips and consumed counts omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/custom_refusals/stored.rs",
        "Inspect stored native relation refusal facts and source member indexes omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/custom_refusals/transport.rs",
        "Inspect native page consumption and retained member refusal facts omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/fda_crl_text.rs",
        "Verify FDA complete response letter opening-window matching, damaged-salutation fallback, address omission and repeated representative redaction across edge cases not present in one live letter.",
    ),
    (
        "crates/biomcp-adapters/tests/protein_storage.rs",
        "Read legacy serialized adapter values through the public storage type without a source request.",
    ),
    (
        "crates/biomcp-adapters/tests/pdf_reader.rs",
        "Read trimmed real FDA PDFs drawn through form objects or misdecoding fonts, and judge the garbled-text check on short synthetic text.",
    ),
    (
        "crates/biomcp-adapters/tests/pdf_maps.rs",
        "Count or refuse character maps written here however they tokenise, and mark unmapped glyphs as missing text.",
    ),
    (
        "crates/biomcp-adapters/tests/pdf_structure.rs",
        "Refuse PDFs written here whose tables list one object many times, that hold too much to load, or that are damaged.",
    ),
    (
        "crates/biomcp-adapters/tests/pdf_structure/publisher.rs",
        "Read the revisions, padded ends and stream lengths publishers write, and refuse lengths with more than one definition.",
    ),
    (
        "crates/biomcp-adapters/tests/pmc_body.rs",
        "Reconstruct complete source rows and retain JATS reference IDs and links omitted from command JSON.",
    ),
    (
        "crates/biomcp-adapters/tests/pmc_limits.rs",
        "Reject invalid table spans and duplicate table IDs before allocation with a tiny decoder boundary table.",
    ),
    (
        "crates/biomcp-fetch/src/cache/contention.rs",
        "Order independent SQLite snapshots and writer admission at the private transaction boundary without product hooks.",
    ),
    (
        "crates/biomcp-fetch/src/destination_tests.rs",
        "Cover public DNS address and redirect rejection tables without contacting private destinations.",
    ),
    (
        "crates/biomcp-fetch/src/grpc/dns_tests.rs",
        "Prove a stalled platform lookup cannot outlive its caller budget or begin a stream, without changing the host resolver configuration.",
    ),
    (
        "crates/biomcp-fetch/src/retry_tests.rs",
        "Cover Retry-After forms and backoff boundaries without one recording per table row.",
    ),
    (
        "crates/biomcp-adapters/src/article_rights/pubmed_book_tests.rs",
        "Prove that the private PubMed chapter retention filter discards noncitation XML before storage.",
    ),
    (
        "crates/biomcp-adapters/src/pubmed/search_tests.rs",
        "Prove that PubMed's empty warning lists make no notice; no recorded command reply with rows carries them.",
    ),
    (
        "crates/biomcp-adapters/src/pubmed/efetch_book_tests.rs",
        "Prove that missing, malformed and conflicting chapter accessions cannot generate a Bookshelf link.",
    ),
    (
        "crates/biomcp-adapters/src/native_window_tests.rs",
        "Check the private cache admission rule for empty, usable, mixed and all-refused native pages.",
    ),
    (
        "crates/biomcp-adapters/src/native_text_tests.rs",
        "Show CR, CR-LF and blank-line runs joining to one space through the private source text helper, with other controls still escaped (0961).",
    ),
    (
        "crates/biomcp-adapters/src/openfda_label/search_tests.rs",
        "Check made-up labels through the private record: name page sections and brand matches.",
    ),
    (
        "crates/biomcp-adapters/src/ema/documents_tests.rs",
        "Check synthetic EMA medicine-page HTML link classification, look-alike host rejection and unparseable date retention at the private link parser.",
    ),
    (
        "crates/biomcp-adapters/src/ema/smpc_tests.rs",
        "Check synthetic EMA Annex I SmPC splitting, cited section and annex boundaries, and selector classification.",
    ),
    (
        "crates/biomcp-adapters/src/who_eml/matching_tests.rs",
        "Check all WHO eEML names against the private matcher with one pinned source snapshot.",
    ),
    (
        "crates/biomcp-adapters/src/who_pq/raw_tests.rs",
        "Map WHO prequalification date cells and the shared private source date rule.",
    ),
    (
        "crates/biomcp-fetch/src/xml_tests.rs",
        "Cover inline XML markup and decoder limits with many tiny inputs.",
    ),
    (
        "crates/biomcp-fetch/tests/alphagenome.rs",
        "Exercise required-key routing through a synthetic stream.",
    ),
    (
        "crates/biomcp-fetch/tests/alphagenome/routing.rs",
        "Exercise required-key admission and placeholder credential routing through a local TLS stream.",
    ),
    (
        "crates/biomcp-adapters/tests/score_variant.rs",
        "Exercise the ruled scoring request and complete scorer admission through the public protocol API.",
    ),
    (
        "crates/biomcp-fetch/tests/batch.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/download.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/native.rs",
        "Exercise complete native TSV replacement sets and decoded bounds through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/rejections.rs",
        "Exercise rejected source rows, persisted revalidation and skipping outdated bundle predecessors through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/rows.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/sets.rs",
        "Exercise complete-set publication and failed replacement through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/streamed.rs",
        "Exercise streamed gzip XML parts and their decoded bound through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/set_record.rs",
        "Record and replay a multi-file sync whose part exceeds the ordinary record limits through the public Fetch API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/renewal.rs",
        "Answer while a large copy is replaced, retry a failure and leave nothing of a killed server through the public Fetch API.",
    ),
    (
        "crates/biomcp-fetch/tests/bundle/shutdown.rs",
        "Cancel and join server-owned bundle work while preserving caller cancellation independence and published rows through the public Fetch API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache/ceiling.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache/credentials.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache/freshness.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache/absence.rs",
        "Exercise failed cache invalidation while reading an absent source record through the public API.",
    ),
    (
        "crates/biomcp-fetch/tests/cache/storage.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/grpc_persistence.rs",
        "Exercise checked RPC cache admission and bounded recording replay through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/grpc_persistence/policy.rs",
        "Exercise credential containment, concurrent stream capture and atomic publication through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/grpc_persistence/process.rs",
        "Exercise ordinary checked reply cache reuse from an isolated second process through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/grpc_worker.rs",
        "Exercise blocking streaming RPC admission, local TLS HTTP/2, proxy routing, deadlines and cancellation through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/double_gzip.rs",
        "Exercise double-compressed replies and body limits on each layer through the public transport API.",
    ),
    (
        "crates/biomcp-fetch/tests/offline.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/paths.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/post.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/quotas.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/record.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/record/bytes.rs",
        "Exercise binary capture and replay, path confinement, and partial body refusal through the public API.",
    ),
    (
        "crates/biomcp-fetch/tests/record/command_budget.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/record/errors.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/record/metadata.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/retries.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/support/cache_process.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-adapters/tests/tensors.rs",
        "Exercise bounded tensor decoding with synthetic protobuf payloads through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/transport.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/transport/cancellation.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/transport/publisher.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/transport/network.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/transport/credentials.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-fetch/tests/xml.rs",
        "Exercise transport ownership, local server behavior and cache/record failures through its public API.",
    ),
    (
        "crates/biomcp-query/tests/article_search.rs",
        "Exercise concurrent pool publication/hydration, injected SQL corruption, external writers and API-only deadline boundaries.",
    ),
    (
        "crates/biomcp-query/src/store/privacy_tests.rs",
        "Prove caller ownership and atomic current-pool admission at the private query store transaction boundary \
        before retained routes publish continuations.",
    ),
    (
        "crates/biomcp-query/src/store/saved/skip_tests.rs",
        "Check saved list items picked by source and stored values a newer build wrote, at the private saved store boundary.",
    ),
    (
        "crates/biomcp-query/src/store/saved/tests.rs",
        "Check that saved-work migrations only add and a newer file stays unchanged, at the private saved store boundary.",
    ),
    (
        "crates/biomcp-query/src/trial/page_tests.rs",
        "Keep an earlier refusal flag across a clean page at the private trial page join, which no recorded reply can order on demand.",
    ),
    (
        "crates/biomcp-query/src/diagnostic/summary_tests.rs",
        "Find every match in synthetic long extracted lines at the private PMA summary passage cut, which a recorded document cannot shape on demand.",
    ),
    (
        "crates/biomcp-query/src/drug/abbreviations_tests.rs",
        "Decide the unmeasured, other-drug and any-spelling branches of the private short drug name rule; each needs its own recorded drug record.",
    ),
    (
        "crates/biomcp-query/src/drug/label_choice_tests.rs",
        "Keep authorized generics and one OTC monograph's labels apart in the private label rule, which no one recorded name reaches.",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/rules_tests.rs",
        "Stop a MyChem read cut off mid-body, name an abbreviated part and keep a name of several words whole, at the private drug name rules.",
    ),
    (
        "crates/biomcp-query/src/drug/search_names_tests.rs",
        "Keep a quote in a drug name inside its phrase in the private Boolean name group, which no recorded drug synonym can reach.",
    ),
    (
        "crates/biomcp-query/tests/gene_resolution.rs",
        "Mutate isolated cache freshness and preserve a local bundle failure under an API-only short command deadline.",
    ),
    (
        "crates/biomcp-query/tests/health.rs",
        "Exercise command and per-source probe deadlines and failure diagnostics through the public health API with deterministic replay time.",
    ),
    (
        "crates/biomcp/tests/ratchets.rs",
        "Enforce repository structure and prove refusal of planted violations in isolated trees.",
    ),
    (
        "crates/biomcp/tests/ratchets/lints.rs",
        "Prove the shared Clippy settings reject planted scalar, banned-type and reason drift.",
    ),
    (
        "crates/biomcp/tests/ratchets/dependency_sources.rs",
        "Reject unapproved Git revisions and missing source policy inputs through the dependency guard.",
    ),
    (
        "crates/biomcp/tests/ratchets/noncommercial_replies.rs",
        "Prove unmarked noncommercial replies are refused in an isolated tree.",
    ),
    (
        "crates/biomcp/tests/ratchets/proof.rs",
        "Enforce repository structure and prove refusal of planted violations in isolated trees.",
    ),
    (
        "crates/biomcp-query/tests/article_rights.rs",
        "Inspect raw replies, ranked pools and full-text refusal identities through public queries using synthetic transport.",
    ),
    (
        "crates/biomcp-query/tests/article_rights/authors.rs",
        "Prove private abstract refusal metadata survives raw cache reuse and rewrite legacy author continuation bytes through public queries.",
    ),
    (
        "crates/biomcp-query/tests/article_rights/contexts.rs",
        "Inspect retained citation reply bytes and distinguish absent contexts from rights refusals through public adapters.",
    ),
    (
        "crates/biomcp-query/tests/article_rights/lookups.rs",
        "Inspect stored replies and pools after failed or capped license lookups, and repeat reads, through public queries.",
    ),
    (
        "crates/biomcp-query/tests/article_rights/routes.rs",
        "Inspect synthetic transport replies for source-owned abstract and passage rights and bounded dependency admission.",
    ),
    (
        "crates/biodata-convert-example/tests/saved_replies.rs",
        "Call each public source conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/variant_replies.rs",
        "Call each public variant source conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/article_replies.rs",
        "Call each public article source conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/gene_replies.rs",
        "Call each public gene-section source conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/phenotype_replies.rs",
        "Call each public phenotype or pathway conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/drug_replies.rs",
        "Call each public drug source conversion on a saved reply from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
    (
        "crates/biodata-convert-example/tests/safety_communication_replies.rs",
        "Refuse synthetic safety communication copies the live read refuses, from a program that depends on neither the BioMCP binary nor the fetch crate.",
    ),
];
