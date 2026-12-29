#![doc = include_str!("../README.md")]
// The fixed migration-message schema expands one enum of wire literals.
#![recursion_limit = "512"]
use biodata::{
    Build, CtgovStudyType, CtgovTrialPhase, CtgovTrialStatus, Cytoband, Doi, EnsemblGeneId, Error,
    EuropePmcId, Expression, ExpressionSyntax, GeneSymbol, HgncId, HgvsText, License, LocusGroup,
    NcbiGeneId, NctId, PartialDate, Pmcid, Pmid, PredictorScore, RcvId, RsId, ScvId, Text,
    TrialArm, TrialContact, TrialDocument, TrialIntervention, TrialLocation, TrialOfficial,
    TrialOutcome, TrialReference, TrialSex, Variant, VariantId, VcvId, canonical_enum, text_value,
};

#[macro_use]
mod response_page;
mod chromosome;
pub use chromosome::primary_chromosome;
mod latin;
mod paged;
pub use latin::latin_base;
mod openfda;
pub use openfda::{openfda_phrase, openfda_words};
pub use paged::{HELD_PAGE_MAX, Paged, SEARCH_PAGE_MAX};
mod research;
pub use research::{
    ResearchEnvelope, ResearchFetch, ResearchHit, ResearchSearch, ResearchSearchMetadata,
};
mod predictor;
mod query;
// Export new public response types inside `response` and again at the crate root.
// `unreachable_pub` reports a missing crate-root re-export.
mod response;
pub use response::HpoDiseasePage;
pub use response::{KeyCheck, KeyCheckStatus, SchemaCatalog, SchemaEntry};
pub use response::{
    SourceDateTime, SourceDateTimeValue, SourceLocalTimestampValue, SourceTimestamp,
    SourceTimestampTimezone, SourceTimestampValue, SourceUpdated,
};
mod source;

