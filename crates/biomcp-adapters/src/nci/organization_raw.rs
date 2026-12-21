//! Complete native organization observations reject missing totals or cut collections.
use crate::native_text::NativeText;
use crate::raw::Field;
use biodata::{FiniteNumber, Text};
use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub(super) struct Page {
    pub total: u64,
    error: Option<serde::de::IgnoredAny>,
    pub data: Vec<Organization>,
}
impl Page {
    /// A page is whole when it carries no error and every counted row.
    pub(super) fn complete(&self) -> bool {
        self.error.is_none() && self.total == self.data.len() as u64
    }
}
#[cfg(feature = "fetch")]
impl biomcp_fetch::Reply for Page {
    fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
        if self.complete() {
            Ok(())
        } else {
            Err(biomcp_fetch::BadReply)
        }
    }
}
#[derive(Debug, Deserialize)]
pub(super) struct Organization {
    pub name: Option<Field<NativeText>>,
    pub count: Option<Field<u64>>,
    pub org_city: Option<Field<NativeText>>,
    pub org_state_or_province: Option<Field<NativeText>>,
    pub org_country: Option<Field<NativeText>>,
    pub org_address_line_1: Option<Field<NativeText>>,
    pub org_address_line_2: Option<Field<NativeText>>,
    pub org_postal_code: Option<Field<Text>>,
    pub org_family: Option<Field<NativeText>>,
    pub org_email: Option<Field<Text>>,
    pub org_fax: Option<Field<Text>>,
    pub contact_name: Option<Field<NativeText>>,
    pub contact_phone: Option<Field<Text>>,
    pub contact_email: Option<Field<Text>>,
    pub org_coordinates: Option<Field<crate::strict_input::Input<Coordinates>>>,
    pub org_va: Option<Field<bool>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Coordinates {
    pub lat: FiniteNumber,
    pub lon: FiniteNumber,
}
