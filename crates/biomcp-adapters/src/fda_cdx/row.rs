//! One stored FDA companion row as a reply row that states each cell's text once.
use biodata::{
    CompanionBiomarkerText, CompanionDiagnosticRelation, CompanionRowLinks, CompanionRowText,
    DiagnosticCell, FdaDrugApplication, PublisherDate,
};
use biomcp_types::{
    CompanionColumn, CompanionDiagnosticRow, CompanionMatch, CompanionOwned, DiagnosticSearch,
};

/// FDA's tables break and pad one test's name differently; read it as one line (0994).
fn line(t: &str) -> Box<str> {
    t.split_whitespace().collect::<Vec<_>>().join(" ").into()
}

/// The row's diagnostic and drug cells, the two `--name` searches.
fn named(row: &CompanionDiagnosticRelation) -> [(CompanionColumn, &DiagnosticCell); 2] {
    let (diagnostic, drug) = match row {
        CompanionDiagnosticRelation::Individual { cells, .. } => (&cells.diagnostic, &cells.drug),
        CompanionDiagnosticRelation::Group { cells, .. } => (&cells.diagnostic, &cells.drug_group),
    };
    [
        (CompanionColumn::Diagnostic, diagnostic),
        (CompanionColumn::Drug, drug),
    ]
}

#[derive(Default)]
pub(super) struct NameMatch {
    columns: Vec<CompanionColumn>,
    spelling: Option<(&'static str, &'static str)>,
}

/// Only report a column in name_match if the requested words occur in its text.
/// An alternate spelling can select the row independently of those columns.
pub(super) fn name_match(row: &CompanionDiagnosticRelation, asked: &str) -> NameMatch {
    let asked = line(asked);
    let mut found = NameMatch::default();
    for (column, cell) in named(row) {
        let text = line(&cell.text);
        if super::biomarker::names(&text, &asked) {
            found.columns.push(column);
        } else if column == CompanionColumn::Drug {
            found.drug(&text, &asked);
        }
    }
    found
}

impl NameMatch {
    pub(super) fn found(&self) -> bool {
        !self.columns.is_empty() || self.spelling.is_some()
    }

    fn drug(&mut self, text: &str, asked: &str) {
        for (generic, _) in text
            .split('(')
            .skip(1)
            .filter_map(|part| part.split_once(')'))
        {
            if biologic_name(generic, asked) {
                self.columns.push(CompanionColumn::Drug);
                return;
            }
            for &(brand, bla, printed, proper) in DRUG_SPELLINGS {
                if generic.eq_ignore_ascii_case(printed)
                    && super::biomarker::names(text, brand)
                    && super::biomarker::names(text, bla)
                    && biologic_name(proper, asked)
                {
                    if generic
                        .to_ascii_lowercase()
                        .contains(&asked.to_ascii_lowercase())
                    {
                        self.columns.push(CompanionColumn::Drug);
                    } else {
                        self.spelling = Some((printed, proper));
                    }
                    return;
                }
            }
        }
    }
}

/// November 2026 FDA companion list (diagnostic/cdx-group-join) and Purple Book
/// (purple_book/seed.csv), joined by BLA. Search both spellings, never rewrite a cell.
const DRUG_SPELLINGS: &[(&str, &str, &str, &str)] = &[
    // Brand, application, companion spelling, Purple Book proper name.
    ("Rybrevant", "BLA 761210", "amivantamb", "amivantamab-vmjw"),
    ("Jemperli", "BLA 761174", "dostarlimag-gxly", "dostarlimab-gxly"),
    ("Enhertu", "BLA 761139", "fam-trastuzumab deruxtecan nxki", "fam-trastuzumab deruxtecan-nxki"),
    ("Beqvez", "BLA 125786", "fidanacogene elaparvovec", "fidanacogene elaparvovec-dzkt"),
    ("Alhemo", "BLA 761315", "concizumab", "concizumab-mtci"),
    ("Vyloy", "BLA 761365", "zolbetuximab", "zolbetuximab-clzb"),
];

/// Keep the entire conjugate together when dropping fam-, so trastuzumab alone
/// cannot select trastuzumab deruxtecan.
fn biologic_name(generic: &str, asked: &str) -> bool {
    let Some(base) = biomcp_types::biologic_suffix_base(generic) else {
        return false;
    };
    [generic, base].into_iter().any(|name| {
        name.eq_ignore_ascii_case(asked)
            || name
                .strip_prefix("fam-")
                .is_some_and(|core| core.eq_ignore_ascii_case(asked))
            || name
                .split_once(" and ")
                .is_some_and(|(_, last)| last.eq_ignore_ascii_case(asked))
    })
}

/// Match only names attached to explicit combination wording in the drug cell.
pub(super) fn regimen_partner(row: &CompanionDiagnosticRelation, asked: &str) -> bool {
    let asked = line(asked).to_lowercase();
    match row {
        CompanionDiagnosticRelation::Individual { cells, .. } => {
            partner_in(&cells.drug.text, &asked)
        }
        // The HTML reader puts each group-table list entry on its own line.
        CompanionDiagnosticRelation::Group { cells, .. } => cells
            .drug_group
            .text
            .lines()
            .any(|entry| partner_in(entry, &asked)),
    }
}

