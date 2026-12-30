#![deny(clippy::wildcard_enum_match_arm)]
use crate::{Ctx, gene};

use crate::Outcome;
pub use biomcp_adapters::decl::Bundle;
use biomcp_types::{ReplyBody, Request};
/// Typed action before an interface spells command arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Explain a network configuration setting.
    NetworkHelp(Box<str>),
    /// Offer a PubMed search with its source explicit in the caller command.
    PubmedSearch(biomcp_types::ArticleSearch),
    /// Follow an exact checked author record to its deferred native paper surface.
    AuthorPapers(biomcp_types::AuthorPapersQuery),
    /// Remove expired local state and older incompatible cache files.
    StoreClean,
    /// Probe source reachability and report publisher terms.
    Health,
    /// Run a query, retaining fresh policy.
    Run {
        #[doc = "Checked query."]
        request: Request,
        #[doc = "Bypass cache reads."]
        fresh: bool,
    },
    /// Explain configuration names for a keyed source.
    KeyHelp(biomcp_fetch::SecretName),
    /// Explain the required arguments for an existing query.
    QueryHelp(Request),
    /// Import a manually downloaded FDA Purple Book release.
    SyncPurpleBookFile {
        #[doc = "Local FDA CSV file."]
        path: std::path::PathBuf,
    },
    /// Synchronize one declared file.
    Sync {
        #[doc = "Bundle selector."]
        bundle: Bundle,
    },
}
/// Run one checked request through the shared query layer.
pub fn run(cx: &Ctx<'_>, request: &Request) -> Outcome {
    run_with_arm_projection(cx, request, None)
}

/// Serialize a trial arm row as it will appear after field selection.
pub type TrialArmProjection<'a> =
    dyn Fn(&biomcp_types::TrialArmRecord) -> Result<Vec<u8>, serde_json::Error> + 'a;

