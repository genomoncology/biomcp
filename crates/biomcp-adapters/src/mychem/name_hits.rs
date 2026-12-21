//! Reviewed evidence for the rank and identity of native name matches.
use super::raw::Component;
use biodata::DrugId;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{DrugHeader, DrugNameMatch};

/// Search the same source with the native name and identity fields needed for resolution.
pub fn search_names(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<crate::Mapped<NameHits>, RequestError> {
    let fields = format!(
        "{},chembl.molecule_chembl_id,unii.unii",
        super::NAME_READ_FIELDS
    );
    let reply = super::search_reply(leg, query, limit, offset, &fields)?;
    let received = reply.hits.len() as u32;
    let total = reply.total;
    let score_bounds = reply.score_bounds();
    let mut matches = Vec::new();
    let mut listed = Vec::new();
    let mut listers = Vec::new();
    let page = super::map::page(
        reply,
        leg,
        query,
        super::names::matching,
        |header, rows, products, score, problems| {
            if header.matched_name.is_some() {
                let mut evidence = NameEvidence::new(&header.id, rows, query, score, problems);
                evidence.products = products.to_vec();
                matches.push(NameHit {
                    header: header.clone(),
                    evidence,
                });
            } else {
                let sold: Vec<_> = products
                    .iter()
                    .filter(|(brand, _)| sold_under(brand, query))
                    .cloned()
                    .collect();
                if !sold.is_empty() {
                    listers.extend(header.name.as_ref().map(ToString::to_string));
                }
                listed.extend(sold);
            }
        },
    )
    .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Mychem, None))?;
    Ok(crate::Mapped {
        value: NameHits {
            matches,
            sold: Sold { listed, listers },
            received,
            total,
            score_bounds,
        },
        problems: page.problems,
        refusals: page.refusals,
    })
}

/// Product rows of hits that state no name match, private to this adapter.
#[derive(Debug, Default)]
struct Sold {
    /// Product rows whose brand is the asked name or the asked name with words after it. MyChem
    /// files a combination product's rows under each ingredient's record, where they never match
    /// that one ingredient's names, so a brand such as Excedrin Migraine is stated only there
    /// (1428).
    listed: Vec<(String, String)>,
    /// The own names of the records `listed` rows were read from, as hydrocodone's and
    /// acetaminophen's for Norco, whose rows abbreviate one of them (1431 review).
    listers: Vec<String>,
}
/// A native name search page with its score order checked before row filtering.
#[derive(Debug)]
pub struct NameHits {
    /// Exact or source-stated name matches.
    pub matches: Vec<NameHit>,
    /// Product rows listed on hits that state no name match, read through `take_listed`.
    sold: Sold,
    /// Number of hits before row filtering.
    pub received: u32,
    /// Total reported by MyChem.
    pub total: u64,
    /// First and last scores, present only if all native hits had descending scores.
    pub score_bounds: Option<(f64, f64)>,
}

/// A name match with the information needed to compare and verify its identity.
#[derive(Debug)]
pub struct NameHit {
    /// Source-stated name and native record key.
    pub header: DrugHeader,
    evidence: NameEvidence,
}

impl NameHit {
    /// True when the hit has a drug record of its own.
    pub fn drug(&self) -> bool {
        self.evidence.drug
    }

    /// The single ingredient a product-only hit names, which has a drug record of its own.
    pub fn product_ingredient(&self) -> Option<&str> {
        self.evidence.ingredient.as_deref()
    }

    /// Each product row's brand and ingredient names, such as ("SYMBICORT", "Budesonide and
    /// Formoterol Fumarate Dihydrate"), so a brand's ingredients can be read from its rows.
    pub fn products(&self) -> &[(String, String)] {
        &self.evidence.products
    }

    /// True when the record's own main name is the asked name, not only a synonym or salt form.
    pub fn named(&self) -> bool {
        self.evidence.named
    }

    /// Whether both hits are InChIKey records of one molecule, differing at most in stereo or
    /// charge, as the racemic noradrenaline record and L-norepinephrine are.
    pub fn same_molecule(&self, other: &Self) -> bool {
        let skeleton = |hit: &Self| {
            let id = hit.evidence.inchikey.as_ref()?.to_string();
            super::names::inchikey_skeleton(&id).map(str::to_owned)
        };
        skeleton(self)
            .zip(skeleton(other))
            .is_some_and(|(left, right)| left == right)
    }

