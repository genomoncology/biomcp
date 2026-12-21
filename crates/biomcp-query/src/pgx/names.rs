//! A drug's other names for PGx search. CPIC and ClinPGx each list a drug under one name, so a
//! brand, a synonym or a salt form, such as Plavix, Coumadin or paracetamol, finds nothing as
//! typed (1412). The names come from the lookup trial and article search use, each salt form's
//! molecule name first, and CPIC's drug list is asked for all of them in one request, so neither
//! list order nor which source supplied the names decides whether the drug is found.
use crate::drug::search_names;
use crate::{Ctx, Outcome, status};
use biodata::{PgxAnnotationHeader, Text};
use biomcp_adapters::{Mapped, clinpgx, cpic};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{PgxSearch, ReplyData, SearchName, Source, SourceNotice};

/// One ClinPGx clinical annotation read.
pub(super) type Annotations = Result<Mapped<Vec<PgxAnnotationHeader>>, RequestError>;

/// Most other names sent to ClinPGx, one request each, when CPIC does not list the drug.
const CLINPGX_NAMES: usize = 4;

/// What the name lookup and CPIC's drug list settled about a typed drug name.
pub(super) struct Widened {
    /// The drug's other names, salt forms' molecule names first; never the typed name.
    pub names: Vec<SearchName>,
    /// The name lookup did not finish, or found nothing with MyChem off, so names may be missing.
    pub unfinished: bool,
    /// The one CPIC drug the names found, when it is not the typed name.
    pub cpic: Option<cpic::CpicDrug>,
    /// Several CPIC drugs matched the names, so none was chosen.
    pub several: Vec<Box<str>>,
    /// CPIC's drug list could not be read.
    pub error: Option<RequestError>,
    /// The lookups' source rows and problems.
    pub lookups: Outcome,
}

/// Look up the drug's other names under the lookup share, then ask CPIC's drug list for them on
/// `leg` when CPIC is on.
pub(super) fn widen<'a>(
    cx: &Ctx<'a>,
    mut deadline: Deadline<'a>,
    drug: &Text,
    leg: Option<&Leg<'_>>,
) -> Widened {
    let mut lookups = status::empty(ReplyData::PoolError { mismatch: false });
    let resolved = search_names::bounded(cx, &mut deadline, |lookup| {
        search_names::resolve(
            cx,
            drug,
            &mut lookups,
            lookup,
            (search_names::any, search_names::Corpus::Pubmed),
            search_names::Molecules::ReadByCaller,
        )
    });
    let mut seen = std::collections::BTreeSet::from([drug.as_str().to_lowercase()]);
    let molecules: Vec<Text> = std::iter::once(drug)
        .chain(resolved.names.iter().map(SearchName::text))
        .filter_map(|name| search_names::salt_base(name.as_str()))
        .filter_map(|base| Text::new(base).ok())
        .collect();
    let names: Vec<SearchName> = search_names::stated(molecules)
        .into_iter()
        .chain(resolved.names.iter().cloned())
        .filter(|name| seen.insert(name.as_str().to_lowercase()))
        .collect();
    let mut widened = Widened {
        // With MyChem off, a name the label source does not hold finds no other names at all.
        unfinished: resolved.failed || (names.is_empty() && cx.fetch.disabled(Source::Mychem)),
        cpic: None,
        several: Vec::new(),
        error: None,
        lookups,
        names,
    };
    let Some(leg) = leg.filter(|_| !widened.names.is_empty()) else {
        return widened;
    };
    let asked: Vec<&str> = widened.names.iter().map(SearchName::as_str).collect();
    match cpic::drugs_named(leg, &asked) {
        Ok(mut rows) => {
            rows.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
            match rows.len() {
                0 => {}
                1 => {
                    widened.cpic = rows
                        .pop()
                        .filter(|row| !row.name.eq_ignore_ascii_case(drug.as_str()));
                }
                _ => widened.several = rows.into_iter().map(|row| row.name).collect(),
            }
        }
        Err(error) => widened.error = Some(error),
    }
    widened
}

