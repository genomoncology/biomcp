use super::StudyGet;
use crate::{PageInfo, ResponseBody};
use biodata::{NcbiGeneId, StudyId, StudyProfileId, StudyStructuralVariant};
use serde::{Deserialize, Serialize};

/// Gene-filtered structural variant observations from one cBioPortal profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct StudyStructuralVariants {
    /// Exact source study ID.
    pub study_id: StudyId,
    /// Selected structural variant profile.
    pub molecular_profile_id: StudyProfileId,
    /// The gene queried at either site.
    pub entrez_gene_id: NcbiGeneId,
    /// Rows in the whole collection, equal to `page.total`.
    pub total: u64,
    /// Bounds within the received collection.
    pub page: PageInfo,
    /// Source observations in native order.
    pub items: Box<[StudyStructuralVariant]>,
    /// Source collection acquisition time.
    pub acquired: Option<u64>,
}
impl ResponseBody for StudyStructuralVariants {
    const SCHEMA: &'static str = "biomcp.study-structural-variants/1";
    type Query = StudyGet;
}
