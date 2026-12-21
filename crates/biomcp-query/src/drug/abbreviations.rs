//! Short names a source states for a drug, measured in PubMed and openFDA, to keep one that
//! mostly names something else out of a drug search (1465, 1473, 1476).
//!
//! MyChem states "ABC" for abacavir and "MPH" for methylphenidate. PubMed matches such a name as
//! written, in every field: "ABC" is in 81,956 articles, only 546 of which also name abacavir,
//! so an article search for abacavir counted mostly other things and said complete. Other
//! abbreviations mostly name their drug: 15,577 of the 17,765 articles holding "MTX" also name
//! methotrexate. Short brands split the same way: ChEMBL's "Soma" for carisoprodol is in 18,579
//! articles, 90 of which name carisoprodol, while 14 of the 15 holding "Onfi" name clobazam. No
//! property of the letters tells the two apart, so the split is measured.
//!
//! A name of two to four letters, in any case, such as "ABC", DrugBank's "CsA" for cyclosporine
//! or ChEMBL's "Ella" for ulipristal acetate, is searched only when PubMed measured it mostly
//! naming the drug: more than half the articles holding it also name the drug, and the record
//! states that drug's name too. Every other such name is left out, so a name not yet measured
//! costs some articles that use only it, never a reply counting another meaning. PubMed ignores
//! letter case, so a row decides every spelling of its letters. The typed name and the record's
//! own main and official names are always searched. The name's kind does not reach this rule:
//! the sources' records are read into one list of names, so a brand and a code look alike, and
//! the reasons call either a short name.
//!
//! PubMed's counts are E-utilities `esearch` totals for `"NAME"[All Fields]` (`alone`) and
//! `"NAME"[All Fields] AND "DRUG"[All Fields]` (`both`). The rows of 2026-12-10 are every name of
//! two to four capital letters a finished lookup stated for the 254 drug names of the 1442 and
//! 1451 reviews' sweeps. The rows of 2026-12-11 are every other name of two to four letters the
//! recorded MyChem replies state, and those stated for cyclosporine, gemcitabine, ulipristal
//! acetate, carisoprodol, tobramycin, nizatidine and clobazam (1473). A new row is measured the
//! same way.
//!
//! A short name is judged where it is sent (1476). PubMed's count of articles that also name the
//! drug misjudges a chemical formula, which authors write without spelling out the salt:
//! "NaCl" is in 84,877 PubMed articles, only 23,070 of which also name sodium chloride, though
//! just 6 hold it in an author's address. "KCl" fails for a second reason: 23,771 of the 54,179
//! articles holding it hold it in an address (`"KCl"[ad]`), mostly King's College London.
//! openFDA's drug records hold neither: every one of the 16 recalls holding "KCl" is a potassium
//! chloride product, 14 of them never spelling out the name. So a name sent to the drug sources and FAERS ([`Corpus::Openfda`]) is judged by its
//! openFDA rows when it has any, and by its PubMed rows otherwise; a name sent anywhere else is
//! judged by its PubMed rows alone. Sending "KCl" or "NaCl" to PubMed as title and abstract
//! terms would not help: `"KCl"[tiab]` is in 30,084 articles, 8,126 naming potassium chloride,
//! and `"NaCl"[tiab]` in 84,735, 23,041 naming sodium chloride (2026-12-11).

/// Where a short name was measured, and so which searches its rows decide.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Corpus {
    /// PubMed ([`PUBMED`]): article, trial and pharmacogenomic searches.
    Pubmed,
    /// openFDA's drug records ([`OPENFDA`]): the drug sources' searches and FAERS, whose names
    /// openFDA did not measure fall back to PubMed's rows.
    Openfda,
}

/// One short name's counts, alone and together with the drug it was measured against.
pub(super) struct Measured {
    pub(super) name: &'static str,
    pub(super) drug: &'static str,
    pub(super) alone: u32,
    pub(super) both: u32,
}

const fn row(name: &'static str, drug: &'static str, alone: u32, both: u32) -> Measured {
    Measured {
        name,
        drug,
        alone,
        both,
    }
}