impl Widened {
    /// The CPIC name to read pairs under: CPIC's own spelling of one of the resolver's names.
    #[expect(
        clippy::disallowed_methods,
        reason = "CPIC's spelling of a name the drug resolver stated (1420)"
    )]
    pub(super) fn cpic_name(&self) -> Option<SearchName> {
        self.cpic
            .as_ref()
            .and_then(|row| Text::new(&row.name).ok())
            .map(SearchName::stated)
    }

    /// The question stays open: the lookup or CPIC's list did not finish, or the names matched
    /// several CPIC drugs.
    pub(super) fn unsettled(&self) -> bool {
        self.unfinished || self.error.is_some() || !self.several.is_empty()
    }

    /// Say on source row `index` which names were tried and found nothing, and mark the reply
    /// partial when the question stays open.
    pub(super) fn none_found(
        &self,
        out: &mut Outcome,
        index: usize,
        source: Source,
        drug: &Text,
        found: &str,
    ) {
        if self.names.is_empty() && !self.unsettled() {
            return;
        }
        let mut message = format!(
            "{found} under \"{drug}\" or the drug's other names tried, listed here; CPIC's drug \
             list was asked for all of them."
        );
        if !self.several.is_empty() {
            message.push_str(&format!(
                " The names match several CPIC drugs ({}), so none was chosen.",
                self.several.join(", ")
            ));
        }
        if self.unfinished {
            message.push_str(
                " The name lookup did not finish or was switched off, so names may be missing.",
            );
        }
        if self.error.is_some() {
            message
                .push_str(" CPIC's drug list could not be read, so a listed name may be missed.");
        }
        let names = std::iter::once(drug.clone())
            .chain(self.names.iter().map(|name| name.text().clone()))
            .collect::<Vec<_>>();
        let Some(row) = out.sources.get_mut(index) else {
            return;
        };
        row.notices.push(SourceNotice::DrugNameSearch {
            input: drug.clone(),
            names: names.into(),
            message: message.into(),
        });
        let notice = row.notices.len() - 1;
        if self.unsettled() {
            search_names::unfinished(out, source, index, notice);
        }
    }

    /// Ask ClinPGx by the accession CPIC records under the drug's other name, or else by the
    /// drug's first other names in turn; the reply and the name that answered, when one did.
    #[expect(
        clippy::disallowed_methods,
        reason = "ClinPGx's lower-case spelling of names the drug resolver stated (1420)"
    )]
    pub(super) fn clinpgx(
        &self,
        leg: &Leg<'_>,
        query: &PgxSearch,
    ) -> Option<(Annotations, Box<str>)> {
        let answered = |reply: &Annotations| !matches!(reply, Ok(rows) if rows.value.is_empty());
        if let Some(row) = &self.cpic
            && let Some(accession) = &row.clinpgxid
        {
            let by_accession = search_names::typed_search(query.clone());
            let reply = clinpgx::search(leg, &by_accession, Some(accession));
            return answered(&reply).then(|| (reply, row.name.clone()));
        }
        if !self.several.is_empty() {
            return None;
        }
        // ClinPGx matches names case-sensitively and lists drugs in lower case.
        let mut seen = std::collections::BTreeSet::new();
        let names = self
            .names
            .iter()
            .filter_map(|name| Text::new(&name.as_str().to_lowercase()).ok())
            .map(SearchName::stated)
            .filter(|name| seen.insert(name.as_str().to_owned()))
            .filter(|name| {
                query
                    .drug()
                    .is_none_or(|drug| drug.as_str() != name.as_str())
            })
            .take(CLINPGX_NAMES);
        for name in names {
            let reply = clinpgx::search(leg, &query.with_drug(&name), None);
            if answered(&reply) {
                return Some((reply, name.as_str().into()));
            }
        }
        None
    }
}

/// When the typed name finds no ClinPGx annotation, look up the drug's other names and ask
/// again; the lookup and the name that answered, when one did.
pub(super) fn clinpgx_widen<'a>(
    cx: &Ctx<'a>,
    deadline: Deadline<'a>,
    (query, chemical): (&PgxSearch, bool),
    (cpic_leg, leg): (Option<&Leg<'_>>, &Leg<'_>),
    reply: &mut Annotations,
) -> Option<(Widened, Option<Box<str>>)> {
    let drug = query.drug()?;
    if chemical || query.variant().is_some() || !matches!(reply, Ok(rows) if rows.value.is_empty())
    {
        return None;
    }
    let found = widen(cx, deadline, drug, cpic_leg);
    let mut answered_as = None;
    if let Some((other, name)) = found.clinpgx(leg, query) {
        answered_as = other.is_ok().then_some(name);
        *reply = other;
    }
    Some((found, answered_as))
}

impl Widened {
    /// Put the lookups' rows first and say on the ClinPGx row, the last, which name answered or
    /// which names were tried.
    pub(super) fn disclose_clinpgx(
        mut self,
        out: &mut Outcome,
        drug: &Text,
        (answered_as, empty): (Option<&str>, bool),
    ) {
        out.sources
            .splice(0..0, std::mem::take(&mut self.lookups.sources));
        status::append(
            &mut out.problems,
            std::mem::take(&mut self.lookups.problems),
        );
        let at = out.sources.len() - 1;
        if let Some(name) = answered_as {
            if let Some(row) = out.sources.get_mut(at) {
                row.guide(format!(
                    "ClinPGx lists no annotation under \"{drug}\"; the drug's other name \
                     \"{name}\" finds these."
                ));
            }
        } else if empty {
            self.none_found(
                out,
                at,
                Source::ClinPgx,
                drug,
                "ClinPGx lists no annotation",
            );
        }
    }
}
