use biodata::{Markdown, SupplementFile, SupplementFileKind, Text};

use biomcp_decode::BadReply;
/// Each explicit JATS supplement declaration, before the bucket intersection, named by its exact
/// file reference; its kind comes from the declared media type, else the file suffix.
pub(super) fn read(
    xml: &str,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<SupplementFile>, BadReply> {
    let mut out = Vec::new();
    for item in super::blocks::descendants(xml, "supplementary-material")? {
        let label = label(item, problems)?;
        let caption = caption(item)?;
        let kind = mime(item)?;
        if let Some(href) = item.attr("xlink:href")? {
            push(
                &mut out,
                problems,
                &href,
                kind,
                label.clone(),
                caption.clone(),
            );
        }
        for media in super::blocks::descendants(item.0, "media")? {
            if let Some(href) = media.attr("xlink:href")? {
                let label = label.clone().or(self::label(media, problems)?);
                let caption = caption.clone().or(self::caption(media)?);
                push(
                    &mut out,
                    problems,
                    &href,
                    mime(media)?.or(kind),
                    label,
                    caption,
                );
            }
        }
    }
    Ok(out)
}
fn push(
    out: &mut Vec<SupplementFile>,
    problems: &mut crate::mapped::Problems,
    href: &str,
    kind: Option<SupplementFileKind>,
    label: Option<Text>,
    caption: Option<Markdown>,
) {
    let Some(name) = problems.optional("supplements.name", Some(crate::native_text::admit(href)))
    else {
        return;
    };
    out.push({
        let mut record = SupplementFile::new(name, kind.unwrap_or_else(|| suffix(href)));
        // The JATS body names the file, not its address in the archive's file list.
        record.label = label;
        record.caption = caption;
        record
    });
}
fn suffix(name: &str) -> SupplementFileKind {
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "xlsx" => SupplementFileKind::Xlsx,
        "csv" => SupplementFileKind::Csv,
        "tsv" => SupplementFileKind::Tsv,
        "txt" => SupplementFileKind::Txt,
        "pdf" => SupplementFileKind::Pdf,
        _ => SupplementFileKind::Other,
    }
}
fn label(
    item: crate::xml_element::Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Option<Text>, BadReply> {
    Ok(item
        .value(&["label"])?
        .filter(|v| !v.trim().is_empty())
        .and_then(|v| problems.optional("supplements.label", Some(crate::native_text::admit(&v)))))
}
fn caption(item: crate::xml_element::Element<'_>) -> Result<Option<Markdown>, BadReply> {
    let Some(caption) = item.child("caption")? else {
        return Ok(None);
    };
    if caption.text()?.trim().is_empty() {
        return Ok(None);
    }
    super::markdown(caption.0).map(Some)
}
fn mime(item: crate::xml_element::Element<'_>) -> Result<Option<SupplementFileKind>, BadReply> {
    let Some(top) = item.attr("mimetype")? else {
        return Ok(None);
    };
    let Some(sub) = item.attr("mime-subtype")? else {
        return Ok(Some(SupplementFileKind::Other));
    };
    let kind = match format!("{top}/{sub}").to_ascii_lowercase().as_str() {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
            SupplementFileKind::Xlsx
        }
        "text/csv" => SupplementFileKind::Csv,
        "text/tab-separated-values" => SupplementFileKind::Tsv,
        "text/plain" => SupplementFileKind::Txt,
        "application/pdf" => SupplementFileKind::Pdf,
        "application/octet-stream" | "binary/octet-stream" => return Ok(None),
        _ => SupplementFileKind::Other,
    };
    Ok(Some(kind))
}