/// PubMed's counts, as the module comment says.
pub(super) const PUBMED: &[Measured] = &[
    row("ABC", "abacavir", 81_956, 546),
    row("APAP", "acetaminophen", 4_515, 3_791),
    row("ASA", "aspirin", 47_392, 4_837),
    row("BCNU", "carmustine", 2_955, 2_205),
    row("BTZ", "bortezomib", 1_016, 645),
    row("CCNU", "lomustine", 3_745, 1_011),
    row("CINU", "lomustine", 21, 0),
    row("CPFX", "ciprofloxacin", 310, 281),
    row("DPA", "valproic acid", 6_571, 88),
    row("FF", "fluticasone furoate", 28_997, 376),
    row("HCTZ", "hydrochlorothiazide", 1_312, 1_290),
    row("MFF", "melphalan flufenamide", 1_430, 0),
    row("MPH", "methylphenidate", 13_241, 2_139),
    row("MTX", "methotrexate", 17_765, 15_577),
    row("NIVO", "nivolumab", 518, 356),
    row("OFLX", "ofloxacin", 353, 315),
    row("OFX", "ofloxacin", 448, 367),
    row("OMEP", "omeprazole", 37, 11),
    row("TG", "thioguanine", 102_142, 660),
    row("TMZ", "temozolomide", 5_900, 5_192),
    row("VPA", "valproic acid", 8_403, 6_329),
    // Measured 2026-12-11 (1473).
    row("ABDP", "alendronic acid", 18, 0),
    row("ABPC", "ampicillin", 640, 412),
    row("agua", "water", 3_394, 1_875),
    row("AP", "ampicillin", 269_254, 253),
    row("aqua", "water", 8_091, 3_215),
    row("Arg", "arginine", 53_425, 11_459),
    row("Axid", "nizatidine", 14, 10),
    row("AZT", "zidovudine", 5_065, 3_477),
    row("BNX", "benoxinate", 157, 1),
    row("Bor", "boron", 9_955, 77),
    row("Bore", "boron", 12_765, 35),
    row("Boro", "boron", 800, 46),
    row("BTS", "pyruvate", 3_181, 0),
    row("CC", "cholecalciferol", 210_688, 92),
    row("CEZ", "cefazolin", 445, 222),
    row("CFX", "cefoxitin", 1_059, 71),
    row("CsA", "cyclosporine", 33_370, 11_593),
    row("CyA", "cyclosporine", 3_435, 1_827),
    row("DCA", "sodium dichloroacetate", 17_151, 107),
    row("Dex", "dextromethorphan", 15_305, 91),
    row("dFdC", "gemcitabine", 315, 272),
    row("DM", "dextromethorphan", 104_399, 387),
    row("DOPA", "levodopa", 22_995, 8_862),
    row("Ella", "ulipristal acetate", 2_365, 18),
    row("Eppy", "epinephrine", 53, 6),
    row("Eryc", "erythromycin", 38, 19),
    row("FMN", "flavin mononucleotide", 5_151, 2_296),
    row("FTC", "emtricitabine", 5_404, 1_551),
    row("GDL", "gluconolactone", 31_462, 22),
    row("Gly", "glycine", 41_714, 6_402),
    row("Hc", "hydrocortisone", 91_383, 1_386),
    row("Hcss", "hydrocortisone sodium succinate", 275, 4),
    row("HIS", "histidine", 337_518, 8_672),
    row("HMT", "methenamine", 2_067, 31),
    row("HMTA", "methenamine", 197, 18),
    row("HOAc", "acetic acid", 434, 94),
    row("Ibu", "ibuprofen", 2_116, 1_222),
    row("ILE", "isoleucine", 34_463, 2_073),
    row("INO", "inosine", 6_507, 150),
    row("iodo", "iodine", 10_514, 2_443),
    row("Jext", "epinephrine", 8, 6),
    row("Jod", "iodine", 659, 479),
    row("KCl", "potassium chloride", 54_179, 8_145),
    row("KI", "potassium iodide", 131_086, 877),
    row("Leu", "leucine", 43_390, 6_653),
    row("LMSR", "levomefolic acid", 24, 0),
    row("LYS", "lysine", 37_378, 8_423),
    row("Met", "methionine", 369_569, 9_967),
    row("NAC", "acetylcysteine", 39_318, 10_286),
    row("NACl", "sodium chloride", 84_877, 23_070),
    row("NaDS", "sodium dodecyl sulfate", 252, 11),
    row("NG", "nitroglycerin", 400_292, 847),
    row("Onfi", "clobazam", 15, 14),
    row("Oxis", "formoterol", 120, 55),
    row("PBA", "phenylbutanoic acid", 6_390, 0),
    row("Phe", "phenylalanine", 43_183, 8_246),
    row("PRDL", "prednisolone", 20, 5),
    row("Rela", "carisoprodol", 13_722, 2),
    row("RFP", "rifampin", 4_505, 338),
    row("Rifa", "rifampin", 252, 10),
    row("SDS", "sodium lauryl sulfate", 94_617, 62),
    row("SE", "selenium", 398_304, 19_127),
    row("Ser", "serine", 70_808, 12_298),
    row("SLS", "sodium lauryl sulfate", 9_218, 725),
    row("Soma", "carisoprodol", 18_579, 90),
    row("STS", "sodium tetradecyl sulfate", 24_793, 177),
    row("TDXd", "trastuzumab deruxtecan", 947, 854),
    row("Thr", "threonine", 30_300, 6_199),
    row("Tobi", "tobramycin", 641, 82),
    row("Trp", "tryptophan", 35_673, 9_983),
    row("Tums", "calcium carbonate", 12_172, 29),
    row("Tyr", "tyrosine", 34_342, 9_827),
    row("Val", "valine", 38_875, 3_275),
    row("ZDV", "zidovudine", 1_195, 1_005),
    row("Ziac", "hydrochlorothiazide", 7, 3),
    row("Zide", "hydrochlorothiazide", 271, 3),
];

