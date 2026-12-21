//! Standard EU QRD SmPC section headings table.
use biodata::{DrugLabelHeading, Text};

/// One standard EU QRD SmPC section heading.
#[derive(Clone, Copy)]
pub(super) struct QrdSection {
    pub(super) number: &'static str,
    pub(super) title: &'static str,
    pub(super) aliases: &'static [&'static str],
    pub(super) parent: bool,
    heading: fn() -> Text,
}

impl QrdSection {
    pub(super) fn heading(self) -> DrugLabelHeading {
        DrugLabelHeading::new((self.heading)())
    }
}

const fn qrd(
    number: &'static str,
    title: &'static str,
    aliases: &'static [&'static str],
    parent: bool,
    heading: fn() -> Text,
) -> QrdSection {
    QrdSection {
        number,
        title,
        aliases,
        parent,
        heading,
    }
}

pub(super) const QRD_SECTIONS: &[QrdSection] = &[
    qrd(
        "1",
        "NAME OF THE MEDICINAL PRODUCT",
        &["NAME OF THE MEDICINAL PRODUCT"],
        false,
        || biodata::text!("1 NAME OF THE MEDICINAL PRODUCT"),
    ),
    qrd(
        "2",
        "QUALITATIVE AND QUANTITATIVE COMPOSITION",
        &["QUALITATIVE AND QUANTITATIVE COMPOSITION"],
        false,
        || biodata::text!("2 QUALITATIVE AND QUANTITATIVE COMPOSITION"),
    ),
    qrd(
        "3",
        "PHARMACEUTICAL FORM",
        &["PHARMACEUTICAL FORM"],
        false,
        || biodata::text!("3 PHARMACEUTICAL FORM"),
    ),
    qrd(
        "4",
        "CLINICAL PARTICULARS",
        &["CLINICAL PARTICULARS"],
        true,
        || biodata::text!("4 CLINICAL PARTICULARS"),
    ),
    qrd(
        "4.1",
        "Therapeutic indications",
        &["THERAPEUTIC INDICATIONS"],
        false,
        || biodata::text!("4.1 Therapeutic indications"),
    ),
    qrd(
        "4.2",
        "Posology and method of administration",
        &["POSOLOGY AND METHOD OF ADMINISTRATION"],
        false,
        || biodata::text!("4.2 Posology and method of administration"),
    ),
    qrd(
        "4.3",
        "Contraindications",
        &["CONTRAINDICATIONS"],
        false,
        || biodata::text!("4.3 Contraindications"),
    ),
    qrd(
        "4.4",
        "Special warnings and precautions for use",
        &[
            "SPECIAL WARNINGS AND PRECAUTIONS FOR USE",
            "SPECIAL WARNINGS AND SPECIAL PRECAUTIONS FOR USE",
        ],
        false,
        || biodata::text!("4.4 Special warnings and precautions for use"),
    ),
    qrd(
        "4.5",
        "Interaction with other medicinal products and other forms of interaction",
        &[
            "INTERACTION WITH OTHER MEDICINAL PRODUCTS AND OTHER FORMS OF INTERACTION",
            "INTERACTION WITH OTHER MEDICINAL PRODUCTS",
        ],
        false,
        || {
            biodata::text!(
                "4.5 Interaction with other medicinal products and other forms of interaction"
            )
        },
    ),
    qrd(
        "4.6",
        "Fertility, pregnancy and lactation",
        &[
            "FERTILITY, PREGNANCY AND LACTATION",
            "PREGNANCY AND LACTATION",
        ],
        false,
        || biodata::text!("4.6 Fertility, pregnancy and lactation"),
    ),
    qrd(
        "4.7",
        "Effects on ability to drive and use machines",
        &["EFFECTS ON ABILITY TO DRIVE AND USE MACHINES"],
        false,
        || biodata::text!("4.7 Effects on ability to drive and use machines"),
    ),
    qrd(
        "4.8",
        "Undesirable effects",
        &["UNDESIRABLE EFFECTS"],
        false,
        || biodata::text!("4.8 Undesirable effects"),
    ),
    qrd("4.9", "Overdose", &["OVERDOSE"], false, || {
        biodata::text!("4.9 Overdose")
    }),
    qrd(
        "5",
        "PHARMACOLOGICAL PROPERTIES",
        &["PHARMACOLOGICAL PROPERTIES"],
        true,
        || biodata::text!("5 PHARMACOLOGICAL PROPERTIES"),
    ),
    qrd(
        "5.1",
        "Pharmacodynamic properties",
        &["PHARMACODYNAMIC PROPERTIES"],
        false,
        || biodata::text!("5.1 Pharmacodynamic properties"),
    ),
    qrd(
        "5.2",
        "Pharmacokinetic properties",
        &["PHARMACOKINETIC PROPERTIES"],
        false,
        || biodata::text!("5.2 Pharmacokinetic properties"),
    ),
    qrd(
        "5.3",
        "Preclinical safety data",
        &["PRECLINICAL SAFETY DATA"],
        false,
        || biodata::text!("5.3 Preclinical safety data"),
    ),
    qrd(
        "6",
        "PHARMACEUTICAL PARTICULARS",
        &["PHARMACEUTICAL PARTICULARS"],
        true,
        || biodata::text!("6 PHARMACEUTICAL PARTICULARS"),
    ),
    qrd(
        "6.1",
        "List of excipients",
        &["LIST OF EXCIPIENTS"],
        false,
        || biodata::text!("6.1 List of excipients"),
    ),
    qrd(
        "6.2",
        "Incompatibilities",
        &["INCOMPATIBILITIES"],
        false,
        || biodata::text!("6.2 Incompatibilities"),
    ),
    qrd("6.3", "Shelf life", &["SHELF LIFE"], false, || {
        biodata::text!("6.3 Shelf life")
    }),
    qrd(
        "6.4",
        "Special precautions for storage",
        &["SPECIAL PRECAUTIONS FOR STORAGE"],
        false,
        || biodata::text!("6.4 Special precautions for storage"),
    ),
    qrd(
        "6.5",
        "Nature and contents of container",
        &["NATURE AND CONTENTS OF CONTAINER"],
        false,
        || biodata::text!("6.5 Nature and contents of container"),
    ),
    qrd(
        "6.6",
        "Special precautions for disposal and other handling",
        &[
            "SPECIAL PRECAUTIONS FOR DISPOSAL AND OTHER HANDLING",
            "SPECIAL PRECAUTIONS FOR DISPOSAL",
            "INSTRUCTIONS FOR USE AND HANDLING",
        ],
        false,
        || biodata::text!("6.6 Special precautions for disposal and other handling"),
    ),
    qrd(
        "7",
        "MARKETING AUTHORISATION HOLDER",
        &["MARKETING AUTHORISATION HOLDER"],
        false,
        || biodata::text!("7 MARKETING AUTHORISATION HOLDER"),
    ),
    qrd(
        "8",
        "MARKETING AUTHORISATION NUMBER(S)",
        &[
            "MARKETING AUTHORISATION NUMBER(S)",
            "MARKETING AUTHORISATION NUMBER",
            "MARKETING AUTHORISATION NUMBERS",
        ],
        false,
        || biodata::text!("8 MARKETING AUTHORISATION NUMBER(S)"),
    ),
    qrd(
        "9",
        "DATE OF FIRST AUTHORISATION/RENEWAL OF THE AUTHORISATION",
        &[
            "DATE OF FIRST AUTHORISATION/RENEWAL OF THE AUTHORISATION",
            "DATE OF FIRST AUTHORISATION / RENEWAL OF THE AUTHORISATION",
            "DATE OF FIRST AUTHORISATION",
        ],
        false,
        || biodata::text!("9 DATE OF FIRST AUTHORISATION/RENEWAL OF THE AUTHORISATION"),
    ),
    qrd(
        "10",
        "DATE OF REVISION OF THE TEXT",
        &["DATE OF REVISION OF THE TEXT"],
        false,
        || biodata::text!("10 DATE OF REVISION OF THE TEXT"),
    ),
    qrd("11", "DOSIMETRY", &["DOSIMETRY"], false, || {
        biodata::text!("11 DOSIMETRY")
    }),
    qrd(
        "12",
        "INSTRUCTIONS FOR PREPARATION OF RADIOPHARMACEUTICALS",
        &["INSTRUCTIONS FOR PREPARATION OF RADIOPHARMACEUTICALS"],
        false,
        || biodata::text!("12 INSTRUCTIONS FOR PREPARATION OF RADIOPHARMACEUTICALS"),
    ),
];
