use super::raw;
use biodata::{MaudeDevice, MaudeNarrative, MaudeReport, MaudeReportHead, ReportDate};
pub(super) fn device(row: raw::Device, p: &mut crate::mapped::Problems) -> MaudeDevice {
    {
        let mut record = MaudeDevice::default();
        record.sequence = p.field("device_sequence_number", row.device_sequence_number);
        record.brand_name = p.field("brand_name", row.brand_name);
        record.generic_name = p.field("generic_name", row.generic_name);
        record.manufacturer = p.field("manufacturer_d_name", row.manufacturer_d_name);
        record.product_code = p.field("device_report_product_code", row.device_report_product_code);
        record.model_number = p.field("model_number", row.model_number);
        record.catalog_number = p.field("catalog_number", row.catalog_number);
        record.udi_di = p.field("udi_di", row.udi_di);
        record.udi_public = p.field("udi_public", row.udi_public);
        record.lot_number = p.field("lot_number", row.lot_number);
        record.device_operator = p.field("device_operator", row.device_operator);
        record.implant_flag = p.field("implant_flag", row.implant_flag);
        record.implanted = p
            .field("implant_date_year", row.implant_date_year)
            .map(|text| ReportDate::from_compact(text, 4));
        record.removal_flag = p.field("date_removed_flag", row.date_removed_flag);
        record.removed = p
            .field("date_removed_year", row.date_removed_year)
            .map(|text| ReportDate::from_compact(text, 4));
        record.device_age_text = p.field("device_age_text", row.device_age_text);
        record.expiration_date = p
            .field("expiration_date_of_device", row.expiration_date_of_device)
            .map(|text| ReportDate::from_compact(text, 8));
        record.availability = p.field("device_availability", row.device_availability);
        record.manufacturer_evaluation = p.field(
            "device_evaluated_by_manufacturer",
            row.device_evaluated_by_manufacturer,
        );
        record.device_event_id = p.field("device_event_key", row.device_event_key);
        record.received = p
            .field("date_received", row.date_received)
            .map(|text| ReportDate::from_compact(text, 8));
        record.other_id = p.field("other_id_number", row.other_id_number);
        record.combination_product_flag =
            p.field("combination_product_flag", row.combination_product_flag);
        record.third_party_service_flag =
            p.field("serviced_by_3rd_party_flag", row.serviced_by_3rd_party_flag);
        record
    }
}
pub(super) fn narrative(row: raw::Narrative, p: &mut crate::mapped::Problems) -> MaudeNarrative {
    {
        let mut record = MaudeNarrative::default();
        record.narrative_id = p.field("mdr_text_key", row.mdr_text_key);
        record.patient_sequence = p.field("patient_sequence_number", row.patient_sequence_number);
        record.kind_code = p.field("text_type_code", row.text_type_code);
        record.text = p.field("text", row.text);
        record
    }
}
pub(super) fn report(row: raw::Report) -> crate::Mapped<super::Report> {
    let mut p = crate::mapped::Problems {
        source: biomcp_types::Source::Maude,
        record: crate::mapped::record(&row.mdr_report_key),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let (devices, device_positions) = p.indexed_fields("device", row.devices, &mut refusals);
    let (narrative_rows, narrative_positions) =
        p.indexed_fields("mdr_text", row.narrative, &mut refusals);
    let head = {
        let mut record = MaudeReportHead::new(row.mdr_report_key);
        record.report_number = p.field("report_number", row.report_number);
        record.event_type = p.field("event_type", row.event_type);
        record.event_date = p
            .field("date_of_event", row.date_of_event)
            .map(|text| ReportDate::from_compact(text, 8));
        record.received = p
            .field("date_received", row.date_received)
            .map(|text| ReportDate::from_compact(text, 8));
        record.report_date = p
            .field("report_date", row.report_date)
            .map(|text| ReportDate::from_compact(text, 8));
        record.reported = p
            .field("date_report", row.date_report)
            .map(|text| ReportDate::from_compact(text, 8));
        record.reported_to_fda = p
            .field("date_report_to_fda", row.date_report_to_fda)
            .map(|text| ReportDate::from_compact(text, 8));
        record.reported_device_count =
            p.field("number_devices_in_event", row.number_devices_in_event);
        record.reported_patient_count =
            p.field("number_patients_in_event", row.number_patients_in_event);
        record
    };
    let value = {
        let mut record = MaudeReport::new(head);
        record.devices = devices
            .into_vec()
            .into_iter()
            .map(|v| device(v, &mut p))
            .collect();
        record.narrative = narrative_rows
            .into_vec()
            .into_iter()
            .map(|v| narrative(v, &mut p))
            .collect();
        record
    };
    crate::Mapped {
        refusals,
        value: super::Report {
            data: value,
            positions: super::Positions {
                devices: device_positions,
                narrative: narrative_positions,
            },
        },
        problems: p.list,
    }
}
