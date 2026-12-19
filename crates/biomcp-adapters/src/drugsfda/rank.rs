//! Drugs@FDA name ranking: prefer product brand/ingredient matches over openFDA's own fields.
#[cfg(feature = "fetch")]
use super::map::Application;
#[cfg(feature = "fetch")]
use biomcp_types::DrugNameMatch;

#[cfg(feature = "fetch")]
/// Name rank that marks an approvals lookup matched through an ingredient form.
pub const SALT_OR_ESTER_RANK: u8 = 2;

#[cfg(feature = "fetch")]
fn ingredient_rank(ingredient: &str, name: &str, approvals: bool) -> Option<u8> {
    // The one salt list (1420) holds dihydrochloride, which FDA lists as a single trailing
    // form, e.g. on NDA209936.
    DrugNameMatch::generic_name(ingredient, name).then_some(
        if approvals && !DrugNameMatch::same_identity(ingredient, name) {
            SALT_OR_ESTER_RANK
        } else {
            1
        },
    )
}

#[cfg(feature = "fetch")]
impl Application {
    /// Exact native brand or ingredient match, preferring product fields over openFDA's own
    /// fields, original application first, then earliest approved submission.
    /// Returns `(name_tier, anda_flag, from_openfda, earliest_approval_date)`.
    pub fn name_rank(&self, name: &str) -> Option<(u8, u8, u8, Option<String>)> {
        self.rank_name(name, false)
    }

    /// Approvals also accept additional salt forms listed by Drugs@FDA and mark form matches.
    pub fn approval_name_rank(&self, name: &str) -> Option<(u8, u8, u8, Option<String>)> {
        self.rank_name(name, true)
    }

    fn product_rank(&self, name: &str, approvals: bool) -> Option<u8> {
        let brand = self.0.products.iter().any(|p| {
            p.brand_name.as_ref().is_some_and(|brand| {
                DrugNameMatch::same_identity(brand.as_str(), name)
                    && !p.active_ingredients.iter().any(|i| {
                        i.name.as_ref().is_some_and(|ingredient| {
                            DrugNameMatch::same_identity(brand.as_str(), ingredient.as_str())
                        })
                    })
            })
        });
        if brand {
            Some(0)
        } else {
            self.0
                .products
                .iter()
                .flat_map(|p| &p.active_ingredients)
                .filter_map(|i| i.name.as_ref())
                .filter_map(|i| ingredient_rank(i.as_str(), name, approvals))
                .min()
        }
    }

    fn openfda_rank(&self, name: &str, approvals: bool) -> Option<u8> {
        let openfda = self.0.openfda.as_ref()?;
        let exact_generic = openfda
            .generic_name
            .iter()
            .flatten()
            .any(|g| DrugNameMatch::same_identity(g.as_str(), name));
        let brand = !exact_generic
            && openfda
                .brand_name
                .iter()
                .flatten()
                .any(|b| DrugNameMatch::same_identity(b.as_str(), name));
        if brand {
            Some(0)
        } else {
            openfda
                .generic_name
                .iter()
                .flatten()
                .filter_map(|g| ingredient_rank(g.as_str(), name, approvals))
                .min()
        }
    }

    fn rank_name(&self, name: &str, approvals: bool) -> Option<(u8, u8, u8, Option<String>)> {
        let (rank, from_openfda) = match self.product_rank(name, approvals) {
            Some(rank) => (rank, 0),
            None => (self.openfda_rank(name, approvals)?, 1),
        };
        let first = self
            .0
            .submissions
            .iter()
            .filter(|s| {
                s.submission_status
                    .as_ref()
                    .is_some_and(|s| s.as_str() == "AP")
            })
            .filter_map(|s| {
                s.submission_status_date
                    .as_ref()?
                    .date()
                    .map(|d| d.to_string())
            })
            .min();
        Some((
            rank,
            u8::from(self.0.application_number.to_string().starts_with("ANDA")),
            from_openfda,
            first,
        ))
    }
}
