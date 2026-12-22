//! Fixed query refusals kept separate from successful reply bodies.
/// Checked refusal without rejected caller input.
#[derive(Clone, Debug)]
pub enum UsageError {
    /// An observation exceeds its source bound.
    BiomarkerTooBroad,
    /// An organization observation exceeds its source bound.
    OrganizationTooBroad,
    /// The selected report surface is unavailable.
    UnsupportedAdverseEvent,
    /// A trial provider cannot apply the selected filter.
    UnsupportedTrialFilter {
        /// Explicit provider that refused the request.
        source: crate::Source,
        /// Checked trial filter.
        option: crate::TrialFilter,
    },
    /// NCI requires explicit disease identities.
    NciDiseaseError,
    /// An opaque query cannot enforce source terms.
    VariantQueryPolicyError,
    /// A refused PDF retains its native link.
    PdfSaveRefused(crate::PdfLink),
    /// A refused save retains its native URL.
    ArticleSaveRefused(crate::Text),
    /// A provider cannot apply the selected article filter.
    UnsupportedFilter {
        /// Explicit provider that refused the request.
        source: crate::Source,
        /// Checked article filter.
        option: crate::ArticleFilter,
    },
    /// A body position or selector is invalid; names the option at fault.
    TextPositionError(&'static str),
    /// ClinicalTrials.gov rejected a request carrying a registry continuation.
    TrialContinuationRejected,
    /// A retained registry continuation cannot establish its position and selectors.
    TrialContinuationUnavailable,
    /// A numeric body selector exceeds the available outline.
    ArticlePartRange {
        /// Checked article identity for outline discovery.
        input: crate::ArticleInput,
        /// Last available one-based body part; zero denotes an empty outline.
        last: u32,
    },
    /// Citation ordering exceeds its checked bound.
    TooManyPmids {
        /// Unique PMID count before enrichment.
        count: u64,
    },
    /// Generic checked arguments and fixed grammar guidance.
    Arguments(UsageArguments),
    /// Unknown gene-validity classification with each publisher's native vocabulary.
    DiseaseValidityClassification {
        /// Canonical source names and their accepted labels.
        by_source: std::collections::BTreeMap<String, Box<[crate::Text]>>,
    },
    /// An unrecognized source exclusion selector.
    SourceExclusion {
        /// The rejected selector when it names a registered component.
        value: Option<crate::Text>,
        /// The registered switches and terms groups.
        valid_values: Box<[crate::Text]>,
    },
    /// An invalid schema identity.
    Schema,
    /// An unknown command and its grammar-owned recovery.
    UnknownCommand {
        /// The unrecognized command word, when it is safe to name.
        word: Option<String>,
        /// Grammar-owned help command.
        next: crate::Step,
    },
    /// Fixed migration guidance and the replacement call for this request, when one checks.
    Retired(crate::ErrorMessage, Vec<crate::Step>),
    /// A transport cannot execute this command.
    McpUnavailable(crate::ErrorMessage),
    /// A hosted source key belongs in account settings.
    HostedKey(crate::Source),
    /// A complete MCP result exceeds its bound.
    McpResultTooBroad {
        /// Maximum complete serialized result size.
        cap: u64,
    },
    /// Native source selector vocabulary and recovery.
    SourceSelector {
        /// Explicit provider that refused the request.
        source: crate::Source,
        /// Fixed guidance for this selector.
        message: crate::ErrorMessage,
        /// Grammar-owned selector flag.
        option: Box<str>,
        /// Native selector vocabulary.
        valid_values: Box<[crate::Text]>,
        /// Native discovery commands.
        next: Vec<crate::Step>,
    },
    /// Chosen `--fields` names that a call's rows do not carry.
    FieldsUnknown {
        /// The source whose rows were checked, when the query fixes one.
        source: Option<crate::Source>,
        /// The rows' field names.
        valid_values: Box<[crate::Text]>,
        /// Chosen field names with no field to place them in; the next call leaves them out.
        unplaced: Box<[crate::Text]>,
        /// The refusal's text: `FieldsUnsaid` when `unplaced` leaves out a name it cannot repeat.
        message: crate::ErrorMessage,
        /// The same call with each name it can place in its field, or help.
        next: Vec<crate::Step>,
    },
    /// Label section names that no label of the selected source uses.
    LabelSectionUnknown {
        /// The selected source.
        source: crate::Source,
        /// The names as given, separated by commas.
        names: String,
        /// The plain label read, which lists the label's sections.
        next: Vec<crate::Step>,
    },
    /// Checked selectors differ from the retained pool.
    PoolMismatch {
        /// Checked restart command.
        restart: crate::Step,
    },
}

/// Parser or checked-constructor guidance without rejected caller values.
#[derive(Clone, Debug, Default)]
pub struct UsageArguments {
    /// Grammar-owned argument identity or a parser-owned unknown option spelling.
    pub argument: Option<Box<str>>,
    /// Constructor-owned refusal message.
    pub message: Option<crate::ErrorMessage>,
    /// Accepted vocabulary or schema-owned form for the checked argument.
    pub valid_values: Option<Box<[crate::Text]>>,
    /// Grammar-owned recovery steps.
    pub next: Vec<crate::Step>,
}
impl UsageError {
    /// Refuse arguments without retaining caller values.
    pub fn arguments() -> Self {
        Self::Arguments(UsageArguments::default())
    }
    /// Refuse a ClinicalTrials.gov offset deeper than the ID walk reaches, naming the way on.
    pub fn offset_too_deep() -> Self {
        let max = crate::TrialSearch::OFFSET_WALK_MAX;
        Self::Arguments(UsageArguments {
            argument: Some("--offset".into()),
            message: Some(crate::ErrorMessage::TrialOffsetDeep),
            valid_values: [format!("integer >= 0 <= {max}"), "--next-page".into()]
                .iter()
                .map(|value| crate::Text::new(value).ok())
                .collect::<Option<Box<[_]>>>(),
            next: Vec::new(),
        })
    }
    /// Refuse a character offset past the end of a text of `length` characters.
    pub fn offset_past_text(length: usize) -> Self {
        Self::Arguments(UsageArguments {
            argument: Some("--offset".into()),
            message: Some(crate::ErrorMessage::OffsetPastText),
            valid_values: crate::Text::new(&format!("integer >= 0 <= {length}"))
                .ok()
                .map(|bound| Box::from([bound])),
            next: Vec::new(),
        })
    }
    /// Name a grammar-owned argument.
    pub fn argument(argument: Box<str>) -> Self {
        Self::Arguments(UsageArguments {
            argument: Some(argument),
            ..Default::default()
        })
    }
    /// Preserve a fixed constructor refusal message.
    pub fn message(message: crate::ErrorMessage) -> Self {
        Self::Arguments(UsageArguments {
            message: Some(message),
            ..Default::default()
        })
    }
    /// Name an argument and its supported vocabulary.
    pub fn argument_values(argument: Box<str>, valid_values: Box<[crate::Text]>) -> Self {
        Self::Arguments(UsageArguments {
            argument: Some(argument),
            valid_values: Some(valid_values),
            ..Default::default()
        })
    }
}
