//! Preserve independent native FDA products and application submission facts.
use super::raw::{Application as RawApplication, Product, Submission};
use biodata::{DrugIdentity, DrugIdentityLevel, PartialDate};
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugFdaCandidate, DrugFdaLatestSubmission, DrugFdaOriginalApproval, DrugHeader, DrugSource,
};
#[cfg(feature = "fetch")]
use biomcp_types::{DrugFdaProduct, DrugFdaSubmission, DrugNameMatch};
/// One application's approval facts as BioData records: its identity, its products, its newest
/// submission and its original approval, as an approvals row shows them, then every submission
/// with the documents it lists, in openFDA's order.
pub type Approval = (
    DrugIdentity,
    Box<[biodata::DrugFdaProduct]>,
    Option<DrugFdaLatestSubmission>,
    Option<DrugFdaOriginalApproval>,
    Box<[super::parts::SubmissionRecord]>,
);
impl RawApplication {
    /// An application endpoint establishes application identity, without choosing a brand.
    pub(super) fn header(&self) -> DrugHeader {
        DrugHeader::new(
            DrugSource::Drugsfda,
            self.application_number.clone(),
            DrugIdentityLevel::FdaApplication,
        )
    }
    /// The application's approval facts as BioData records.
    pub(super) fn approval(&self) -> Result<Approval, BadReply> {
        let submissions = self
            .submissions
            .iter()
            .map(|s| s.record(self))
            .collect::<Result<_, _>>()?;
        let row = self.candidate();
        Ok((
            row.identity.identity,
            row.application.products,
            row.application.latest_submission,
            row.application.original_approval,
            submissions,
        ))
    }
    /// Expose an application name only when all native products share exact brand wording.
    pub(super) fn candidate(&self) -> DrugFdaCandidate {
        let identity = self.header();
        let name = self
            .products
            .first()
            .filter(|first| {
                self.products
                    .iter()
                    .all(|p| p.brand_name == first.brand_name)
            })
            .and_then(|product| product.brand_name.clone());
        DrugFdaCandidate {
            id: identity.id.clone(),
            identity,
            application: {
                let mut converted = biodata::DrugFdaApplication::default();
                converted.name = name;
                converted.products = self.products.iter().map(Product::mapped).collect();
                converted.latest_submission =
                    self.newest_first().into_iter().next().and_then(|s| {
                        Some({
                            let mut record = DrugFdaLatestSubmission::new(
                                s.submission_status_date.as_ref()?.date()?.into(),
                                s.submission_number.clone(),
                            );
                            record.submission_type = s.submission_type.clone();
                            record.status = s.submission_status.clone();
                            record.submission_class_code = s.submission_class_code.clone();
                            record
                        })
                    });
                converted.original_approval = self.original_approval();
                converted
            },
            original_submission: None,
        }
    }
    /// The earliest dated ORIG submission with status AP, lowest submission number on a tie.
    fn original(&self) -> Option<(PartialDate, &Submission)> {
        self.submissions
            .iter()
            .filter(|s| {
                s.submission_type
                    .as_ref()
                    .is_some_and(|t| t.as_str() == "ORIG")
                    && s.submission_status
                        .as_ref()
                        .is_some_and(|t| t.as_str() == "AP")
            })
            .filter_map(|s| Some((s.submission_status_date.as_ref()?.date()?, s)))
            .min_by(|(a, x), (b, y)| {
                a.to_string().cmp(&b.to_string()).then_with(|| {
                    submission_number_key(x.submission_number.as_str())
                        .cmp(&submission_number_key(y.submission_number.as_str()))
                })
            })
    }
    /// Whether FDA classes the original submission as Type 1, alone or combined ("TYPE 1/4").
    #[cfg(feature = "fetch")]
    pub(super) fn new_molecular(&self) -> bool {
        self.original()
            .and_then(|(_, s)| s.submission_class_code.as_ref())
            .and_then(|code| code.as_str().strip_prefix("TYPE "))
            .is_some_and(|types| types.split('/').any(|kind| kind.trim() == "1"))
    }
    /// The original approval's date and submission number.
    pub(super) fn original_approval(&self) -> Option<DrugFdaOriginalApproval> {
        self.original()
            .map(|(date, s)| DrugFdaOriginalApproval::new(date.into(), s.submission_number.clone()))
    }
    /// Submissions by newest status date, then descending submission number; undated rows last.
    fn newest_first(&self) -> Vec<&Submission> {
        let mut rows: Vec<_> = self.submissions.iter().collect();
        let date_key = |s: &Submission| {
            s.submission_status_date
                .as_ref()
                .and_then(biodata::PublisherDate::date)
                .map(|d| (d.year(), d.month(), d.day()))
        };
        rows.sort_by(|a, b| {
            date_key(b).cmp(&date_key(a)).then_with(|| {
                submission_number_key(b.submission_number.as_str())
                    .cmp(&submission_number_key(a.submission_number.as_str()))
            })
        });
        rows
    }
}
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

