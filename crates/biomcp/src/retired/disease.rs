//! Disease migration is fixed guidance, never a source request or query rewrite.
use biomcp_types::{DiseaseSection, ErrorMessage};
use std::ffi::OsString;
const FLAGS: &[(&str, ErrorMessage)] = &[
    ("-q", ErrorMessage::DiseaseText),
    ("--query", ErrorMessage::DiseaseText),
    ("--inheritance", ErrorMessage::DiseaseInheritance),
    ("--onset", ErrorMessage::DiseaseOnset),
    ("--no-fallback", ErrorMessage::DiseaseNoFallback),
    ("-l", ErrorMessage::DiseaseLimit),
    ("-j", ErrorMessage::DiseaseJson),
    ("--json", ErrorMessage::DiseaseJson),
    ("--no-cache", ErrorMessage::DiseaseFresh),
];
const SECTIONS: &[(&str, ErrorMessage)] = &[
    ("pathways", ErrorMessage::DiseasePathways),
    ("diagnostics", ErrorMessage::DiseaseDiagnostics),
    ("variants", ErrorMessage::DiseaseVariants),
    ("models", ErrorMessage::DiseaseModels),
    ("funding", ErrorMessage::DiseaseFunding),
    ("civic", ErrorMessage::DiseaseCivic),
    ("disgenet", ErrorMessage::DiseaseDisgenet),
    ("all", ErrorMessage::DiseaseAll),
    ("clinical_features", ErrorMessage::DiseaseClinicalFeatures),
];
pub(super) fn message(root: &clap::Command, args: &[OsString]) -> Option<ErrorMessage> {
    let mut positional = Vec::new();
    let mut source = None;
    let mut section = None;
    let mut option = None;
    let mut shared_option = None;
    let mut literal = false;
    let mut phenotype = false;
    let mut hpo_release = false;
    let mut args = args.iter();
    while let Some(word) = args.next() {
        let word = word.to_str()?;
        if literal || !word.starts_with('-') {
            positional.push(word);
            continue;
        }
        if word == "--" {
            literal = true;
            continue;
        }
        let (flag, inline) = word
            .split_once('=')
            .map_or((word, None), |(a, b)| (a, Some(b)));
        if matches!(flag, "-j" | "--json" | "--no-cache") {
            shared_option = super::find(FLAGS, flag);
        }
        let disease = matches!(positional.as_slice(), ["search" | "get", "disease", ..]);
        if disease && let Some(found) = super::find(FLAGS, flag) {
            return Some(found);
        }
        if flag == "--phenotype" && matches!(positional.as_slice(), ["get", "disease", ..]) {
            return Some(ErrorMessage::DiseasePhenotypeFilterRemoved);
        }
        phenotype |= flag == "--phenotype";
        hpo_release |= flag == "--hpo-release";
        if disease && flag == "--name" {
            option = Some(ErrorMessage::DiseaseName);
        }
        if matches!(flag, "--name" | "--section")
            || super::takes_value(root, flag, &positional).unwrap_or(false)
        {
            let value = inline.or_else(|| args.next().and_then(|v| v.to_str()));
            match flag {
                "--source" => source = value,
                "--section" => section = value,
                _ => (),
            }
        }
    }
    if shared_option.is_some() && matches!(positional.as_slice(), ["search" | "get", "disease", ..])
    {
        return shared_option;
    }
    match positional.as_slice() {
        ["list", "disease", ..] => Some(ErrorMessage::DiseaseHelp),
        ["disease", "drugs", ..] => Some(ErrorMessage::DiseaseLabelSearch),
        ["search", "disease", _, ..] if phenotype && !hpo_release => {
            Some(ErrorMessage::DiseasePhenotypeFilterRemoved)
        }
        ["search", "disease", ..] if matches!(source, Some("mondo" | "doid" | "mesh")) => {
            Some(ErrorMessage::DiseaseOntologySelector)
        }
        ["get", "disease", id, rest @ ..] => {
            let positional_section = rest.first().copied();
            let section = section.or(positional_section.filter(|_| !literal));
            get_message(id, source, section, positional_section).or(option)
        }
        _ => option,
    }
}

fn get_message(
    id: &str,
    source: Option<&str>,
    section: Option<&str>,
    positional_section: Option<&str>,
) -> Option<ErrorMessage> {
    if section == Some("genes") && source == Some("opentargets") {
        return Some(ErrorMessage::DiseaseOpenTargetsRemoved);
    }
    if section == Some("survival") && source != Some("seer") {
        return Some(ErrorMessage::DiseaseSite);
    }
    if let Some(retired) = section.and_then(|s| super::find(SECTIONS, s)) {
        return Some(retired);
    }
    let validity = section
        .or(positional_section)
        .is_some_and(|word| word.eq_ignore_ascii_case(DiseaseSection::GeneValidity.as_str()));
    // An ID in its PURL spelling, such as MONDO_0005105, is read as its CURIE when decoded.
    (crate::grammar::obo_curie(id)
        .parse::<biodata::Curie>()
        .is_err()
        && source != Some("seer")
        && !validity)
        .then_some(ErrorMessage::DiseaseName)
}