    /// MyChem's score for this hit.
    pub fn score(&self) -> Option<f64> {
        self.evidence.score
    }

    /// How many drug identifiers the record carries: its InChIKey, ChEMBL and UNII IDs. A thin
    /// record, such as a Guide to Pharmacology entry for an antibody, carries few (1420).
    pub fn identifiers(&self) -> usize {
        usize::from(self.evidence.inchikey.is_some())
            + self.evidence.chembl.len()
            + self.evidence.unii.len()
    }

    /// Whether both hits carry the same native ID or a shared drug identifier.
    pub fn shares_id(&self, other: &Self) -> bool {
        self.header.id == other.header.id
            || self
                .id_pairs(other)
                .any(|(left, right)| left.iter().any(|id| right.contains(id)))
    }

    /// Whether the source gives both hits the same displayed drug name.
    pub fn same_name(&self, other: &Self) -> bool {
        self.header
            .name
            .as_ref()
            .zip(other.header.name.as_ref())
            .is_some_and(|(left, right)| {
                DrugNameMatch::same_identity(left.as_str(), right.as_str())
            })
    }

    /// Whether the hits disagree in a namespace they both supply.
    pub fn conflicting_id(&self, other: &Self) -> bool {
        self.id_pairs(other).any(|(left, right)| {
            !left.is_empty() && !right.is_empty() && !left.iter().any(|id| right.contains(id))
        })
    }

    fn id_pairs<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = (&'a [DrugId], &'a [DrugId])> {
        let left = &self.evidence;
        let right = &other.evidence;
        [
            (left.inchikey.as_slice(), right.inchikey.as_slice()),
            (left.chembl.as_slice(), right.chembl.as_slice()),
            (left.unii.as_slice(), right.unii.as_slice()),
        ]
        .into_iter()
    }
}

#[derive(Debug)]
struct NameEvidence {
    drug: bool,
    ingredient: Option<String>,
    products: Vec<(String, String)>,
    named: bool,
    score: Option<f64>,
    inchikey: Option<DrugId>,
    chembl: Vec<DrugId>,
    unii: Vec<DrugId>,
}

impl NameEvidence {
    fn new(
        id: &DrugId,
        rows: &[(&str, Component)],
        query: &str,
        score: Option<f64>,
        problems: &mut crate::mapped::Problems,
    ) -> Self {
        let mut identifiers = |name, field: fn(&Component) -> Option<&String>| {
            rows.iter()
                .filter_map(|(_, component)| {
                    problems.optional(name, field(component).map(|id| id.parse()))
                })
                .collect()
        };
        Self {
            drug: super::names::has_drug_rows(rows),
            ingredient: super::names::product_ingredient(rows),
            products: Vec::new(),
            named: named(rows, query),
            score,
            inchikey: super::names::inchikey_skeleton(&id.to_string()).map(|_| id.clone()),
            chembl: identifiers("chembl.molecule_chembl_id", |row| {
                row.molecule_chembl_id.as_ref()
            }),
            unii: identifiers("unii.unii", |row| row.unii.as_ref()),
        }
    }
}

/// Whether the record's own main name is the asked name, not only a synonym or a salt form of it.
fn named(rows: &[(&str, Component)], query: &str) -> bool {
    super::names::preferred(rows)
        .iter()
        .flat_map(|name| super::kinds::split(name))
        .any(|name| DrugNameMatch::same_identity(name, query))
}

/// Whether a product row's brand is the asked name, or the asked name with words after it.
pub(super) fn sold_under(brand: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    DrugNameMatch::same_identity(brand, &query)
        || brand
            .to_lowercase()
            .strip_prefix(&query)
            .is_some_and(|rest| rest.starts_with(' '))
}

/// Each product row's brand and ingredient names, when it states both.
pub(super) fn product_labels(rows: &[(&str, Component)]) -> Vec<(String, String)> {
    rows.iter()
        .filter(|(component, _)| super::names::product(component))
        .filter_map(|(_, c)| c.proprietaryname.clone().zip(c.nonproprietaryname.clone()))
        .collect()
}

impl NameHits {
    /// Take the product rows listed on hits that state no name match (brand, ingredient pairs)
    /// and the own names of the records they were read from, leaving both empty.
    pub fn take_listed(&mut self) -> (Vec<(String, String)>, Vec<String>) {
        let sold = std::mem::take(&mut self.sold);
        (sold.listed, sold.listers)
    }
}