pub use biodata::ArticleIndexing;
pub use predictor::{
    ComponentLabel, ComponentTerms, ComponentUpload, CosmicFragment, CosmicIdentity,
    SubjectQualification, VariantComponent, VariantConservation, VariantCosmic, VariantPredictors,
};
pub use query::PhaseFilter;
pub use query::{ArticleEdges, EdgeSource};
pub use query::{ArticleEvidence, ArticlePdf, ArticleRecommend};
pub use query::{
    ArticleFilter, ArticleSearch, ArticleSort, ArticleSource, ArticleType, RetractionFilter,
    dehyphenated_name_number, europepmc_hyphen_phrase, is_hyphenated_name_number,
    pubmed_hyphen_fallback,
};
pub use query::{ArticleGet, ArticleSection, ArticleSectionWord};
pub use query::{ArticleSupplement, ArticleText, SheetRows};
pub use query::{COMMANDS, CommandSpec, Rewrite, command_paths};
pub use query::{
    CivicClaimKind, CivicEvidenceFilter, CivicEvidenceLevel, CivicEvidenceSignificance,
    CivicEvidenceStatus, VariantSection,
};
pub use query::{ConstraintRelease, GeneGet, GeneSearch, GeneSection, GeneSectionWord, Request};
pub use query::{
    MyVariantQuery, VariantRegion, VariantSearch, VariantSearchField, VariantSearchSource,
    protein_query_forms,
};
pub use query::{
    NciBiomarkerUse, TrialFilter, TrialPhaseFilter, TrialSearch, TrialSource, TrialStatusFilter,
    VariantSpellings, codon_split, exact_terms, is_criteria_group, variant_terms,
};
pub use query::{
    NormalizationSource, VariantGet, VariantGetEcho, VariantGetQuery, VariantNormalize,
    VariantResolver,
};
pub use query::{RecurrenceSource, VariantRecurrenceQuery};
pub use query::{SponsorRole, SponsorType, country_near, is_registry_expression, registry_filter};
pub use query::{TrialDocumentGet, TrialDocumentSaveQuery};
pub use query::{TrialGet, TrialRecordType, TrialSection};
pub use query::{VariantInput, VariantNamespace};
pub use query::{VariantPopulationQuery, VariantPopulationQueryEcho};
pub use response::TrialParameter;
pub use response::{
    AnnotatedEntity, AnnotationKind, Annotations, ArticleCitationCounts, ArticleSections,
    ArticleTldr,
};
pub use response::{ArticleCardItem, ArticleCards, ArticleMatch, ArticleResolution};
pub use response::{ArticleEdgeItem, ArticleEdgePage, CitationIntent, EdgeOrder};
pub use response::{
    ArticleEvidenceResult, ArticleRecommendations, CitationContexts, CitationParagraphs,
    EvidenceContext, EvidenceNotice, EvidenceParagraph,
};
pub use response::{
    ArticleItem, ArticlePage, ArticleSentence, CacheProblem, CopyOrigin, CopyReceipt,
    LitVarCandidate, PoolInfo, RegistryVersion, SourceNotice, WithheldArticleText, pubmed_key,
    row_key,
};
pub use response::{ArticlePdfResult, PdfLink, PdfSaved, license_terms};
pub use response::{
    ArticleSaved, ArticleTextResult, FigureCaption, FullText, PmcRecordVersion, TextContent,
    TextHit, TextPart,
};
pub use response::{
    ArticleSupplementResult, CellFragment, SheetRow, SupplementContent, SupplementFile,
    SupplementFileKind, SupplementSheet, SupplementSheetRow, Supplements, supplement_readable,
};
pub use response::{BundleSize, ComponentHealth, StoreSize};
pub use response::{
    CancerPtpm, Capped, CivicGene, ClinGenActionability, ClinGenActionabilityContext,
    ClinGenActionabilityPair, ClinGenActionabilityRow, ClinGenGene, ClinGenGeneDosage,
    ClinGenRegion, ClinGenRegionDosage, ClinGenValidity, ClinVarGeneCounts, ClinVarGermlineCounts,
    ClinVarReviewCounts, GenccGene, GenccSubmission, GeneExpression, PathwayRef, ReactomeId,
    RnaAbundance, RnaUnit, TissueNtpm,
};
pub use response::{
    CivicClaimPage, CivicCommonStatement, CivicFeatureType, CivicMember, CivicMembership,
    CivicNativeClaim, CivicProfile, CivicProfileName, CivicStatement, CivicTherapy,
    HotspotCandidate, HotspotMembership, OncokbVariantRecord, VariantCivic, VariantHotspots,
    VariantOncokb, VariantSections, civic_mapping_incomplete,
};
pub use response::{
    ConfigurationHealth, ConfigurationNotice, ConfigurationNoticeCode, ConfigurationVariable,
    DisableGroup, DisabledComponent, Health, HttpHealth, LocalBundleState, SourceHealth,
};
pub use response::{Constraint, GeneSections, Protein};
pub use response::{
    EmptyQuery, Envelope, GeneCards, GeneItem, GenePage, Incomplete, ItemStatus, PageInfo,
    ResponseBody, Section, SourceOutcome, SourceRecord, SourceState, SourceStatus,
    SourceStatusView, Status, Step, StepKind,
};
pub use response::{ErrorCode, ErrorEnvelope, ErrorMessage, ErrorStatus, Problem, ProblemCode};
pub use response::{
    GnomadCounts, GwasAssociation, GwasCatalogAllele, GwasCatalogAlleleKind, GwasEffectAllele,
    GwasTrait, VariantGwas, VariantPopulation, VariantPopulationResult,
};
pub use response::{
    Help, HelpArgument, HelpCommand, HelpQuery, HelpWord, KeyHelp, KeyState, KeyTier, Oncokb,
    OncokbCard, OncokbGeneType, OncokbTranscript, RegisteredKey, RegisteredKeys, StoreClean,
    SwitchableSource, SwitchableSources, SyncQuery, SyncResult,
};
pub use response::{NciArmRecord, NciEligibilityPage, NciTextPage, NciTrialSections};
pub use response::{NciTrial, NciTrialCards, NciTrialItem, NciTrialPage};
pub use response::{NormalizationMessage, NormalizationResult, VariantNormalization};
pub use response::{RecurrenceGranularity, RecurrenceTerms, VariantRecurrence};
pub use response::{
    TrialArmRecord, TrialCardItem, TrialCards, TrialContactRecord, TrialEligibilityAgeScope,
    TrialEligibilityArm, TrialEligibilityPage, TrialItemFailure, TrialLocationsPage, TrialRecords,
    TrialRemainingOutcome, TrialRemainingOutcomes, TrialResultsPage, TrialSections, TrialSite,
};
pub use response::{TrialConditionResolution, TrialPage, TrialSiteCount, TrialSiteCounts};
pub use response::{
    TrialDocumentHit, TrialDocumentReadResult, TrialDocumentResult, TrialDocumentSaved,
    TrialDocumentText,
};
pub use response::{VariantCard, VariantHeader, VariantResolution, VariantTranscriptRow};
pub use response::{VariantPage, VariantSearchExclusionReason, VariantSearchExclusions};
pub use source::{Reason, Source, Use};

pub use query::GrantSearch;
pub use query::{OrganizationSearch, OrganizationSource};

mod article;