/// Run a checked request, sizing trial arms by the selected projection when provided.
pub fn run_with_arm_projection(
    cx: &Ctx<'_>,
    request: &Request,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Outcome {
    let mut out = match request {
        Request::AuthorPapers(q) => crate::author::papers(cx, q),
        Request::SearchAuthor(q) => crate::author::search(cx, q),
        Request::GetAuthor(q) => crate::author::get(cx, q),
        Request::CellLineAssayCount(q) => crate::cell_line::assay_count(cx, q),
        Request::SearchCellLine(q) => crate::cell_line::search_gene(cx, q),
        Request::GetCellLine(q) => crate::cell_line::get(cx, q),
        Request::GetGwasAssociation(q) => crate::gwas::get(cx, &q.clone().into()),
        Request::GetGwasStudy(q) => crate::gwas::get(cx, &q.clone().into()),
        Request::SearchGwas(q) => crate::gwas::search(cx, q),
        Request::ProteinDomains(q) => crate::protein::domains(cx, q),
        Request::ProteinComplexes(q) => crate::protein::complexes(cx, q),
        Request::ProteinComplexMembers(q) => crate::protein::complex_members(cx, q),
        Request::ProteinFeatures(q) => crate::protein::features(cx, q),
        Request::ProteinIsoforms(q) => crate::protein::isoforms(cx, q),
        Request::ProteinStructures(q) => crate::protein::structures(cx, q),
        Request::ProteinSequence(q) => crate::protein::sequence(cx, q),
        Request::SearchProtein(q) => crate::protein::search(cx, q),
        Request::GetProtein(q) => crate::protein::get(cx, q),
        Request::SearchPhenotype(q) => crate::phenotype::search(cx, q),
        Request::GetPhenotype(q) => crate::phenotype::get(cx, q),
        Request::SearchBiomarker(q) => crate::biomarker::search(cx, q),
        Request::GetBiomarker(q) => crate::biomarker::get(cx, q),
        Request::SearchOrganization(q) => crate::organization::search(cx, q),
        Request::SearchGrant(q) => crate::grant::search(cx, q),
        Request::SearchPathway(q) => crate::pathway::search(cx, q),
        Request::GetPathway(q) => crate::pathway::get(cx, q),
        Request::PathwayGenes(q) => crate::pathway::genes(cx, q),
        Request::PathwayEvents(q) => crate::pathway::events(cx, q),
        Request::SearchStudy(q) => crate::study::search(cx, q),
        Request::GetStudy(q) => crate::study::get(cx, q),
        Request::SearchPgx(query) => crate::pgx::search(cx, query),
        Request::GetPgx(query) => crate::pgx::get(cx, query),
        Request::GetPgxAnnotation(query) => crate::pgx::annotation(cx, query),
        Request::SearchDiagnostic(q) => crate::diagnostic::search_gene(cx, q),
        Request::GetDiagnostic(q) => crate::diagnostic::get(cx, q),
        Request::SearchAdverseEvent(query) => crate::adverse_event::search_command(cx, query),
        Request::GetAdverseEvent(q) if q.source() == biomcp_types::AdverseEventSource::Maude => {
            crate::adverse_event_maude::get(cx, q)
        }
        Request::GetAdverseEvent(q) => crate::adverse_event::get(cx, q),
        Request::SearchDisease(query) => crate::disease::search(cx, query),
        Request::GetDisease(query) => crate::disease::get(cx, query),
        Request::SearchDrug(query) => drug_search(cx, query),
        Request::GetDrug(query) => drug_get(cx, query),
        Request::GetDrugBatch(query) => crate::status::empty(
            (biomcp_types::DrugBatch {
                items: Box::default(),
            })
            .with_query(query.clone()),
        ),
        Request::GetWhoMedicine(query) => crate::drug::who::get(cx, query),
        Request::GetDrugMarkets(query) => crate::drug::markets::get(cx, query),
        Request::VariantAssertions(query) => crate::variant::assertions::get(cx, query),
        Request::VariantPopulation(query) => crate::variant::population_detail::get(cx, query),
        Request::VariantNormalize(query) => crate::variant::normalize::normalize(cx, query),
        Request::SearchVariant(query) => crate::variant::search::discover(cx, query),
        Request::VariantRecurrence(query) => crate::variant::recurrence::run(cx, query),
        Request::GetVariant(query) => crate::variant::lookup(cx, query),
        Request::TrialDocument(query) => crate::trial::document::run(cx, query),
        Request::GetTrial(query) => crate::trial::get::get(cx, query, arm_projection),
        Request::SearchTrial(query) => crate::trial::search_bound(cx, query),
        Request::ArticlePdf(query) => crate::article::pdf::download(cx, query, false).out,
        Request::ArticleEvidence(query) => crate::article::evidence::run(cx, query),
        Request::ArticleRecommend(query) => crate::article::recommend::run(cx, query),
        Request::ArticleSupplement(query) => crate::article::supplement::read(cx, query),
        Request::ArticleText(query) => crate::article::text::read(cx, query),
        Request::ArticleCitations(query) => crate::article::edges(cx, query, false),
        Request::ArticleReferences(query) => crate::article::edges(cx, query, true),
        Request::GetArticle(query) => crate::article::get::get(cx, query),
        Request::SearchArticle(query) => crate::article::search(cx, query),
        Request::GetGene(query) => gene::get::get(cx, query),
        Request::SearchGene(query) => gene::search::search(cx, query),
    };
    crate::publish::finish(&mut out, request, cx.fresh);
    crate::status::settle_get(&mut out, request);
    crate::route_scope::explain(request, &mut out);
    out
}
/// Run the parts of a several-section drug get, in order; parts that read one record share it.
pub fn run_drug_parts(cx: &Ctx<'_>, parts: &[biomcp_types::DrugGet]) -> Vec<Outcome> {
    let mut outcomes = crate::drug::get_parts(cx, parts);
    crate::drug::finish_names(cx, parts, None, &mut outcomes);
    for (part, out) in parts.iter().zip(&mut outcomes) {
        crate::drug::others_unchecked(part, out);
        let request = Request::GetDrug(part.clone());
        crate::publish::finish(out, &request, cx.fresh);
        crate::status::settle_get(out, &request);
        crate::route_scope::explain(&request, out);
    }
    outcomes
}

fn drug_get(cx: &Ctx<'_>, query: &biomcp_types::DrugGet) -> Outcome {
    let mut out = crate::drug::get(cx, query);
    crate::drug::others_unchecked(query, &mut out);
    crate::drug::finish_names(
        cx,
        std::slice::from_ref(query),
        None,
        std::slice::from_mut(&mut out),
    );
    out
}

fn drug_search(cx: &Ctx<'_>, query: &biomcp_types::DrugSearch) -> Outcome {
    use biomcp_types::DrugSource;

    let mut out = match query.source() {
        DrugSource::PurpleBook => crate::drug::purple_book::search(cx, query),
        DrugSource::FdaSafetySignals => crate::drug::signals::search(cx, query),
        DrugSource::FdaWithdrawnApprovals => crate::drug::withdrawals::search(cx, query),
        DrugSource::WhoPq
        | DrugSource::FdaDrugRecall
        | DrugSource::FdaCrl
        | DrugSource::Mychem
        | DrugSource::Chembl
        | DrugSource::Opentargets
        | DrugSource::Civic
        | DrugSource::OpenfdaLabel
        | DrugSource::Drugsfda
        | DrugSource::Ema
        | DrugSource::Ddinter
        | DrugSource::WhoEml
        | DrugSource::FdaDsc => crate::drug::search_with_aliases(cx, query),
    };
    crate::drug::finish_names(cx, &[], Some(query), std::slice::from_mut(&mut out));
    crate::drug::finish_search(query.source(), &mut out);
    out
}
