//! CIViC's profile and member rows, read the same way by the fetch layer and the conversion.
use crate::{native_text::NativeText, raw::Field};
use biodata::Text;
use serde::Deserialize;

/// A molecular profile's own fields, apart from its claims.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProfileFields {
    pub name: Option<Field<NativeText>>,
    pub raw_name: Option<Field<Text>>,
    pub link: Option<Field<Text>>,
    pub is_complex: Option<Field<bool>>,
    pub variants: Option<Field<Vec<Field<Member>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Member {
    pub id: Option<Field<u64>>,
    pub name: Option<Field<NativeText>>,
    pub link: Option<Field<Text>>,
    pub allele_registry_id: Option<Field<Text>>,
    pub hgvs_descriptions: Option<Field<Vec<Field<Text>>>>,
    pub feature: Option<Field<Feature>>,
    pub iscn_name: Option<Field<Text>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Feature {
    pub id: Option<Field<u64>>,
    pub name: Option<Field<NativeText>>,
    pub feature_type: Option<Field<Text>>,
    pub feature_instance: Option<Field<FeatureInstance>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FeatureInstance {
    pub ncit_id: Option<Field<Text>>,
}
pub(super) fn id(value: u64) -> bool {
    value > 0 && value <= i32::MAX as u64
}