pub use article::{Article, ArticleInput, ArticleMatchKind};
pub use biodata::{
    AbstractPart, DiseaseConcept, MeshHeading, MeshQualifier, PublicationRelation as Correction,
    PublicationRelationDirection as CorrectionRelation, PublicationRelationKind as CorrectionKind,
    PublicationType,
};

pub use query::GeneInput;
pub use response::{GeneHeader, GeneIdentity, GeneResolution, WithdrawnGene};

pub use response::TrialHeader;

pub use query::{AssertionId, AssertionSource, ClinvarRecordKind, VariantAssertionsGet};
pub use response::{VariantAssertion, VariantAssertions};

pub use query::{
    DiseaseGet, DiseaseId, DiseaseOntology, DiseaseSearch, DiseaseSection, DiseaseSource,
};

pub use response::{
    DiseaseAssociationItem, DiseaseCard, DiseaseGenes, DiseaseHeader, DiseaseHierarchy,
    DiseaseIncidence, DiseasePage, DiseasePhenotypes, DiseasePrevalence, DiseaseSites,
    DiseaseSurvival, DiseaseSynonymItem, DiseaseSynonyms, DiseaseXrefs,
    OrphadataExportAttributions, OrphanetEpidemiologyItem,
};
mod drug;
pub use drug::{
    DEFAULT_DRUG_APPROVALS_LIMIT, DrugApprovals, DrugApprovalsPart, DrugBatch, DrugBatchBody,
    DrugBatchGet, DrugBatchItem, DrugCard, DrugCivic, DrugCivicClaim, DrugCivicPage, DrugCivicPart,
    DrugCivicStreams, DrugCrlCard, DrugCrlHeader, DrugCrlMatch, DrugCrlPage, DrugCrlText,
    DrugEssentialMedicineDecision, DrugEssentialMedicineListing, DrugEssentialMedicines,
    DrugFdaCandidate, DrugFdaDocument, DrugFdaIngredient, DrugFdaLatestSubmission,
    DrugFdaOriginalApproval, DrugFdaPage, DrugFdaProduct, DrugFdaProperty, DrugFdaSort,
    DrugFdaSubmission, DrugFdaSupplementPurpose, DrugGet, DrugHeader, DrugIndicationRow,
    DrugIndications, DrugIndicationsPart, DrugInteractions, DrugInteractionsPart, DrugLabel,
    DrugLabelExcerpt, DrugLabelFragment, DrugLabelHistory, DrugLabelHistoryPart, DrugLabelMatches,
    DrugLabelPart, DrugLabelText, DrugLevelCount, DrugMarket, DrugMarketState, DrugMarkets,
    DrugMarketsGet, DrugNameMatch, DrugNameResolution, DrugNameSelector, DrugOncokbLookup,
    DrugOncokbMissing, DrugPage, DrugPurpleBookPage, DrugPurpleBookProducts, DrugRecallCard,
    DrugRecallClassification, DrugRecallCountUnit, DrugRecallHeader, DrugRecallPage, DrugRecords,
    DrugRegulatory, DrugRegulatoryContext, DrugRegulatoryPart, DrugSafetyCommunication,
    DrugSafetyCommunicationCard, DrugSafetyCommunicationPage, DrugSafetyMatch, DrugSafetySignal,
    DrugSafetySignalPage, DrugSearch, DrugSection, DrugSectionBody, DrugSectionPart,
    DrugSectionReply, DrugSections, DrugSource, DrugTargets, DrugTargetsPart, DrugWhoCard,
    DrugWhoGet, DrugWhoPage, DrugWhoRow, DrugWithdrawal, DrugWithdrawalPage, DrugXrefs,
    DrugXrefsPart, EmaRegulatoryFlags, LabelApplicationType, LabelApplicationTypeStatus,
    LabelHistorySection, LabelHistorySource, LabelNameStatus, LabelVersion, LabelVersionMatch,
    LabelVersionState, LabelVersionSummary, OPENFDA_LABEL_HEADINGS, PurpleBookDesignationCount,
    PurpleBookLicense, PurpleBookPresentation, PurpleBookProduct, PurpleBookReference,
    ResolvedSearch, SearchName, WhoDateStatus, biologic_suffix_base, in_decision_window,
    openfda_label_field, parse_crl_application,
};

pub use query::{CheckedQuery, QueryInvalid};

mod saved;
pub use saved::{
    ChangeReport, ChangeSnapshot, ChangeState, NoteTargetKind, Saved, SavedList, SavedListItem,
    SavedNote, SavedNoteTarget, SavedRef, SavedSearch, SavedSkipped, SavedSnapshot,
    SavedSnapshotRow, SavedSnapshotSource,
};

