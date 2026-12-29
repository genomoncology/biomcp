//! Current FDA National Drug Code listings. MyChem's product descriptions
//! cannot stand in for the directory's structured active ingredients.
use crate::openfda::{Envelope, Item};
use biodata::Text;
use biomcp_fetch::{Arg, Endpoint, Freshness, Leg, RequestError, SourceSpec};
use biomcp_types::Source;
use serde::Deserialize;

/// The FDA directory shares openFDA's transport and quota.
pub static SPEC: SourceSpec = SourceSpec {
    source: Source::Ndc,
    base: "https://api.fda.gov/drug/ndc.json",
    terms: crate::mychem::decl::NDC_COMPONENT.terms,
    ..crate::drugsfda::SPEC
};

const PRODUCTS: Endpoint = SPEC.get("").fresh(Freshness::Days(1)).json_absence();

#[derive(Debug, Deserialize)]
struct Product {
    brand_name: Text,
    generic_name: Option<Text>,
    product_type: Option<Text>,
    dosage_form: Option<Text>,
    active_ingredients: Option<Vec<Ingredient>>,
}
impl Item for Product {}
#[derive(Debug, Deserialize)]
struct Ingredient {
    name: Text,
}

/// Handle on the FDA product rows relevant to one typed name. The
/// publisher fields stay in the decode rows until the lookup needs them.
#[derive(Debug, Default)]
pub struct Listing {
    exact: Vec<Product>,
    longer: Vec<Product>,
    /// The result window did not cover every row.
    pub truncated: bool,
}

impl Listing {
    /// Whether any product was filed under the exact input.
    pub fn matched(&self) -> bool {
        !self.exact.is_empty()
    }

    /// A vaccine description must stay intact, even if it includes commas.
    pub fn vaccine(&self) -> bool {
        self.exact.iter().any(|row| {
            row.product_type
                .as_ref()
                .is_some_and(|p| p.as_str() == "VACCINE")
        })
    }

    /// One description for display as a whole product.
    pub fn description(&self) -> Option<String> {
        self.exact
            .iter()
            .find_map(|row| row.generic_name.as_ref().map(Text::to_string))
    }

    /// With no exact product or several formulations, retain the line's
    /// alternatives. Empty rows never contradict a stated ingredient set.
    pub fn ingredient_sets(&self) -> Vec<Vec<String>> {
        let mut sets = sets_for_line(&self.exact);
        if !self.matched() || sets.len() > 1 {
            let alternatives = sets_for_line(&self.longer);
            if !self.matched() || alternatives.len() > 1 {
                sets.extend(alternatives);
            }
        }
        sets
    }
}

fn sets_for_line(rows: &[Product]) -> Vec<Vec<String>> {
    let mut sets = Vec::new();
    for row in rows {
        let kit = row
            .dosage_form
            .as_ref()
            .is_some_and(|form| form.as_str().eq_ignore_ascii_case("kit"));
        let mut names: Vec<_> = row
            .active_ingredients
            .iter()
            .flatten()
            .map(|item| item.name.as_str().to_lowercase())
            .filter(|name| name != "water" && (!kit || name != "isopropyl alcohol"))
            .collect();
        names.sort();
        names.dedup();
        if !names.is_empty() && !sets.contains(&names) {
            sets.push(names);
        }
    }
    sets
}

/// Read one window. A truncated set cannot establish agreement.
pub fn listing(leg: &Leg<'_>, input: &Text) -> Result<Listing, RequestError> {
    let selector = format!(
        "brand_name:{}",
        biomcp_types::openfda_phrase(input.as_str())
    );
    let page = crate::openfda::page::<Product>(
        Source::Ndc,
        leg,
        &PRODUCTS,
        &[("search", Arg::Text(&selector)), ("limit", Arg::Num(200))],
        0,
        200,
        &|_| Ok(()),
    )?;
    let mut listing = Listing::default();
    let Envelope::Page { meta, results } = page.value else {
        return Ok(listing);
    };
    listing.truncated = meta.results.skip != 0 || meta.results.total != results.len() as u64;
    let prefix = format!("{} ", input.as_str().to_lowercase());
    for row in results {
        if row.brand_name.as_str().eq_ignore_ascii_case(input.as_str()) {
            listing.exact.push(row);
        } else if row.brand_name.as_str().to_lowercase().starts_with(&prefix) {
            listing.longer.push(row);
        }
    }
    Ok(listing)
}
