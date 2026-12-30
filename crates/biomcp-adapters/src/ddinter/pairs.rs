use super::NativeRow;
#[cfg(feature = "fetch")]
use std::collections::BTreeMap;
/// An original native row's location in one published partition.
#[derive(Debug)]
struct Provenance {
    /// Native partition code, independent of local file paths.
    part: Box<str>,
    /// One-based logical CSV row, including the header.
    row: u64,
}
#[cfg(feature = "fetch")]
/// A checked row and its original location in the complete replacement set.
pub(super) type PartRow = biomcp_fetch::SetRow<NativeRow>;
/// One native pair oriented to the selected source ID.
#[derive(Debug)]
pub(super) struct Pair {
    /// The first complete native pair row, without merged wording.
    native: NativeRow,
    /// Every original row location contributing this same source pair.
    provenance: Vec<Provenance>,
    reversed: bool,
}
impl Pair {
    /// A pair as one published row states it, in the row's own order, from the row's location.
    pub(super) fn published(native: NativeRow, part: &str, row: u64) -> Self {
        Self {
            native,
            provenance: vec![Provenance {
                part: part.into(),
                row,
            }],
            reversed: false,
        }
    }
    /// Another published row that states the same two drugs, kept as a further origin.
    pub(super) fn also(&mut self, part: &str, row: u64) {
        self.provenance.push(Provenance {
            part: part.into(),
            row,
        });
    }
    /// The two drug IDs the pair names, in either order.
    pub(super) fn drugs(&self) -> [&str; 2] {
        [self.native.id_a(), self.native.id_b()]
    }
    /// Map the complete native pair with primary and distinct further source origins. DDInter
    /// states no version, so each origin's attribution has none; the digest BioMCP computes for
    /// the files is the page's `content_revision`, never a claim's version.
    pub(super) fn claim(
        &self,
    ) -> Result<crate::Mapped<biodata::DrugInteractionClaim>, biodata::Error> {
        let anchor_id = self.anchor_id();
        let mut origins = self.provenance.iter().map(attribution);
        let primary = origins.next().ok_or(biodata::Error::TextEmpty)??;
        let additional = origins.collect::<Result<Vec<_>, _>>()?;
        let problems = self.native.problems(primary.record.clone());
        let value = biodata::DrugInteractionClaim::new(
            super::identity::identity(anchor_id, self.anchor_name())?,
            super::identity::identity(self.partner_id(), self.partner_name())?,
            self.native.level().cloned(),
            primary,
            additional.into_boxed_slice(),
        )?;
        Ok(crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems,
        })
    }
    fn anchor_id(&self) -> &str {
        if self.reversed {
            self.native.id_b()
        } else {
            self.native.id_a()
        }
    }
    /// Exact native partner ID, without a name join.
    pub(super) fn partner_id(&self) -> &str {
        if self.reversed {
            self.native.id_a()
        } else {
            self.native.id_b()
        }
    }
    #[cfg(feature = "fetch")]
    /// Native level from the retained row.
    pub(super) fn level(&self) -> Option<&biodata::Text> {
        self.native.level()
    }
    /// Native partner display name from the retained row.
    fn partner_name(&self) -> Option<&str> {
        if self.reversed {
            self.native.name_a()
        } else {
            self.native.name_b()
        }
    }
    /// Native anchor name from the retained row.
    fn anchor_name(&self) -> Option<&str> {
        if self.reversed {
            self.native.name_b()
        } else {
            self.native.name_a()
        }
    }
}
#[cfg(feature = "fetch")]
/// Select exact source partners in partition/row order, retaining every duplicate origin.
pub(super) fn partners(mut rows: Vec<PartRow>, anchor: &str) -> Vec<Pair> {
    rows.sort_by(|a, b| (&a.part, a.row).cmp(&(&b.part, b.row)));
    let mut pairs = BTreeMap::<String, Pair>::new();
    let mut order = Vec::new();
    for row in rows {
        let reversed = row.value.id_b() == anchor;
        if row.value.id_a() != anchor && !reversed {
            continue;
        }
        let partner = if reversed {
            row.value.id_a()
        } else {
            row.value.id_b()
        };
        let origin = Provenance {
            part: row.part,
            row: row.row,
        };
        if let Some(pair) = pairs.get_mut(partner) {
            pair.provenance.push(origin);
        } else {
            order.push(partner.to_owned());
            pairs.insert(
                partner.to_owned(),
                Pair {
                    native: row.value,
                    provenance: vec![origin],
                    reversed,
                },
            );
        }
    }
    order
        .into_iter()
        .filter_map(|id| pairs.remove(&id))
        .collect()
}