mod adverse_event;
pub use adverse_event::{
    AdverseEventAggregate, AdverseEventDevice, AdverseEventDevices, AdverseEventDrug,
    AdverseEventDrugRole, AdverseEventDrugs, AdverseEventFaersCard, AdverseEventGet,
    AdverseEventHeader, AdverseEventIdentifierRecords, AdverseEventIdentifierSection,
    AdverseEventIdentifiers, AdverseEventIdentityCounts, AdverseEventMaudeCard,
    AdverseEventNarrative, AdverseEventNarrativeItem, AdverseEventPage, AdverseEventReaction,
    AdverseEventReactionCount, AdverseEventReactionCounts, AdverseEventReactionMatch,
    AdverseEventReactions, AdverseEventReceivedCount, AdverseEventRecords, AdverseEventReportSort,
    AdverseEventSearch, AdverseEventSection, AdverseEventSerious, AdverseEventSource,
    FAERS_SUSPECT_CODE, MaudeEventType, ReportUnit, VAERS_INFLUENZA, VaersSection, VaersSort,
    VaersSummary, vaers_vaccine_code,
};

mod pgx;
pub use pgx::*;
pub use query::{
    DiagnosticAggregate, DiagnosticGet, DiagnosticGetSource, DiagnosticId, DiagnosticSearch,
    DiagnosticSearchSource, DiagnosticSection, DiagnosticSort,
};
pub use response::{
    CompanionColumn, CompanionDiagnosticRow, CompanionMatch, CompanionOwned, DiagnosticCandidate,
    DiagnosticCard, DiagnosticCompanion, DiagnosticConditions, DiagnosticGenes, DiagnosticMethods,
    DiagnosticPage, DiagnosticProductCodeCount, DiagnosticProductCodeCounts, DiagnosticRegulatory,
    DiagnosticRegulatoryField, DiagnosticRegulatoryFragment, DiagnosticSummary,
    DiagnosticSupplements, GtrCard, GtrHeader, GtrNameMatch,
};

pub use response::{DecisionReading, DiagnosticClearance, DiagnosticPmaCard, DiagnosticPmaHeader};

/// Source-specific diagnostic page counting vocabulary.
pub use response::DiagnosticCountUnit;

#[cfg(feature = "schema")]
pub use drug::DrugGetCommand;
#[cfg(feature = "schema")]
pub use query::DiseaseSearchCommand;

mod gwas;
pub use gwas::*;
mod phenotype;
pub use phenotype::*;
pub use query::{
    PathwayEventsQuery, PathwayGenesQuery, PathwayGet, PathwaySearch, PathwaySection, PathwaySource,
};

pub use response::{
    PathwayCard, PathwayEvents, PathwayGeneCount, PathwayGeneCountScope, PathwayGenes,
    PathwayLeftOut, PathwayNamespaceCount, PathwayPage, PathwayPageInfo, PathwayTotalKind,
    WikiPathwaysCatalogReceipt, WikiPathwaysSync, pathway_header,
};

mod protein;
pub use protein::*;
mod study;
pub use study::*;

mod cell_line;
pub use cell_line::*;

mod author;
pub use author::*;

pub use response::{AlphaGenomeScorer, AlphaGenomeScorerPage, VariantAlphaGenome};

pub use response::{CivicKind, CivicSignificance, CivicStatus};

pub use response::{GRANT_HINT, GrantPage};
pub use response::{Organization, OrganizationPage};

pub use query::{BiomarkerGet, BiomarkerSearch, BiomarkerSource};
pub use response::{BiomarkerPage, BiomarkerResult};

pub use response::{UsageArguments, UsageError};

pub use response::{Reply, ReplyBody, ReplyData};

mod coverage;
pub use coverage::{command_implicit_sources, command_section_component, command_section_sources};

#[cfg(feature = "schema")]
pub use adverse_event::AdverseEventSearchCommand;

pub use response::{PdfMissing, PdfText, PdfTextHit, PdfTextState};
pub use response::{
    TrialAdverseEvents, TrialBaseline, TrialBaselineMeasure, TrialEnrollment, TrialEvent,
    TrialEventGroup, TrialEventStats, TrialFlowAchievement, TrialFlowDrop, TrialFlowMilestone,
    TrialFlowPeriod, TrialFlowReason, TrialParticipantFlow, TrialPostedCard, TrialPostedOutcome,
    TrialResultAnalysis, TrialResultCategory, TrialResultClass, TrialResultCount,
    TrialResultDenominator, TrialResultGroup, TrialResultMeasurement, TrialResultRecord,
};

pub use response::{
    DiseaseCuration, DiseaseCurationCoverage, DiseaseCurationGene, DiseaseValidity,
};

mod text_match;
pub use text_match::{alphanumeric_words, same_spelling};

pub use query::{NumericDiseaseId, canonical_disease_id, obo_curie};