fn partner_in(entry: &str, asked: &str) -> bool {
    let entry = line(entry).to_lowercase();
    entry
        .split(" or ")
        .filter_map(|clause| {
            clause.strip_prefix("in combination with ").or_else(|| {
                clause
                    .split_once(" in combination with ")
                    .map(|(_, partners)| partners)
            })
        })
        .flat_map(|partners| partners.split(','))
        .flat_map(|part| part.split(" and "))
        .any(|part| {
            let name = without_application(part.trim());
            let Some((trade, generic)) = name.split_once('(') else {
                return name == asked;
            };
            trade.trim_end() == asked
                || generic
                    .strip_suffix(')')
                    .is_some_and(|name| name.trim() == asked)
        })
}

/// Application numbers sometimes follow a partner name in the same cell.
fn without_application(part: &str) -> &str {
    let Some((before, last)) = part.rsplit_once(' ') else {
        return part;
    };
    let id = last
        .split('/')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let attached = id.parse::<FdaDrugApplication>().is_ok();
    let separate = before.rsplit_once(' ').filter(|(_, kind)| {
        matches!(*kind, "nda" | "bla")
            && format!("{kind}{id}")
                .to_ascii_uppercase()
                .parse::<FdaDrugApplication>()
                .is_ok()
    });
    let name = if attached {
        before
    } else {
        separate.map_or(part, |(name, _)| name)
    };
    name.trim_end_matches([' ', '-', '–', '—'])
}

/// Each supplied drug filter passed before the search selected this row.
fn match_basis(query: &DiagnosticSearch) -> Box<[CompanionMatch]> {
    [
        query
            .drug_application()
            .is_some()
            .then_some(CompanionMatch::DrugApplication),
        query
            .regimen_partner()
            .is_some()
            .then_some(CompanionMatch::RegimenPartner),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// FDA's original row with its date, each cell's text under one name, and its links by cell.
pub(super) fn reply(
    native: super::raw::Native,
    date: Option<PublisherDate>,
    query: &DiagnosticSearch,
    biomarker: &super::biomarker::Filter<'_>,
    notices: &mut Vec<String>,
) -> CompanionDiagnosticRow {
    let found = query
        .name()
        .map(|asked| name_match(&native.relation, asked.as_str()))
        .unwrap_or_default();
    if let Some((printed, proper)) = found.spelling {
        let (table, index) = match &native.relation {
            CompanionDiagnosticRelation::Individual { index, .. } => ("individual", index),
            CompanionDiagnosticRelation::Group { index, .. } => ("group", index),
        };
        notices.push(format!(
            "FDA's list spells {proper} \"{printed}\" in {table} row {index}."
        ));
    }
    let name_match = found.columns.into_boxed_slice();
    let matched = match_basis(query);
    let text = |cell: &DiagnosticCell| Some(cell.text.clone());
    match native.relation {
        CompanionDiagnosticRelation::Individual {
            index,
            cells,
            device_ids,
            drug_applications,
            ..
        } => CompanionDiagnosticRow::Individual {
            shared: {
                let mut record = CompanionRowText::default();
                record.row_date = date;
                record.diagnostic = Some(line(&cells.diagnostic.text));
                record.indication = Some(line(&cells.indication.text));
                record.device = text(&cells.device);
                record.drug = text(&cells.drug);
                record
            },
            biomarkers: {
                let mut record = CompanionBiomarkerText::default();
                record.biomarker = text(&cells.biomarker);
                record.biomarker_details = text(&cells.details);
                record
            },
            biomarker_negated: biomarker.negated(&cells.biomarker.text),
            owned: CompanionOwned {
                index,
                links: {
                    let mut record = common_links(cells.diagnostic, cells.indication, cells.device, cells.drug);
                    record.biomarker = cells.biomarker.links;
                    record.biomarker_details = cells.details.links;
                    record
                },
                name_match,
                matched,
                device_ids,
                drug_applications: drug_applications.iter().map(|v| v.id.clone()).collect(),
            },
        },
        CompanionDiagnosticRelation::Group {
            index,
            cells,
            device_ids,
            drug_applications,
            ..
        } => CompanionDiagnosticRow::Group {
            shared: {
                let mut record = CompanionRowText::default();
                record.row_date = date;
                record.diagnostic = Some(line(&cells.diagnostic.text));
                record.indication = Some(line(&cells.indication.text));
                record.device = text(&cells.device);
                record.drug = text(&cells.drug_group);
                record
            },
            owned: CompanionOwned {
                index,
                links: common_links(cells.diagnostic, cells.indication, cells.device, cells.drug_group),
                name_match,
                matched,
                device_ids,
                drug_applications: drug_applications.iter().map(|v| v.id.clone()).collect(),
            },
        },
    }
}

fn common_links(
    diagnostic: DiagnosticCell,
    indication: DiagnosticCell,
    device: DiagnosticCell,
    drug: DiagnosticCell,
) -> CompanionRowLinks {
    let mut links = CompanionRowLinks::default();
    links.diagnostic = diagnostic.links;
    links.indication = indication.links;
    links.device = device.links;
    links.drug = drug.links;
    links
}
