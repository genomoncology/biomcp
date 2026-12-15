use super::detail_raw as raw;
use biodata::{
    FaersDrug, FaersIdentifiers, FaersPatient, FaersReaction, FaersReport, FaersReportHead,
    FaersReporter, FaersSeriousness, ReportDate,
};
type Patient = (
    Option<FaersPatient>,
    Box<[FaersDrug]>,
    Box<[FaersReaction]>,
    super::Positions,
    Option<Box<str>>,
);
pub(super) fn report(mut r: raw::Report) -> crate::Mapped<super::positions::Report> {
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Faers,
        record: crate::mapped::record(&r.safetyreportid),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let seriousness = seriousness(&mut r, &mut problems);
    let raw_patient = problems.field("patient", r.patient);
    let (patient, drugs, reactions, positions, case_event_date) = match raw_patient {
        Some(p) => patient(p, &mut problems, &mut refusals),
        None => (
            None,
            Box::default(),
            Box::default(),
            super::Positions::default(),
            None,
        ),
    };
    let received_format = problems.field("receivedateformat", r.receivedateformat);
    let latest_received_format = problems.field("receiptdateformat", r.receiptdateformat);
    let transmitted_format = problems.field("transmissiondateformat", r.transmissiondateformat);
    let head = {
        let mut converted = FaersReportHead::new(r.safetyreportid);
        converted.report_version = problems.field("safetyreportversion", r.safetyreportversion);
        converted.received = problems
            .field("receivedate", r.receivedate)
            .map(|text| ReportDate::from_e2b(text, received_format.as_deref()));
        converted.received_format = received_format;
        converted.latest_received = problems
            .field("receiptdate", r.receiptdate)
            .map(|text| ReportDate::from_e2b(text, latest_received_format.as_deref()));
        converted.latest_received_format = latest_received_format;
        converted.transmitted = problems
            .field("transmissiondate", r.transmissiondate)
            .map(|text| ReportDate::from_e2b(text, transmitted_format.as_deref()));
        converted.transmitted_format = transmitted_format;
        converted.serious = problems.field("serious", r.serious).map(Into::into);
        converted.seriousness = seriousness;
        converted.patient = patient;
        converted.reporter = problems.field("primarysource", r.primarysource).map(|s| {
            let mut record = FaersReporter::default();
            record.qualification = problems
                .field("qualification", s.qualification)
                .map(Into::into);
            record.country = problems.field("reportercountry", s.reportercountry);
            record
        });
        converted.case_event_date = case_event_date;
        converted
    };
    let value = {
        let mut record = FaersReport::new(head);
        record.drugs = drugs;
        record.reactions = reactions;
        record
    };
    crate::Mapped {
        refusals,
        value: super::positions::Report {
            data: value,
            positions,
        },
        problems: problems.list,
    }
}
fn seriousness(
    r: &mut raw::Report,
    problems: &mut crate::mapped::Problems,
) -> Option<FaersSeriousness> {
    let seriousness = {
        let mut record = FaersSeriousness::default();
        record.death = problems
            .field("seriousnessdeath", r.seriousnessdeath.take())
            .map(Into::into);
        record.life_threatening = problems
            .field(
                "seriousnesslifethreatening",
                r.seriousnesslifethreatening.take(),
            )
            .map(Into::into);
        record.hospitalization = problems
            .field(
                "seriousnesshospitalization",
                r.seriousnesshospitalization.take(),
            )
            .map(Into::into);
        record.disability = problems
            .field("seriousnessdisabling", r.seriousnessdisabling.take())
            .map(Into::into);
        record.congenital_anomaly = problems
            .field(
                "seriousnesscongenitalanomali",
                r.seriousnesscongenitalanomali.take(),
            )
            .map(Into::into);
        record.other = problems
            .field("seriousnessother", r.seriousnessother.take())
            .map(Into::into);
        record
    };
    let has_flags = seriousness.death.is_some()
        || seriousness.life_threatening.is_some()
        || seriousness.hospitalization.is_some()
        || seriousness.disability.is_some()
        || seriousness.congenital_anomaly.is_some()
        || seriousness.other.is_some();
    has_flags.then_some(seriousness)
}

