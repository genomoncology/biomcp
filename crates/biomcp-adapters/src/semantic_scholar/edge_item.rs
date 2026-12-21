//! Project one citation edge with its source direction and context disclosure.
use super::graph::Edge;
use crate::mapped::{Problems, record};
use biomcp_decode::BadReply;
use biomcp_types::Capped;

impl Edge {
    /// Keep the selected direction's paper and first whole context.
    pub fn item(
        self,
        references: bool,
        problems: &mut Vec<biomcp_types::Problem>,
    ) -> Result<biomcp_types::ArticleEdgeItem, BadReply> {
        problems.extend(self.problems);
        let mut item = if references {
            self.cited_paper
        } else {
            self.citing_paper
        }
        .ok_or(BadReply)?
        .item(problems);
        item.citation = self.citation;
        item.context_license = self.context_license;
        item.text_withheld = self.text_withheld.map(|notice| {
            if notice.url.is_some() {
                notice
            } else {
                crate::article_rights::withheld_item(&item)
            }
        });
        item.contexts = self
            .contexts
            .map(|contexts| {
                Ok(Capped {
                    total: contexts.len() as u64,
                    items: contexts
                        .into_iter()
                        .flatten()
                        .take(1)
                        .filter_map(|text| {
                            let mut p = Problems {
                                source: biomcp_types::Source::SemanticScholar,
                                record: item.pmid.and_then(record),
                                list: Vec::new(),
                            };
                            let value = p
                                .optional("contexts", Some(crate::native_text::admit(text.as_str())))
                                .map(|text| biodata::CitationContext::from(text.as_str()));
                            problems.extend(p.list);
                            value
                        })
                        .collect(),
                })
            })
            .transpose()?;
        Ok(item)
    }
}
