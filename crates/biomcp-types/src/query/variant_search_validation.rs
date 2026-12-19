use super::{Fields, MAX_FILTER_CHARS, VariantSearchField, VariantSearchSource};
use crate::GeneSymbol;
use crate::query::gene::QueryInvalid;
use crate::query::validation::present_flags;
use crate::query::variant_shorthand::parse_shorthand;

impl Fields {
    pub(super) fn validate_clinvar(&self) -> Result<(), QueryInvalid> {
        let conflicts = present_flags(&[
            ("protein", self.protein.is_some()),
            ("region", self.region.is_some()),
            ("query", self.query.is_some()),
            ("build", self.build.is_some()),
            ("condition", self.condition.is_some()),
            ("has", self.has.is_some()),
        ]);
        if !conflicts.is_empty() {
            let mut fields = vec!["source"];
            fields.extend(conflicts);
            return Err(QueryInvalid::new(&fields));
        }
        if self.gene.is_none() {
            return Err(QueryInvalid::new(&["gene"]));
        }
        for (field, value) in [
            ("classification", &self.classification),
            ("review_status", &self.review_status),
        ] {
            if value.as_ref().is_some_and(|v| {
                let text = v.as_str();
                text.chars().count() > MAX_FILTER_CHARS
                    || text.chars().any(char::is_control)
                    || text.contains(['"', '\\', '[', ']'])
            }) {
                return Err(QueryInvalid::new(&[field]));
            }
        }
        Ok(())
    }

    pub(super) fn needs_clinvar_source(&self) -> bool {
        self.source.is_none()
            && self.coding.is_none()
            && self.review_status.is_some()
            && self.validate_clinvar().is_ok()
    }

    pub(super) fn invalid_combination(&self) -> QueryInvalid {
        if self.coding.is_some() {
            let conflicts = present_flags(&[
                (
                    "source",
                    self.source
                        .is_some_and(|s| s != VariantSearchSource::Clinvar),
                ),
                ("protein", self.protein.is_some()),
                ("region", self.region.is_some()),
                ("query", self.query.is_some()),
                ("build", self.build.is_some()),
                ("review_status", self.review_status.is_some()),
                ("condition", self.condition.is_some()),
                ("has", self.has.is_some()),
            ]);
            if !conflicts.is_empty() {
                let mut fields = vec!["coding"];
                fields.extend(conflicts);
                return QueryInvalid::new(&fields);
            }
            if self.gene.is_none() {
                return QueryInvalid::new(&["gene"]);
            }
        }
        if self.region.is_some() {
            let conflicts = present_flags(&[
                ("gene", self.gene.is_some()),
                ("protein", self.protein.is_some()),
                ("coding", self.coding.is_some()),
                ("query", self.query.is_some()),
                (
                    "source",
                    self.source
                        .is_some_and(|s| s != VariantSearchSource::Myvariant),
                ),
            ]);
            if !conflicts.is_empty() {
                let mut fields = vec!["region"];
                fields.extend(conflicts);
                return QueryInvalid::new(&fields);
            }
            if self.build.is_none() {
                return QueryInvalid::new(&["build"]);
            }
        }
        let present = present_flags(&[
            ("gene", self.gene.is_some()),
            ("protein", self.protein.is_some()),
            ("coding", self.coding.is_some()),
            ("region", self.region.is_some()),
            ("build", self.build.is_some()),
            ("query", self.query.is_some()),
            ("source", self.source.is_some()),
            ("review_status", self.review_status.is_some()),
            ("condition", self.condition.is_some()),
            ("has", self.has.is_some()),
        ]);
        if present.len() >= 2 {
            QueryInvalid::new(&present)
        } else {
            QueryInvalid::new(&[
                "gene", "protein", "coding", "region", "build", "query", "source",
            ])
        }
    }

    pub(super) fn clinvar_query(&self, gene: &GeneSymbol) -> String {
        let mut term = format!("{gene}[GENE]");
        if let Some(classification) = &self.classification {
            let property = classification.as_str().to_ascii_lowercase();
            let property = match property.as_str() {
                "uncertain significance" => "vus",
                "conflicting classifications of pathogenicity" => "has conflicts",
                other => other,
            };
            term.push_str(&format!(" AND \"clinsig {property}\"[prop]"));
        }
        if let Some(status) = &self.review_status {
            term.push_str(&format!(" AND \"{status}\"[rvst]"));
        }
        term
    }

    pub(super) fn resolve_shorthand(&mut self) {
        if self.source.is_none()
            && self.gene.is_none()
            && self.protein.is_none()
            && self.coding.is_none()
            && self.region.is_none()
            && let Some((gene, protein)) = self.query.as_ref().and_then(|q| parse_shorthand(&q.0))
        {
            self.gene = Some(gene);
            self.protein = Some(protein);
            self.query = None;
        }
    }

    pub(super) fn filtered(&self) -> bool {
        self.review_status.is_some() || self.condition.is_some() || self.has.is_some()
    }

    pub(super) fn append_filters(&self, term: &mut String) {
        for (field, value) in [
            ("review_status", &self.review_status),
            ("conditions.name", &self.condition),
        ] {
            if let Some(value) = value {
                term.push_str(&format!(
                    " AND clinvar.rcv.{field}:\"{}\"",
                    literal(value.as_str())
                ));
            }
        }
        if let Some(VariantSearchField::Clinvar) = self.has {
            term.push_str(" AND _exists_:clinvar.variant_id");
        }
    }
}

// MyVariant query documentation, "Escaping reserved characters":
// https://docs.myvariant.info/en/latest/doc/variant_query_service.html#escaping-reserved-characters
// This changes source syntax only; it never rewrites the declared symbol or substitution.
pub(super) fn literal(value: &str) -> String {
    let mut escaped = String::new();
    for c in value.chars() {
        if "+-=|&><!(){}[]^\"~*?:\\/".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
