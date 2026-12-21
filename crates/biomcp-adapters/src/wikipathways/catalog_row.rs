use super::convert::{duplicates, mapped};
use super::raw::{Catalog, Native};
use crate::mapped::{Problems, record};
use biomcp_fetch::{
    BadReply, KeyKind, Keys, Row, bundle_sha256, decode_bundle_document, encode_bundle_row,
};
use biomcp_types::{Problem, Source, WikiPathwaysCatalogReceipt};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct CatalogRow {
    pub native: Option<Native>,
    pub receipt: WikiPathwaysCatalogReceipt,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<Vec<Problem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    search: Option<bool>,
}
impl Row for CatalogRow {
    const MAX_BYTES: u64 = super::convert::MAX_BYTES;
    fn decode_document(body: &[u8]) -> Result<Vec<String>, BadReply> {
        if body.len() as u64 > Self::MAX_BYTES {
            return Err(BadReply);
        }
        let catalog: Catalog = decode_bundle_document(body)?;
        if catalog.rows.is_empty() {
            return Err(BadReply);
        }
        let duplicates = duplicates(&catalog);
        let sha256 = bundle_sha256(body);
        let receipt = WikiPathwaysCatalogReceipt {
            sha256: sha256.parse().map_err(|_| BadReply)?,
            bytes: body.len() as u64,
            revision: format!("sha256:{sha256}").parse().map_err(|_| BadReply)?,
            human_rows: catalog
                .rows
                .iter()
                .filter(|r| {
                    r.as_ref()
                        .is_some_and(|r| r.species.as_ref() == "Homo sapiens")
                })
                .count() as u64,
            total_rows: catalog.rows.len() as u64,
        };
        catalog
            .rows
            .into_iter()
            .map(|row| {
                let mut p = Problems {
                    source: Source::WikiPathways,
                    record: None,
                    list: Vec::new(),
                };
                let row = p.required_field("identity", Some(row));
                let search = row.as_ref().map(|r| r.datanodes.is_some());
                p.record = row.as_ref().and_then(|r| record(&r.id));
                let native = row.and_then(|row| {
                    if duplicates.contains(&row.id.to_string()) {
                        p.required("identity", None)
                    } else {
                        mapped(row, &mut p)
                    }
                });
                encode_bundle_row(&Self {
                    native,
                    receipt: receipt.clone(),
                    problems: Some(p.list),
                    search,
                })
            })
            .collect()
    }
    fn keys(&self) -> Keys {
        let mut exact = vec![(KeyKind::Band, "catalog".into())];
        if let Some(native) = &self.native {
            exact.push((KeyKind::Id, native.id.to_string().into()));
        }
        Keys {
            exact,
            words: vec![],
        }
    }
    fn check_part(&self, part: &str) -> Result<(), BadReply> {
        let search = self
            .search
            .or_else(|| self.native.as_ref().map(|r| r.datanodes.is_some()));
        if search.is_none() || search == Some(part == "search") && matches!(part, "search" | "get")
        {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}