fn patient(
    p: raw::Patient,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Patient {
    let case_event_date = problems.field("patient.summary", p.summary).and_then(|s| {
        problems.field(
            "patient.summary.narrativeincludeclinical",
            s.narrativeincludeclinical,
        )
    });
    let patient = Some({
        let mut record = FaersPatient::default();
        record.age = age(problems, p.patientonsetage, p.patientonsetageunit);
        record.sex = problems
            .field("patient.patientsex", p.patientsex)
            .map(Into::into);
        record.weight = problems.field("patient.patientweight", p.patientweight);
        record
    });
    let (drugs, drug_positions) = problems.indexed_fields("patient.drug", p.drug, refusals);
    let drugs = drugs
        .into_vec()
        .into_iter()
        .map(|v| drug(v, problems))
        .collect();
    let (reactions, reaction_positions) =
        problems.indexed_fields("patient.reaction", p.reaction, refusals);
    let reactions = reactions
        .into_vec()
        .into_iter()
        .map(|v| {
            let mut record = FaersReaction::default();
            record.term = problems
                .source_field("patient.reaction.reactionmeddrapt", v.reactionmeddrapt)
                .map(biodata::SourceConcept::new);
            record.vocabulary_version = problems.field(
                "patient.reaction.reactionmeddraversionpt",
                v.reactionmeddraversionpt,
            );
            record.outcome = problems
                .field("patient.reaction.reactionoutcome", v.reactionoutcome)
                .map(Into::into);
            record
        })
        .collect();
    (
        patient,
        drugs,
        reactions,
        super::Positions {
            drugs: drug_positions,
            reactions: reaction_positions,
        },
        case_event_date,
    )
}
fn identifiers(r: raw::Identifiers, p: &mut crate::mapped::Problems) -> FaersIdentifiers {
    FaersIdentifiers {
        unii: p.optional_fields("unii", r.unii).map(Vec::into_boxed_slice),
        rxcui: p
            .optional_fields("rxcui", r.rxcui)
            .map(Vec::into_boxed_slice),
        product_ndc: p
            .optional_fields("product_ndc", r.product_ndc)
            .map(Vec::into_boxed_slice),
        package_ndc: p
            .optional_fields("package_ndc", r.package_ndc)
            .map(Vec::into_boxed_slice),
        spl_id: p
            .optional_fields("spl_id", r.spl_id)
            .map(Vec::into_boxed_slice),
        spl_set_id: p
            .optional_fields("spl_set_id", r.spl_set_id)
            .map(Vec::into_boxed_slice),
        application_number: p
            .optional_fields("application_number", r.application_number)
            .map(Vec::into_boxed_slice),
    }
}
fn drug(r: raw::Drug, p: &mut crate::mapped::Problems) -> FaersDrug {
    let start_date_format = p.field("drugstartdateformat", r.drugstartdateformat);
    let end_date_format = p.field("drugenddateformat", r.drugenddateformat);
    {
        let mut record = FaersDrug::default();
        record.product_name = p.field("medicinalproduct", r.medicinalproduct);
        record.role = p
            .field("drugcharacterization", r.drugcharacterization)
            .map(Into::into);
        record.indication = p.field("drugindication", r.drugindication);
        record.administration_route = p.field("drugadministrationroute", r.drugadministrationroute);
        record.authorization_number = p.field("drugauthorizationnumb", r.drugauthorizationnumb);
        record.batch_number = p.field("drugbatchnumb", r.drugbatchnumb);
        record.cumulative_dose = p.field("drugcumulativedosagenumb", r.drugcumulativedosagenumb);
        record.cumulative_dose_unit =
            p.field("drugcumulativedosageunit", r.drugcumulativedosageunit);
        record.dose_form = p.field("drugdosageform", r.drugdosageform);
        record.dosage_text = p.field("drugdosagetext", r.drugdosagetext);
        record.end_date = p
            .field("drugenddate", r.drugenddate)
            .map(|text| ReportDate::from_e2b(text, end_date_format.as_deref()));
        record.end_date_format = end_date_format;
        record.dose_interval_definition = p.field(
            "drugintervaldosagedefinition",
            r.drugintervaldosagedefinition,
        );
        record.dose_interval_unit_number =
            p.field("drugintervaldosageunitnumb", r.drugintervaldosageunitnumb);
        record.readministration_result =
            p.field("drugrecurreadministration", r.drugrecurreadministration);
        record.separate_dose_count = p.field("drugseparatedosagenumb", r.drugseparatedosagenumb);
        record.start_date = p
            .field("drugstartdate", r.drugstartdate)
            .map(|text| ReportDate::from_e2b(text, start_date_format.as_deref()));
        record.start_date_format = start_date_format;
        record.structured_dose = p.field("drugstructuredosagenumb", r.drugstructuredosagenumb);
        record.structured_dose_unit = p.field("drugstructuredosageunit", r.drugstructuredosageunit);
        record.treatment_duration = p.field("drugtreatmentduration", r.drugtreatmentduration);
        record.treatment_duration_unit =
            p.field("drugtreatmentdurationunit", r.drugtreatmentdurationunit);
        record.action_taken = p.field("actiondrug", r.actiondrug).map(Into::into);
        record.additional_information = p.field("drugadditional", r.drugadditional);
        record.identifiers = p
            .field("patient.drug.openfda", r.openfda)
            .map(|v| identifiers(v, p));
        record
    }
}

fn age(
    p: &mut crate::mapped::Problems,
    value: Option<crate::raw::Field<String>>,
    unit: Option<crate::raw::Field<Box<str>>>,
) -> Option<biodata::WithUnit<biodata::FiniteNumber, biodata::FaersAgeUnit>> {
    let unit = p
        .field("patient.patientonsetageunit", unit)
        .map(biodata::FaersAgeUnit::from);
    let raw = p.field("patient.patientonsetage", value)?;
    let value = p.optional(
        "patient.patientonsetage",
        Some(
            raw.parse::<f64>()
                .map_err(|_| ())
                .and_then(|n| biodata::FiniteNumber::try_from(n).map_err(|_| ())),
        ),
    )?;
    Some(biodata::WithUnit { value, unit })
}
