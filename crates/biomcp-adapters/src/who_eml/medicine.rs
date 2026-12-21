//! The native eEML medicine page and its ordered recommendation links.
use crate::{mapped::Problems, native_text::NativeText, raw::Field};
use biodata::Text;
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;
use std::collections::BTreeMap;

/// One eEML medicine page.
#[derive(Deserialize)]
pub(crate) struct Medicine {
    #[serde(rename = "@id")]
    pub(super) id: String,
    name: Option<Field<NativeText>>,
    /// The recommendations that list this medicine; every eEML medicine page carries it, so a
    /// page without it is a changed site, not a medicine with no listings.
    guideline: Field<Links>,
    /// The recommendations that name this medicine as a therapeutic alternative; required too.
    #[serde(rename = "equivalentFor")]
    equivalent_for: Field<Links>,
}
impl Reply for Medicine {
    fn check(&self) -> Result<(), BadReply> {
        for links in [&self.guideline, &self.equivalent_for] {
            numbers(links)?;
        }
        Ok(())
    }
}
/// The eEML serves a link list as an array, or as an object keyed by position.
#[derive(Deserialize)]
#[serde(untagged)]
enum Links {
    List(Vec<Field<Link>>),
    Keyed(BTreeMap<String, Field<Link>>),
}
#[derive(Deserialize)]
struct Link {
    #[serde(rename = "@id")]
    id: Option<Field<String>>,
}
/// The medicine's listings: each recommendation number, and whether the medicine is only the
/// listing's therapeutic alternative there.
pub(crate) struct Listed {
    pub(crate) name: Option<Text>,
    pub(crate) numbers: Vec<(u32, bool)>,
}
impl Medicine {
    /// Recommendations listing the medicine first, then those naming it as an alternative, each
    /// in number order; a link that is not a recommendation is a bad reply, as `check` says.
    pub(crate) fn map(self, cx: &mut Problems) -> Result<Listed, BadReply> {
        let name = cx.source_field("name", self.name);
        let listed = numbers(&self.guideline)?;
        let mut found: Vec<(u32, bool)> = listed.iter().map(|n| (*n, false)).collect();
        for number in numbers(&self.equivalent_for)? {
            if !listed.contains(&number) {
                found.push((number, true));
            }
        }
        Ok(Listed {
            name,
            numbers: found,
        })
    }
}
/// Every linked recommendation number, sorted once each; a bad reply when any link is not one.
fn numbers(links: &Field<Links>) -> Result<Vec<u32>, BadReply> {
    let links: Vec<&Field<Link>> = match links.as_ref().ok_or(BadReply)? {
        Links::List(links) => links.iter().collect(),
        Links::Keyed(links) => links.values().collect(),
    };
    let mut numbers = Vec::new();
    for link in links {
        let id = link
            .as_ref()
            .and_then(|link| link.id.as_ref())
            .and_then(Field::as_ref)
            .ok_or(BadReply)?;
        let number = id.strip_prefix("/recommendations/").ok_or(BadReply)?;
        numbers.push(number.parse::<u32>().map_err(|_| BadReply)?);
    }
    numbers.sort_unstable();
    numbers.dedup();
    Ok(numbers)
}