/// Accepted application facts with native wire fields private to the adapter.
#[cfg(feature = "fetch")]
#[derive(Debug, serde::Deserialize)]
#[serde(transparent)]
pub struct Application(pub(super) super::raw::Application);
#[cfg(feature = "fetch")]
impl Application {
    /// Exact native brand or ingredient match, original application first, then earliest approved submission.
    pub fn name_rank(&self, name: &str) -> Option<(u8, u8, Option<String>)> {
        self.rank_name(name, false)
    }
    /// Approvals also accept additional salt forms listed by Drugs@FDA and mark form matches.
    pub fn approval_name_rank(&self, name: &str) -> Option<(u8, u8, Option<String>)> {
        self.rank_name(name, true)
    }
    fn rank_name(&self, name: &str, approvals: bool) -> Option<(u8, u8, Option<String>)> {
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
        let rank = if brand {
            0
        } else {
            self.0
                .products
                .iter()
                .flat_map(|p| &p.active_ingredients)
                .filter_map(|i| i.name.as_ref())
                .filter_map(|i| ingredient_rank(i.as_str(), name, approvals))
                .min()?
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
            first,
        ))
    }
    /// Native sponsor name.
    pub fn sponsor(&self) -> Option<&biodata::Text> {
        self.0.sponsor_name.as_ref()
    }
    /// Actual refused native child records.
    pub fn refusals(&self) -> crate::Refusal {
        self.0.refusals
    }
    /// Application-owned identity, without selecting a product.
    pub fn header(&self) -> biomcp_types::DrugHeader {
        self.0.header()
    }
    /// Map the independently listed native products.
    pub fn candidate(&self) -> DrugFdaCandidate {
        self.0.candidate()
    }
    /// Map the application with the submission its original approval names, documents left out:
    /// the approvals section lists them.
    pub fn approved_candidate(&self) -> Result<DrugFdaCandidate, RequestError> {
        let mut row = self.candidate();
        row.original_submission = self
            .0
            .original()
            .map(|(_, s)| {
                s.mapped(&self.0)
                    .map(|s| DrugFdaSubmission::new(s.submission))
            })
            .transpose()?;
        Ok(row)
    }
    /// Map product facts without associating them with submissions.
    pub fn products(&self) -> Box<[DrugFdaProduct]> {
        self.0.products.iter().map(Product::mapped).collect()
    }
    /// Explicit source-owned SPL set references.
    pub fn label_ids(&self) -> impl Iterator<Item = &biodata::DrugId> {
        self.0
            .openfda
            .as_ref()
            .and_then(|o| o.spl_set_id.as_ref())
            .into_iter()
            .flatten()
    }
    /// Native application submission count.
    pub fn submission_count(&self) -> usize {
        self.0.submissions.len()
    }
    /// Map the newest status dates first, then descending submission numbers; undated rows last.
    /// A date window keeps only submissions whose status date falls inside it, inclusive.
    /// Returns the page and the count of submissions in the window.
    pub fn submissions(
        &self,
        (from, to): (Option<PartialDate>, Option<PartialDate>),
        offset: u32,
        limit: u32,
    ) -> Result<(Box<[DrugFdaSubmission]>, u64), RequestError> {
        let rows: Vec<_> = self
            .0
            .newest_first()
            .into_iter()
            .filter(|s| {
                biomcp_types::in_decision_window(
                    s.submission_status_date
                        .as_ref()
                        .and_then(biodata::PublisherDate::date),
                    (from, to),
                )
            })
            .collect();
        let total = rows.len() as u64;
        let page = rows
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .map(|s| s.mapped(&self.0))
            .collect::<Result<_, _>>()?;
        Ok((page, total))
    }
}

// Decimal text can exceed integer widths; the original wording stays on every returned record.
fn submission_number_key(value: &str) -> (usize, &str) {
    let value = value.trim_start_matches('0');
    (value.len(), value)
}
