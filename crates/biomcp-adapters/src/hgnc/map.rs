use super::{
    fields::{self, Fields},
    raw,
};
use crate::Mapped;
use biodata::{Gene, GeneSymbol};

pub(super) fn genes(rows: Vec<raw::Gene>) -> Mapped<Vec<Gene>> {
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let value = rows
        .into_iter()
        .filter_map(|row| {
            let mut fields = Fields {
                id: raw::cell(row.hgnc_id.as_deref()).parse().ok(),
                problems: Vec::new(),
            };
            let gene = match gene(row, &mut fields) {
                Some(gene) => Some(gene),
                None => {
                    refusals = crate::Refusal::Refused;
                    None
                }
            };
            problems.extend(fields.problems);
            gene
        })
        .collect();
    Mapped {
        refusals,
        value,
        problems,
    }
}
fn gene(row: raw::Gene, f: &mut Fields) -> Option<Gene> {
    let id = f.required("hgnc_id", f.id);
    let symbol = f.required(
        "symbol",
        GeneSymbol::new(raw::cell(row.symbol.as_deref())).ok(),
    );
    let name = if raw::cell(row.name.as_deref()).is_empty() {
        None
    } else {
        f.required(
            "name",
            crate::native_text::admit(raw::cell(row.name.as_deref())).ok(),
        )
    };
    let (locus_group, unlisted_locus_group) = f.listed(
        "locus_group",
        raw::cell(row.locus_group.as_deref()),
        fields::group,
    );
    let status = f.status(raw::cell(row.status.as_deref()));
    // All required fields are checked before dropping a record.
    let (hgnc_id, symbol, (status, unlisted_status)) = (id?, symbol?, status?);
    let (locus_type, unlisted_locus_type) = f.listed(
        "locus_type",
        raw::cell(row.locus_type.as_deref()),
        fields::locus,
    );
    let mane_select = if raw::cell(row.mane_select.as_deref()).is_empty() {
        None
    } else {
        f.required(
            "mane_select",
            fields::mane(raw::cell(row.mane_select.as_deref())),
        )
    };
    Some({
        let mut record = Gene::new(hgnc_id, symbol);
        record.name = name;
        record.locus_group = locus_group;
        record.unlisted_locus_group = unlisted_locus_group;
        record.status = status;
        record.unlisted_status = unlisted_status;
        record.locus_type = locus_type;
        record.unlisted_locus_type = unlisted_locus_type;
        record.mane = mane_select.into_iter().collect();
        record.location = (!raw::cell(row.location.as_deref()).is_empty())
            .then(|| raw::cell(row.location.as_deref()).into());
        record.entrez_id = f.optional("entrez_id", raw::cell(row.entrez_id.as_deref()));
        record.ensembl_id = f.optional("ensembl_id", raw::cell(row.ensembl_gene_id.as_deref()));
        record.previous_symbols = f.list("previous_symbols", raw::cell(row.prev_symbol.as_deref()));
        record.aliases = f.list("aliases", raw::cell(row.alias_symbol.as_deref()));
        record.uniprot = f.list("uniprot", raw::cell(row.uniprot_ids.as_deref()));
        record.omim = f.list("omim", raw::cell(row.omim_id.as_deref()));

        record
    })
}