/// openFDA's counts, measured 2026-12-11 (1476) in the fields each drug search sends a name to:
/// recalls (`product_description`, `openfda.brand_name`, `openfda.generic_name`), labels
/// (`openfda.brand_name`, `openfda.generic_name`), Drugs@FDA (`products.brand_name`,
/// `products.active_ingredients.name`) and FAERS (`patient.drug.openfda.generic_name`,
/// `patient.drug.openfda.brand_name`, `patient.drug.medicinalproduct`). `alone` counts the
/// records holding the name; `both` those in which it stands for the drug. Recalls and labels were
/// read one by one; a FAERS report counts when openFDA's harmonized fields, its medicinal
/// product or its active substance name the drug, a lower bound.
///
/// - "KCl": 16 recalls, all potassium chloride products (2 spell out the name); no label or
///   Drugs@FDA record; 5,788 FAERS reports, 4,114 naming potassium chloride.
/// - "NaCl": 85 recalls, all with sodium chloride as an ingredient or diluent (4 spell out the
///   name); 2 labels, both saline; no Drugs@FDA record; 78,073 FAERS reports, 77,346 naming
///   sodium chloride.
///
/// Neither is in EMA's medicines file or the FDA safety communications. A label search reaches
/// label text only when no name of its group names a label, and 312 labels name potassium
/// chloride and 469 sodium chloride.
pub(super) const OPENFDA: &[Measured] = &[
    row("KCl", "potassium chloride", 16 + 5_788, 16 + 4_114),
    row("NaCl", "sodium chloride", 85 + 2 + 78_073, 85 + 2 + 77_346),
];

/// Why a source-stated name sent to `corpus`'s searches is left out as a short name, or `None`
/// when it is none or was measured mostly naming a drug whose name is among `stated` (lowercase
/// names).
pub(super) fn left_out(
    name: &str,
    stated: &std::collections::BTreeSet<String>,
    corpus: Corpus,
) -> Option<&'static str> {
    let short = (2..=4).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphabetic());
    if !short {
        return None;
    }
    // A row measured against another drug says nothing about this one.
    let rows = |table: &'static [Measured]| -> Vec<&'static Measured> {
        table
            .iter()
            .filter(|row| row.name.eq_ignore_ascii_case(name) && stated.contains(row.drug))
            .collect()
    };
    let mut measured = match corpus {
        Corpus::Openfda => rows(OPENFDA),
        Corpus::Pubmed => Vec::new(),
    };
    if measured.is_empty() {
        measured = rows(PUBMED);
    }
    if measured.is_empty() {
        Some("unmeasured short name")
    } else if measured
        .iter()
        .any(|row| u64::from(row.both) * 2 > u64::from(row.alone))
    {
        None
    } else {
        Some("short name mostly of other things")
    }
}
