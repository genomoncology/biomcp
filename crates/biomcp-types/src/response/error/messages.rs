//! Fixed refusal and migration messages shared by the runtime and schema.
use super::literals::singleton;

singleton! {
    /// Fixed input-free error and migration guidance.
    pub ErrorMessage {
        FlagLikeInput => "A record ID cannot start with a dash. Supply a record ID and use help to check the options.",
        EmptyKey => "No API key was supplied. Enter it at the prompt or pass one line on stdin.",
        CacheMaintenance => "Use store clean for supported cache maintenance.",
        CacheReport => "Cache reports have been retired. See biomcp help store for supported commands.",
        SearchAll => "Cross-entity search has been retired. Choose an entity from biomcp help search.",
        SnpediaNoRoute => "BioMCP has no route for MyVariant.info SNPedia annotations.",
        CpicAllelesNoRoute => "BioMCP has no route for standalone CPIC allele records. CPIC diplotype lookup accepts a pair of alleles.",
        ClinpgxVariantKindNoRoute => "BioMCP has no route for ClinPGx variant-kind annotations by gene.",
        MeshDiseaseNoRoute => "BioMCP has no route for MeSH disease IDs. Search by disease name to find a supported ID.",
        SeerPrevalenceNoRoute => "BioMCP has no route for SEER prevalence records. SEER incidence and survival use their own sections.",
        EuropePmcNonArticleNoRoute => "BioMCP has no route for Europe PMC patents or theses.",
        BookshelfNoRoute => "BioMCP has no route for NCBI Bookshelf IDs.",
        BiomarkerTooBroad => "biomarker search is too broad; narrow --name or get one exact NCIt code",
        OrganizationTooBroad => "organization search is too broad; narrow --name, --city, --state, --country, \
        --postal-code, --family or --lat/--lon/--distance",
 VariantNormalizeForms => "normalization accepts reference-qualified HGVS, or chromosome genomic HGVS with CAR \
 and --build; convert rsIDs, clinvar:N, VCV accessions and genomic coordinates with get variant <ID> first",
 VariantNormalizeRoute => "normalization needs reference-qualified HGVS; for gene shorthand use search variant \
 --gene <SYMBOL> --coding <CHANGE> or --protein <CHANGE>, then get variant <ID>",
 VariantNormalizeVersion => "this HGVS reference needs a version number, such as NM_000245.4:c.3028G>A or \
 ENST00000397752.8:c.3028G>A",
 GwasPositiveThreshold => "--p-value threshold must be a positive probability in scientific notation",
 WhoSearchFilters => "WHO PQ search requires a name, --therapeutic-area or a --prequalified-from/--prequalified-to date range",
 // Published in biomcp.error/5; DrugsfdaSearchSelectors replaced it (1571).
 DrugsfdaSearchFilters => "Drugs@FDA search requires a drug name or --applicant",
 DrugsfdaSearchSelectors => "Drugs@FDA search requires a drug name, --applicant, --approved-from or --approved-to",
 WhoIvdYears => "WHO IVD publishes only the prequalification year; give --prequalified-from/--prequalified-to as YYYY",
 SourceSelector => "choose one of the source selector values", UnsupportedFilter => "a selected source does not support the requested filters",
 DrugFdaRegulatorySection => "Drugs@FDA does not have a regulatory section. Use approvals for the application's FDA submission history.",
 DrugSectionsIncompatible => "no single drug source serves all requested sections; request sections from one source per call, or run the calls in next",
 DrugBiosimilarsSection => "biosimilars is not a drug get section. Search the FDA Purple Book for the reference drug's biosimilar roster.",
 FieldsLabelText => "--fields selects label identity or fragment row fields. Find the text at result.label.data.text in each label reply.",
 TooManyPmids => "citation ordering exceeds the PMID limit; narrow the search",
 McpResultTooBroad => "MCP tool result exceeds the character cap in error.count; narrow \
 --limit or --section-limit, select one source or section, or fetch one exact record",
 SchemaUsage => "use biomcp schema to list known artifact IDs", Arguments => "expected a supported command with checked arguments",
 ArgumentRefused => "error.option is missing or not accepted for this input; follow next, or read help for its accepted forms",
 ArgumentMissing => "required option missing: add error.option with a value valid_values accepts",
 ArgumentNoValue => "option given without a value: give error.option a value valid_values accepts",
 ArgumentUnknown => "unknown option: this command has no error.option; run next, or use an option valid_values lists",
 ArgumentHgvsSearch => "Unknown variant search option --hgvs. Use variant normalize --hgvs for an HGVS expression.",
 FetchUrl => "Fetch takes an ID returned by search. BioMCP cannot fetch arbitrary URLs.",
 ProteinNonHuman => "This UniProt accession is non-human. BioMCP covers reviewed human proteins only.",
 ProteinAccessionUnreviewed => "This UniProt accession is unreviewed. BioMCP covers reviewed human proteins only.",
 ProteinDeleted => "UniProt deleted this accession. BioMCP covers active reviewed human proteins only.",
 GeneSourceSection => "get gene rejects --source. Use clingen for ClinGen, gencc for GenCC, or constraint for gnomAD.",
 GeneSearchSource => "search gene does not take --source. It looks up HGNC names and aliases. Use get disease NAME gene-validity for disease curation.",
 PathwaySourceImplicit => "get pathway rejects --source. The Reactome stable ID selects Reactome.",
 PathwayMultipleSections => "get pathway allows only one section. Use all for the first pages of genes and events. Page each section separately.",
 CellLineMultipleSections => "get cell-line allows only one section per call. Choose one from valid_values or use all for the first pages.",
 CellLineAccession => "get cell-line needs an accession, such as CVCL_0030; search cell-line finds it by name",
 DrugCommunicationId => "get drug --source fda-dsc needs a communication's UUID; search drug --source fda-dsc finds it by drug name",
 ArticleTextPaging => "Use --part N for one body part. Use --offset only with --find or --variant to page matches. Article text does not take --limit.",
 ArticleOutline => "fulltext returns an outline. Use article text to search or save the paper.",
 ArgumentValue => "value not accepted: give error.option a value valid_values accepts",
 ArgumentTextUnplaced => "this command takes no text outside an option; next gives the words to error.option",
 ArgumentRepeated => "option repeated: give error.option once, in the form valid_values shows",
 ArgumentCombination => "error.option cannot be combined as given; valid_values lists the conflicting options",
 ArgumentSectionUnknown => "unknown section: error.option is not a section of this record; valid_values lists them",
 ArgumentSectionNotId => "unknown section: error.option was read as a section, not an ID; valid_values lists the sections; \
 to read it as an ID, give it first or use --section",
 ArgumentSectionNotIdTyped => "unknown section: error.option was read as a section, not an ID; valid_values lists the sections; \
 to read it as an ID, give it first or set the section field",
 ArgumentIdAfterSection => "error.option follows a section word and is not a section; put IDs before sections",
 FieldsUnknown => "--fields takes row fields from valid_values, or a dotted path inside one; next puts each name it can place in the field \
 that holds it; error.unplaced lists the names it cannot place",
 FieldsUnsaid => "--fields takes row fields from valid_values, or a dotted path inside one; next puts each name it can place in the field \
 that holds it; error.unplaced lists the names it cannot place, but one that is not letters, digits, _ and . is not repeated",
 FieldsRowsOnly => "--fields does not narrow this call yet; it narrows search rows and some sections' rows; drop --fields to read it whole",
 FieldsClinvarCounts => "ClinVar gene counts require every count and its scope; drop --fields to read them.",
 FieldsCellLineNames => "Cell-line names require both the name and its kind; drop --fields to read them.",
 FieldsPathwaySummary => "Pathway summary is source text, with no row columns; drop --fields to read it.",
 SavedNameUnknown => "no saved result has this name; --pool and --snapshot take only a name from a reply's next \
 step; run the suggested command",
 OffsetWithoutSaved => "a nonzero offset needs the --pool or --snapshot name from a reply's next step; run the \
 suggested first-page command, then follow its next command",
 ArticleGetLimit => "get article takes 1 to 20 IDs per call; split a longer list into several calls",
 LabelHistoryOffset => "--offset needs --every-version: label-history pages only while it reads every version; add --every-version, or drop \
 --offset (also spelled --section-offset)",
 LabelHistorySectionUnknown => "label-history reads only the label sections in valid_values; give --label-section one of them, or read another \
 section with: get drug <NAME> label --label-section NAME",
 LabelHistoryOffsetIncomplete => "--offset needs --every-version, and label-history also needs --find TEXT and --label-section with a section \
 from valid_values; add what is missing, or drop --offset (also spelled --section-offset)",
 LabelHistoryOffsetSection => "--offset needs --every-version, and label-history reads only the label sections in valid_values; add \
 --every-version and give --label-section one of them, or read another section with: get drug <NAME> label --label-section NAME",
 DrugApprovalDocumentList => "Give one FDA letter ID per call. Repeat the call with each document ID.",
 DrugApprovalDocumentFind => "next reads the named FDA approval document. Search for the phrase in the document text in the reply.",
 DrugHistoryApprovals => "next reads the application's FDA submissions, with any decision dates kept. To find when text first appeared, \
  use label-history with --label-section and --find.",
 DrugHistoryDatesNeedText => "label-history needs --find and --label-section. Next keeps your decision dates and lists FDA submissions.",
 DrugHistoryLimitNeedsText => "label-history needs --find TEXT and a supported --label-section. Next adds --find warning \
  as an example and keeps your section if supported, or uses boxed_warning.",
 DrugHistoryNeedsTextAndLimit => "label-history needs --find TEXT and a supported --label-section, and accepts \
  --section-limit 1 to 50 (at most 10 label PDFs open per call). Next uses --section-limit 50, adds --find warning \
  as an example, and keeps your section if supported, or uses boxed_warning.",
 DrugHistoryNeedsSection => "label-history needs --label-section with one of the sections in valid_values. Next is the same \
  label-history call with --label-section boxed_warning as an example; replace it with the section to search.",
 DrugHistoryNeedsSectionAndLimit => "label-history needs --label-section with one of the sections in valid_values, \
  and accepts --section-limit 1 to 50 (at most 10 label PDFs open per call). Next uses --section-limit 50 \
  and --label-section boxed_warning as an example; replace it with the section to search.",
 DrugSectionLimitFifty => "--section-limit for this section accepts 1 to 50 (label-history opens at most 10 label PDFs per call). \
  Held-page sections (approvals, interactions, label, regulatory, xrefs, essential-medicines, and CIViC claims) accept up to 200.",
 DrugLabelEveryVersion => "--every-version reads archived labels through label-history. Next uses that route. When omitted, \
  it uses --label-section boxed_warning or --find warning as examples.",
 DrugGetOneId => "drug get takes one ID per call. Use the individual calls in next.",
 DrugHistoryHeading => "next uses the equivalent section name for the historical text search.",
 DrugHistoryCurrentLabel => "next reads the current label. To find when text first appeared, use label-history with --label-section and --find.",
 DrugLabelFindHeading => "a label match needs --label-section. Next checks the current warnings and adverse reactions. \
  To search another heading, name it with --label-section.",
 DrugLabelFindPaging => "a label match returns bounded excerpts without section paging. Next searches the same \
  current label sections for the same text.",
 DrugFindLimit => "--find takes at most 5 values. Next searches the first 5; search the rest in another call.",
 PmaSupplementRead => "The parent PMA provides the summary and supplement list. Follow next to read it.",
 DrugWithdrawalQuery => "search FDA withdrawals by drug, indication or withdrawal year: search drug <TEXT> \
 --source fda-withdrawn-approvals",
 McpSync => "sync is unavailable over MCP; run it from the command line",
 McpStoreClean => "store clean is unavailable over MCP; run it from the command line", McpKey => "key is unavailable over MCP; run it from the command line",
 McpVersion => "version is a CLI command. Run biomcp version from the command line",
 McpSkill => "skill is a CLI command. Use help skill render to read the guide over MCP",
 McpConfig => "mcp-config is a CLI command. Run biomcp mcp-config from the command line",
 McpSourceList => "source list is a CLI command. Run biomcp source list from the command line",
 McpSaved => "use the saved tool in typed MCP mode or run biomcp saved from the command line",
 McpSavedCli => "run biomcp saved from the command line",
 McpHosted => "this command is unavailable in hosted mode", HostedHttp => "hosted mode runs only over HTTP behind the hosting front end; add --http",
 SavedRecordUnknown => "no saved search or list has this name; biomcp saved show lists the names",
 SavedNameTaken => "a saved search or list already has this name; choose another name or delete it with biomcp saved \
 delete NAME",
 SavedNewer => "saved.sqlite was written by a newer BioMCP; upgrade BioMCP to read it; the file is unchanged", SavedNoteUnknown => "no saved \
 note has this ID; biomcp saved show lists the notes",
 SavedAccount => "saved work in hosted mode needs a signed-in account; sign in to save searches, lists and notes",
 HostedKey => "add the source key in your account settings", UnknownCommand => "unknown command; use the suggested help command",
 Local => "local configuration, cache or recording failed",
 DamagedCache => "the cache file is damaged. Stop BioMCP and move the file and its WAL and SHM sidecars aside before retrying.",
 CacheBusy => "another BioMCP process is using the cache. Retry shortly.",

        GwasSearchArguments => "use: search gwas with --gene, --trait, --trait-id, --variant, --study or --pubmed; \
            --include-child-traits requires --trait-id; --extended-geneset requires --gene; use exact GCST \
            accessions, rsIDs, positive PMIDs and native trait IDs without repair; --limit is 1..50 and \
            --offset is a nonnegative integer; source p-value order is fixed with no --sort or local prefix \
            intersection",
        GwasGetArguments => "use: get gwas association:<positive ID> [loci] or get gwas <exact GCST accession> \
            [associations|ancestries]; bare numbers are unsupported; sections must match the resource kind; \
            --section-limit is 1..50 and --section-offset is a nonnegative integer; identities are never \
            repaired",
        TrialContinuationRejected => "ClinicalTrials.gov rejected this continuation request; run the suggested fresh \
            first-page search, then follow its next command",
        TrialContinuationUnavailable => "this trial continuation cannot verify its position and search selectors; run the \
            suggested fresh first-page search, then follow its next command",
        FaersOffset => "FAERS supports --offset up to 25000; narrow the filters to retrieve more reports",
        FaersDrugNames => "pass --drug once per literal name to search several names with OR; OR inside one --drug value \
            is not supported",
        FaersQueryLength => "FAERS_QUERY_MAX_BYTES is 4096 bytes for the escaped native query including filters; use fewer or shorter --drug names",
        AdverseReceivedCounts => "--aggregate received-year or received-month needs --received-from and --received-to; \
            use: --aggregate received-year --received-from <YYYY> --received-to <YYYY>",
        AdverseText => "use: search adverse-event <TEXT>; text stays literal",
        AdverseOutcome => "--outcome is retired; use --serious death or --serious hospitalization for report flags and \
            reactions for native outcomes; the old hospitalization and disability mappings were wrong",
        AdverseFrom => "renamed; use: --received-from", AdverseTo => "renamed; use: --received-to",
        AdverseSeriousChoices => "--serious accepts any, death, hospitalization, lifethreatening, disabling, congenital-anomaly or other",
        AdverseFilter => "this adverse-event filter is not supported", AdverseFaers => "renamed; use: --source faers",
        AdverseMaude => "use: search adverse-event <TEXT> --source maude",
        AdverseDeviceRecalls => "use: search diagnostic --source fda-device-recall; covers every medical device",
        AdverseSource => "choose --source faers or --source maude",
        VaersVaccineChoices => "supported vaccines are MMR and COVID19, or one exact native influenza code; use search \
            adverse-event influenza --source vaers to list influenza codes and labels",
        VaersInfluenzaCodes => "Choose one exact native influenza vaccine code; tables remain separate and are never summed. One \
            report may list several vaccines.",
        VaersFilter => "VAERS does not support FAERS filters; use search adverse-event TEXT --source faers for drug reports",
        VaersGet => "VAERS has no individual report get; use search adverse-event MMR --source vaers",
        AdverseVersion => "multi-version get is unproven", AdverseOutcomes => "use the card seriousness flags and the reactions section",
        AdverseConcomitant => "renamed; use: drugs", AdverseSection => "choose a named adverse-event section",
        DiagnosticSources => "choose --source gtr, fda-cdx, fda-pma, fda-510k, who-ivd or fda-device-recall for search; \
            choose --source gtr, who-ivd, fda-pma, fda-510k or fda-device-recall for exact get", DiagnosticType => "use: --type",
        DiagnosticCondition => "use: --condition-id MedGen:CUI with --source gtr; use an exact product card with --source who-ivd",
        DiagnosticManufacturer => "manufacturer and laboratory selectors are deferred", DiagnosticSection => "name one diagnostic section per request",
        DiagnosticRegulatory => "use: get diagnostic ID --source fda-pma; search diagnostic --source fda-cdx --device-id ID",
        DiagnosticWhoMarker => "use: search diagnostic --source who-ivd --marker TEXT",
        DiagnosticWhoType => "WHO type search is deferred; use: search diagnostic --source who-ivd --marker TEXT",
        DiagnosticGtrSync => "use: biomcp sync gtr", DiagnosticWhoSync => "use: biomcp sync who-ivd", DiagnosticList => "use: biomcp help diagnostic",
        PgxGene => "use: search pgx --gene <SYMBOL> --source cpic",
        PgxGet => "use: get pgx --gene <SYMBOL> [recommendations|guidelines|diplotype|annotations] --source <SOURCE>",
        PgxText => "drug-text and guideline-text search are dropped; use search pgx --gene <SYMBOL> --source cpic",
        PgxSelector => "this PGx selector is not yet supported; --drug-id is supported only on recommendations",
        PgxInteractions => "use: search pgx --gene <SYMBOL> --source cpic; get pgx --gene <SYMBOL> --source cpic",
        PgxFrequencies => "frequency pages are deferred because no harvested question needs them", PgxSection => "name one PGx section per request",
        PgxSectionLimit => "use: --section-limit", PgxSectionOffset => "use: --section-offset",
        PgxPhenotype => "--phenotype filters one drug's CPIC recommendation table; add --drug-id <DRUGID> \
            with the drug's CPIC key, which search pgx --gene <SYMBOL> --source cpic lists",
        PgxDrugId => "--drug-id takes CPIC's drug key, not a drug name, such as --drug-id RxNorm:32968 for clopidogrel; \
            search pgx --gene <SYMBOL> --source cpic lists each drug's drugid",
        PgxPhase => "unphased variants cannot select a diplotype; --diplotype requires an unchanged declared expression",
        Pharmgkb => "pharmgkb is retired; use: clinpgx",
        NciDisease => "NCI disease filters require an NCIt identifier such as C3224 (melanoma); use --keyword for free text",
        VariantIdentifier => "get variant needs an rsID, CAid, ClinVar Variation ID or reference-qualified HGVS; chromosome \
            notation needs --build; for gene shorthand use search variant --gene <SYMBOL> --protein <CHANGE> \
            or --coding <CHANGE>",
        VariantBuild => "renamed; use: --build", VariantProtein => "renamed; use: --protein with --gene",
        VariantPredict => "renamed; use: get variant <ID> predict", VariantPopulation => "use: variant population <ID> --detail",
        VariantStructure => "deferred; use: get gene <SYMBOL> protein",
        VariantOncokb => "use: get variant <ID> oncokb --build <GRCh37|GRCh38> --tumor-type <TEXT>; requires your oncokb key",
        ClinvarAssertionsAmbiguous => "This input matched several alleles. ClinVar assertions need one ClinVar Variation ID.",
        VariantErepo => "use: variant assertions <CAid> --source erepo; select --assertion <PCERid> --version <VERSION> for details; no gene-wide fallback",
        VariantNormalize => "use: variant normalize --source <car|mutalyzer|variantvalidator|all> --hgvs <TEXT>; VariantValidator and all require --build",
        VariantRecurrence => "use: variant recurrence <ID> --source cbioportal --gene <SYMBOL> --study <ID> --profile <ID> \
            --sample-set <ID>; no default cohort",
        VariantCgi => "deferred; no proved current CGI section", VariantCspec => "deferred until a harvested question requires variant cspec",
        VariantRawQuery => "--query takes MyVariant query syntax and needs --source myvariant; for a gene and change use \
            --gene <SYMBOL> --coding <CHANGE> or --protein <CHANGE>",
        VariantReviewStatusSource => "Add --source clinvar to search a gene by review status.",
        VariantQueryPolicy => "raw --query cannot enforce disabled source component terms; use declared protein or region \
            selectors and named filters, or clear the component restriction",
        TrialFacilityRadius => "the registry cannot bind --facility and radius to one site; choose one filter",
        DeviceRecallClassificationProductCode => "--classification selects device enforcement records, which carry no product code; \
            drop --product-code, or drop --classification and read each returned row's classification",
        DiagnosticIntendedUsePma => "--intended-use matches the FDA PMA approval-order statement and needs --source fda-pma; \
            openFDA publishes no intended-use text for 510(k) records, so select them with --product-code, \
            whose FDA classification name describes the device type",
        DiagnosticClassificationName510k => "--classification-name matches FDA's device classification name on 510(k) \
            and De Novo records and needs --source fda-510k",
        DiagnosticAggregate510k => "--aggregate product-code counts 510(k) records by FDA product code and needs --source fda-510k",
        DiagnosticGeneOrGeneId => "--gene and --gene-id each name one gene, by symbol or by NCBI GeneID; give one of them, not both",
        TrialCriteria => "retired; use: --criteria for literal registry eligibility text",
        TrialVariant => "retired; use: --variant for explicit discovery text", TrialSince => "renamed; use: --updated-since",
        TrialUntil => "renamed; use: --updated-until", TrialResults => "renamed; use: --has-results",
        TrialNoExpansion => "retired; registry discovery never invents chemical aliases",
        TrialBatch => "use: get trial <NCT>... [sections]; --mode and --pdf are article-only",
        VariantTrials => "use: search trial --variant <text> for literal discovery; no eligibility judgment",
        DiseaseText => "use: search disease <TEXT>; source text stays literal", DiseaseInheritance => "dropped; no clinical inheritance phrase expansion",
        DiseasePhenotypeFilter => "deferred; no proved native HPO-ID disease filter", DiseaseOnset => "dropped; clinical-course fields are not an onset filter",
        DiseaseNoFallback => "retired; disease search never falls back or rewrites a zero result",
        DiseaseLimit => "use: --limit", OffsetPastText => "--offset is past the end of this text; valid_values gives its offsets in characters",
        DiseaseJson => "use: --format json", DiseaseFresh => "use: --fresh to bypass cached replies",
        DiseaseOntologySelector => "use: search disease <TEXT> --source ols --ontology <mondo|doid|ncit>; mesh is not supported",
        DiseasePathways => "dropped; no disease-to-pathway gene fanout", DiseaseDiagnostics => "dropped; no disease diagnostic catalog fanout",
        DiseaseVariants => "dropped; use exact variant commands without disease fanout",
        DiseaseModels => "dropped; model-organism evidence is outside this disease slice",
        DiseasePrevalenceSource => "prevalence comes only from --source orphadata for a MONDO, DOID or Orphanet ID; \
            use: get disease <CURIE> prevalence --source orphadata",
        DiseaseGetSource => "Use --source with one of the listed sources for this disease ID and section.",
        DiseaseOrphadataSection => "Add the prevalence section to use --source orphadata.",
        DiseaseOrphaSection => "Add xrefs or prevalence to use --source orphadata.",
        DiseaseMonarchSection => "Add the genes or phenotypes section to use --source monarch.",
        DiseaseGenesSource => "Add --source monarch to read the genes section.",
        DiseasePhenotypesSource => "Add --source monarch to read the phenotypes section.",
        DiseaseFunding => "dropped; grant amounts do not answer the disease care questions",
        DiseaseCivic => "dropped; use: get variant <ID> civic; no disease-name join",
        DiseaseDisgenet => "dropped; no indispensable disease question establishes this source",
        DiseaseAll => "use: get disease <CURIE> <SECTION> --source <SOURCE>; no enrichment fanout",
        DiseaseClinicalFeatures => "renamed; use: get disease <CURIE> phenotypes --source monarch",
        DiseaseName => "use: search disease <TEXT>; select an exact CURIE before get",
        DiseaseSite => "use: search disease --source seer; then get disease <SITE> survival --source seer --dataset <CODE> --interval <CODE>",
        DiseaseStatistic => "incidence and survival come only from --source seer for a SEER cancer site, not an ontology ID; \
            use: search disease --source seer, then get disease <SITE> incidence --source seer",
        DiseaseOpenTargets => "deferred; Open Targets disease genes have no proved current section",
        DiseaseLabelSearch => "use: search drug --source openfda-label --indication <TEXT>; no disease synonym expansion",
        PhenotypeHelp => "use: help phenotype", TrialOffsetDeep => "ClinicalTrials.gov offsets reach row 5000; follow --next-page from next to go deeper",
        PhenotypeHpoSearch => "HPO term search has no proved paging contract; use: search phenotype TEXT --source monarch",
        PhenotypeHpoDiseases => "HPO serves term records. Use Monarch for the diseases section.",
        PhenotypeHpoHierarchy => "HPO serves term records. Use Monarch for the hierarchy section.",
        PhenotypeHpoGenes => "HPO serves term records. Use Monarch for the genes section.",
        PhenotypeSetOptions => "--group, --metric and --search-mode rank genes or diseases for HP IDs only; give the text \
            as HP IDs separated by commas: search phenotype <HP:ID>,<HP:ID> --group genes",
        PhenotypeSetOffset => "Monarch returns one ranked list of at most 50 rows for a set of HP IDs and has no further \
            pages; drop --offset and raise --limit up to 50",
        PhenotypeSetEmpty => "Monarch ranked nothing for this set, which it does when it knows none of the IDs; check \
            each ID with the next steps",
        PhenotypeSetUnknown => "Monarch has no term for an HP ID in this set and would rank without it; check each ID with \
            the next steps, or rank only the IDs Monarch knows",
        DiseaseHelp => "use: help search disease; help get disease", DiseaseTrials => "use: search trial --condition <text>; NCI requires an NCIt identifier",
        CellLineAllPaging => "all returns default first pages; use get cell-line <ID> <section> with --section-limit and --section-offset to page one section",
        CellLineDrugResponse => "PharmacoDB drug response is deferred until it publishes a data reuse grant",
        CellLineExpression => "gene cell-lines is deferred until an exact HPA cell identity join exists",
        DrugCellLines => "drug cell-lines is retired: cell-line screening is outside the cancer-care drug slice.",
        CvxUnavailable => "Vaccine identity lookup and sync are unavailable; search vaccine report summaries with `search adverse-event --source vaers`.",

        EmaSync => "renamed; use: biomcp sync ema", DdinterSync => "renamed; use: biomcp sync ddinter",

        WhoPqSync => "renamed; use: biomcp sync who-pq", DrugQuery => "renamed; use: search drug <TEXT> --source <SOURCE>",
        DrugMechanism => "--mechanism is retired: semantic mechanism expansion is not supported; select a drug identity and read targets.",
        DrugPartnerSearch => "--interactions is retired: use get drug <ID> interactions --source ddinter.",
        DrugRegion => "--region is retired: select an explicit --source.", DrugWhoRegion => "--region who is retired: use --source who-pq.",
        DrugProductType => "--product-type is retired: WHO prequalification is outside this question bank.",
        DrugUnsupportedFilters => "drug search filters --target, --type, --atc and --pharm-class are not yet supported; \
            select a drug identity to read source sections.",
        DrugTargetSearch => "drug search filter --target is not yet supported; \
            use get protein <ID> chembl to list ChEMBL mechanisms acting on a protein or set of proteins.",
        DrugName => "--name is retired: use search drug <TEXT> --source <SOURCE> and select a native identity.",
        DrugRaw => "--raw is retired: use get drug <SPL-SET-ID> label --source openfda-label --label-section <NATIVE-HEADING>.",
        DrugSafety => "safety is retired: use get drug <SPL-SET-ID> label --source openfda-label --label-section <NATIVE-HEADING>.",
        DrugShortage => "shortage is not yet supported in the cancer-care drug slice.", DrugAll => "all is not supported: select one named source section.",
        DrugMarketsSource => "markets takes a drug name and at most --source; drop error.option, as in: get drug <NAME> markets",
        DrugMarketsSourceUnknown => "markets reads one source per market: drugsfda (US), ema (EU) and who-pq (WHO prequalification); \
            give --source one of valid_values, or drop it to read every market",
        DrugInteractions => "renamed; use: get drug <ID> interactions --source ddinter --section-limit <N> --section-offset <N>",
        DrugTrials => "use: search trial --intervention <text>; no inferred aliases",
        TrialDocument => "use: trial document <NCT> <FILE> --save PATH; first list get trial <NCT> documents",
        Gene => "use: get gene <gene>", GeneSearch => "use: search gene <query>", Pathways => "use: get gene <gene> pathways",
        Trials => "use: search trial --gene <gene>", Articles => "use: search article --gene <gene>", Drugs => "use: search drug --target <gene>",
        Variant => "moved to the variant entity", LocusGroup => "use: --locus-group", AuthorHelp => "use: help author; help search author; help get author",
        AuthorDeferred => "topic ranking, coauthors and cross-provider merging are not supported; use: search author TEXT or search article",
        AuthorOrcidSearch => "ORCID name search is not supported; use: search author TEXT or search article", ArticleText => "use: search article <text>",
        ScoreBlends => "no score blends in 1.0; each source keeps its own order",
        ArticlePdf => "use: get article <id> pdf", Since => "use: --since", Until => "use: --until",
        CitationSort => "use: --sort citations", GeneOption => "use: --gene", DiseaseOption => "use: --disease", AuthorOption => "use: --author",
        Supplements => "use: supplements", Supplement => "use: article supplement <id> <file>",
        Fulltext => "use: fulltext", ArticlePart => "use: article text <id> --part <n>", SupplementFind => "use: article supplement <id> <file> --find <text>",
        Annotations => "use: get article <id> annotations", ArticleBatch => "use: get article <id>...",
        VariantArticles => "use: search article --variant <variant>", DiseaseArticles => "use: search article --disease <disease>",
        ProteinQuery => "use: search protein <TEXT>; the positional query stays unchanged",
        ProteinSpecies => "--all-species is dropped; protein access stays within human-health scope",
        ProteinSelector => "--disease and --existence are not yet supported because no harvested question needs these selectors",
        ProteinPage => "use: --pool and --offset from the returned continuation",
        ProteinUnreviewed => "--include-unreviewed is not yet supported because no unreviewed positive was captured",
        StudyList => "use: search study", StudyDownload => "use: sync cbioportal-studies for metadata; get study ID files for source file references; \
            whole-study analytical installs are retired",
        StudyMutationProfile => "the mutations section reads only a mutation profile of this study; choose \
            --molecular-profile from valid_values",
        StudyCalculate => "local calculations are dropped by the entity boundary ruling; use: get study ID and the source study page",
        StudyCharts => "charts are retired", StudyDirectory => "BIOMCP_STUDY_DIR is retired; use: sync cbioportal-studies for metadata",
        PathwayText => "use: search pathway <text>", PathwayClass => "--type is retired: the accepted pathway class is enforced and needs no filter.",
        PathwayKegg => "KEGG pathways are dropped; use a Reactome R-HSA-… or WikiPathways WP… ID.",
        PathwayEnrich => "Gene-set enrichment is dropped; an agent can call g:Profiler itself.",
        PathwayDrugs => "use: get pathway ID genes; reverse gene-to-drug search is not supported; select a drug identity \
            and request its explicit source sections.",
        PathwayArticles => "use: search article <text>; a matching title does not establish pathway article linkage.",
        PathwayTrials => "use: search trial --gene <gene>; pathway-name trial search is retired.", PathwayHelp => "use: help search pathway; help get pathway",
        DrugArticles => "use: search article --drug <drug>", Pathway => "moved to the pathway entity",
        Band => "use: --band", Dropped => "dropped in 1.0", Expression => "use: expression", Drug => "moved to the drug entity",
 Diagnostic => "moved to the diagnostic entity", PoolExpired => "pool expired; restart the search",
 PoolMismatch => "pool selectors do not match this search",
 // Published in biomcp.error/5 with "not yet supported", "deferred" or "unproven" wording that
 // contradicted usage.retired; each message below replaced the one its name starts with (1634).
 DrugTargetRemoved => "BioMCP 1.0 removed --target. Use get protein <ID> chembl to list drugs that act on a protein",
 DrugsRemoved => "BioMCP 1.0 removed gene drugs. Use get protein <ID> chembl to list drugs that act on a protein",
 DrugFiltersRemoved => "BioMCP 1.0 removed --type, --atc and --pharm-class. Use search drug <NAME> --source <SOURCE> \
 to find a drug by name",
 DrugShortageRemoved => "BioMCP 1.0 removed the shortage section. Run biomcp help get drug for the sections it has now",
 PgxSelectorRemoved => "BioMCP 1.0 removed --pgx-testing, --population and --lookup-key. Use --gene, and add --drug-id \
 on recommendations to pick one drug",
 PgxFrequenciesRemoved => "BioMCP 1.0 removed the frequencies section. Use get pgx --gene <SYMBOL> --source cpic for the \
 gene's CPIC record",
 ProteinSelectorRemoved => "BioMCP 1.0 removed --disease and --existence. Use search protein <TEXT>, or --gene <SYMBOL>",
 ProteinUnreviewedRemoved => "BioMCP 1.0 removed --include-unreviewed. Leave it out to search reviewed human proteins",
 AdverseVersionRemoved => "BioMCP 1.0 removed --version here. Leave it out to read the report",
 DiagnosticManufacturerRemoved => "BioMCP 1.0 removed --laboratory, and takes --manufacturer only in search diagnostic \
 with --source who-ivd, fda-pma, fda-510k or fda-device-recall",
 DiagnosticWhoTypeRemoved => "BioMCP 1.0 removed --type for WHO tests. Use search diagnostic --source who-ivd --marker TEXT",
 DiseaseOpenTargetsRemoved => "BioMCP 1.0 removed --source opentargets. Use get disease <CURIE> genes --source monarch",
 DiseasePhenotypeFilterRemoved => "BioMCP 1.0 removed --phenotype beside a disease name or ID. Use search disease \
 --phenotype <HP:ID> with no other search text",
 CellLineDrugResponseRemoved => "BioMCP 1.0 removed cell-line drug response. Use get cell-line <ID> chembl for the ChEMBL \
 record of a cell line",
 CellLineExpressionRemoved => "BioMCP 1.0 removed gene cell-lines. Use get gene <SYMBOL> expression for Human Protein Atlas \
 expression",
 VariantCgiRemoved => "BioMCP 1.0 removed the cgi section. Use get variant <ID> civic for cancer evidence",
 VariantCspecRemoved => "BioMCP 1.0 removed variant cspec. Use get variant <ID> erepo for ClinGen expert panel assertions",
 VariantStructureRemoved => "BioMCP 1.0 removed variant structure. Use get gene <SYMBOL> protein"
    }; as_str
}