#[cfg(feature = "fetch")]
/// Pairs per native level, most severe first, then other levels by name, then pairs with none.
pub(super) fn level_counts(pairs: &[Pair]) -> Box<[biomcp_types::DrugLevelCount]> {
    let mut counts = BTreeMap::<(u8, Option<&str>), (Option<&biodata::Text>, u64)>::new();
    for pair in pairs {
        let level = pair.level();
        let name = level.map(biodata::Text::as_str);
        let rank = level_rank(name);
        counts.entry((rank, name)).or_insert((level, 0)).1 += 1;
    }
    counts
        .into_values()
        .map(|(level, count)| biomcp_types::DrugLevelCount {
            level: {
                let mut record = biodata::DrugInteractionLevel::default();
                record.level = level.cloned();
                record
            },
            count,
        })
        .collect()
}

fn attribution(origin: &Provenance) -> Result<biodata::Attribution, biodata::Error> {
    use biodata::Text;
    let path = super::parts::PART_PATHS
        .iter()
        .find(|(name, _)| *name == origin.part.as_ref())
        .map(|(_, path)| *path)
        .ok_or(biodata::Error::TextEmpty)?;
    let filename = path.rsplit('/').next().ok_or(biodata::Error::TextEmpty)?;
    Ok({
        let mut record = biodata::Attribution::new(Text::new("ddinter")?);
        record.record = Some(Text::new(&format!("{filename}:{}", origin.row))?);
        record.url = Some(Text::new(&format!("https://ddinter.scbdd.com{path}"))?);
        record
    })
}

#[cfg(feature = "fetch")]
fn level_rank(name: Option<&str>) -> u8 {
    match name {
        Some("Major") => 0,
        Some("Moderate") => 1,
        Some("Minor") => 2,
        Some(_) => 3,
        None => 4,
    }
}

/// Route labels in the local name index.
#[cfg(feature = "fetch")]
pub fn is_route(title: &str) -> bool {
    title.split_once(" (").is_some_and(|(_, form)| {
        matches!(
            form.trim_end_matches(')'),
            "topical" | "ophthalmic" | "nasal" | "otic" | "topical ophthalmic"
        )
    })
}

#[cfg(feature = "fetch")]
fn family(name: &str) -> &str {
    name.split_once(" (").map_or(name, |(base, _)| base)
}

#[cfg(feature = "fetch")]
fn accepts(selected: &biomcp_types::DrugHeader, typed: &str, id: &str, name: Option<&str>) -> bool {
    let key = selected.id.to_string();
    if key == id {
        return true;
    }
    let (Some(shown), Some(candidate)) = (&selected.name, name) else {
        return false;
    };
    let shown = shown.as_str();
    let explicit = typed.eq_ignore_ascii_case(&key)
        || (shown.contains(" (") && typed.eq_ignore_ascii_case(shown));
    !explicit
        && !is_route(shown)
        && !is_route(candidate)
        && family(shown).eq_ignore_ascii_case(family(candidate))
}

/// Compare exact pairs in the local index before paging. A row may name
/// a different formulation on either or both sides, in either CSV order.
#[cfg(feature = "fetch")]
pub fn higher_forms(
    leg: &biomcp_fetch::Leg<'_>,
    body: &biomcp_types::DrugInteractions,
    input: &str,
    partner: &str,
) -> Result<Vec<biodata::DrugInteractionClaim>, biomcp_fetch::RequestError> {
    use biomcp_fetch::{CacheError, Find};
    let left = &body.identity;
    let Some(name) = &left.name else {
        return Ok(Vec::new());
    };
    let mut forms = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for right in &body.partners {
        let Some(other) = &right.name else {
            continue;
        };
        // The index holds both titles together. Check the complete names
        // below, since a word match alone cannot establish identity.
        let terms = format!("{} {}", family(name.as_str()), family(other.as_str()));
        let (mut rows, _) = leg.stored_set_rows(&super::bundle::PAIRS, Find::Words(&terms))?;
        rows.sort_by(|a, b| (&a.part, a.row).cmp(&(&b.part, b.row)));
        let mut current = level_rank(None);
        let mut candidates = Vec::new();
        for row in rows {
            let mut pair = Pair::published(row.value, &row.part, row.row);
            let matches = |p: &Pair| {
                accepts(left, input, p.anchor_id(), p.anchor_name())
                    && accepts(right, partner, p.partner_id(), p.partner_name())
            };
            if !matches(&pair) {
                pair.reversed = true;
                if !matches(&pair) {
                    continue;
                }
            }
            let (a, b) = (pair.anchor_id(), pair.partner_id());
            if a == left.id.to_string() && b == right.id.to_string() {
                current = level_rank(pair.level().map(biodata::Text::as_str));
            } else if seen.insert((a.to_owned(), b.to_owned())) {
                candidates.push(pair);
            }
        }
        for pair in candidates {
            let rank = level_rank(pair.level().map(biodata::Text::as_str));
            if rank < current {
                forms.push(pair.claim().map_err(|_| CacheError::Limit)?.value);
            }
        }
    }
    forms.sort_by_key(|pair| level_rank(pair.level().map(biodata::Text::as_str)));
    Ok(forms)
}
