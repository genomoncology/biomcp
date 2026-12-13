//! Project the protocol modules while retaining field and row problems.
use super::{Detail, Outcomes, Protocol, RawDate, Sponsor, posted};
use crate::mapped::Problems;
use biodata::{
    TrialIntervention, TrialOutcome, TrialOutcomeKind, TrialProtocol, TrialProtocolSummary,
};
use biomcp_types::Source;

impl Protocol {
    pub(super) fn detail(mut self) -> Detail {
        let mut refusals = crate::Refusal::None;
        let mut problems = Problems {
            source: Source::ClinicalTrialsGov,
            record: crate::mapped::record(self.identification_module.nct_id),
            list: Vec::new(),
        };
        let arms = problems.field(
            "armsInterventionsModule",
            self.arms_interventions_module.take(),
        );
        let (arm_rows, interventions) = arms.map_or_else(
            || (Box::default(), Box::default()),
            |arms| arms.rows(&mut problems, &mut refusals),
        );
        let (locations, contacts, officials) = problems
            .field(
                "contactsLocationsModule",
                self.contacts_locations_module.take(),
            )
            .map_or_else(
                || (Box::default(), Box::default(), Box::default()),
                |sites| sites.rows(&mut problems, &mut refusals),
            );
        let card = self.card(&interventions, &mut problems);
        Detail {
            results: Box::default(),
            references: problems
                .field("referencesModule", self.references_module)
                .map_or_else(Box::default, |r| r.rows(&mut problems, &mut refusals)),
            documents: Box::default(),
            locations,
            contacts,
            officials,
            card,
            nct_id: self.identification_module.nct_id,
            eligibility: problems
                .field("eligibilityModule", self.eligibility_module)
                .map(|v| v.mapped(&mut problems)),
            outcomes: problems
                .field("outcomesModule", self.outcomes_module)
                .map_or_else(Box::default, |o| o.rows(&mut problems, &mut refusals)),
            problems: problems.list,
            arms: arm_rows,
            interventions,
            refusals,
            document_refusals: crate::Refusal::None,
        }
    }
    /// Fields are read in the order their problems were always reported.
    fn card(
        &mut self,
        interventions: &[TrialIntervention],
        problems: &mut Problems,
    ) -> TrialProtocol {
        let status = problems
            .field("statusModule", self.status_module.take())
            .unwrap_or_default();
        let results_first_posted = RawDate::field(
            "resultsFirstPostDateStruct",
            status.results_first_post_date_struct,
            problems,
        )
        .map(|d| d.date);
        let why_stopped = posted::why_stopped(status.why_stopped, problems);
        let design = problems
            .field("designModule", self.design_module.take())
            .unwrap_or_default();
        let enrollment = problems
            .field("enrollmentInfo", design.enrollment_info)
            .and_then(|e| e.mapped(problems));
        let updated = RawDate::field(
            "lastUpdatePostDateStruct",
            status.last_update_post_date_struct,
            problems,
        );
        let id = self.identification_module.nct_id;
        let secondary_ids = Some(self.identification_module.secondary_ids(problems));
        let summary = {
            let mut record = TrialProtocolSummary::default();
            record.url = Some(format!("https://clinicaltrials.gov/study/{id}").into());
            record.title = problems
                .required_native_text("briefTitle", self.identification_module.brief_title.take());
            record.acronym =
                problems.native_text("acronym", self.identification_module.acronym.take());
            record.official_title = problems.native_text(
                "officialTitle",
                self.identification_module.official_title.take(),
            );
            record.status = problems.required_native_text("overallStatus", status.overall_status);
            record.why_stopped = why_stopped;
            record.phases = problems.native_texts("phases", design.phases);
            record.primary_purpose = problems
                .field("designInfo", design.design_info)
                .and_then(|d| problems.native_text("designInfo.primaryPurpose", d.primary_purpose));
            record.updated = updated.as_ref().map(|date| date.date.clone());
            record
        };
        let study_type = problems.required_native_text("studyType", design.study_type);
        let (conditions, sponsor) = self.conditions_and_sponsor(problems);
        {
            let mut record = TrialProtocol::new(id.into(), {
                let mut record = summary;
                record.sponsor = sponsor;
                record.start =
                    RawDate::field("startDateStruct", status.start_date_struct, problems);
                record.primary_completion = RawDate::field(
                    "primaryCompletionDateStruct",
                    status.primary_completion_date_struct,
                    problems,
                );
                record
            });
            record.secondary_ids = secondary_ids;
            record.study_type = study_type;
            record.enrollment = enrollment;
            record.conditions = conditions;
            record.interventions = interventions
                .iter()
                .filter_map(|v| v.name.clone())
                .collect();
            record.completion = RawDate::field(
                "completionDateStruct",
                status.completion_date_struct,
                problems,
            );
            record.updated_kind = updated.as_ref().and_then(|date| date.kind);
            record.updated_unlisted_kind = updated.and_then(|date| date.unlisted_kind);
            record.results_first_posted = results_first_posted;
            record.brief_summary = problems
                .field("descriptionModule", self.description_module.take())
                .and_then(|d| problems.field("briefSummary", d.brief_summary));
            record
        }
    }
}
impl Protocol {
    fn conditions_and_sponsor(
        &mut self,
        problems: &mut Problems,
    ) -> (Box<[Box<str>]>, Option<Box<str>>) {
        let conditions = problems
            .field("conditionsModule", self.conditions_module.take())
            .map_or_else(Box::default, |v| {
                problems.native_texts("conditions", v.conditions)
            });
        let sponsor = problems
            .field(
                "sponsorCollaboratorsModule",
                self.sponsor_collaborators_module.take(),
            )
            .and_then(|s| s.name(problems));
        (conditions, sponsor)
    }
}
impl Sponsor {
    fn name(self, problems: &mut Problems) -> Option<Box<str>> {
        problems
            .field("leadSponsor", self.lead_sponsor)
            .and_then(|s| problems.native_text("leadSponsor.name", s.name))
    }
}
impl Outcomes {
    fn rows(self, problems: &mut Problems, refusals: &mut crate::Refusal) -> Box<[TrialOutcome]> {
        use TrialOutcomeKind::{Other, Primary, Secondary};
        [
            (Primary, "primaryOutcomes", self.primary_outcomes),
            (Secondary, "secondaryOutcomes", self.secondary_outcomes),
            (Other, "otherOutcomes", self.other_outcomes),
        ]
        .map(|(kind, field, rows)| {
            let rows = super::super::refusals::records(problems, refusals, field, rows);
            (kind, rows)
        })
        .into_iter()
        .flat_map(|(kind, rows)| rows.into_vec().into_iter().map(move |v| (kind, v)))
        .map(|(kind, v)| {
            let mut record = TrialOutcome::new(kind);
            record.measure = problems.required_native_text("outcomes.measure", v.measure);
            record.description = problems.field("outcomes.description", v.description);
            record.time_frame = problems.native_text("outcomes.timeFrame", v.time_frame);
            record
        })
        .collect()
    }
}
