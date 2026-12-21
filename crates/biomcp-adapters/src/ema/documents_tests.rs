//! Synthetic EMA medicine-page HTML checks for document link, date and host rules.
use super::links::resolve_ema_pdf_url;
use super::{DocumentKind, parse_medicine_page};
use biodata::{PublisherDate, Text};

#[test]
fn parses_product_information_and_initial_opinion_from_ema_html() {
    let html = r#"
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="product-information" class="bcl-file">
        <h5 class="file-title">Darzalex : EPAR - Product Information</h5>
        <div class="file-language-item">
          <p lang="en"><a href="/en/documents/product-information/darzalex-epar-product-information_en.pdf">English</a></p>
          <div class="dates-metadata">
            <small class="first-published"><time datetime="2016-05-27T00:00:00Z">27/05/2016</time></small>
            <small class="last-updated"><time datetime="2026-07-21T15:24:00Z">21/07/2026</time></small>
          </div>
        </div>
        <div class="file-translations">
          <div class="file-language-item">
            <p lang="fr"><a href="/fr/documents/product-information/darzalex-epar-product-information_fr.pdf">French</a></p>
          </div>
        </div>
      </div>
    </div>
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="smop-initial" class="bcl-file">
        <h5 class="file-title">CHMP summary of opinion for Darzalex</h5>
        <div class="file-metadata-row reference-number"><span class="value">EMA/CHMP/174469/2016</span></div>
        <div class="file-language-item">
          <p lang="en"><a href="/en/documents/smop-initial/chmp-summary-opinion-darzalex_en.pdf">English</a></p>
          <div class="dates-metadata">
            <small class="first-published"><time datetime="2016-04-01T02:00:00Z">01/04/2016</time></small>
          </div>
        </div>
      </div>
    </div>"#;
    let mapped = parse_medicine_page(None, html, Some("Authorised"), None);
    assert!(
        mapped.problems.is_empty(),
        "valid medicine page should report no problems"
    );
    let docs = mapped.value;
    let pi = docs
        .product_information
        .expect("expected product information link");
    assert_eq!(
        pi.url.as_str(),
        "https://www.ema.europa.eu/en/documents/product-information/darzalex-epar-product-information_en.pdf",
        "expected resolved English PI URL"
    );
    assert_eq!(
        pi.stated_date()
            .and_then(PublisherDate::date)
            .map(|d| d.to_string())
            .as_deref(),
        Some("2026-07-21"),
        "expected last_updated date to win over first_published"
    );
    let op = docs
        .opinion_summary
        .expect("expected initial summary of opinion link");
    assert_eq!(
        op.kind,
        DocumentKind::SummaryOfOpinion,
        "expected positive/initial summary kind"
    );
    assert_eq!(
        op.reference().map(Text::as_str),
        Some("EMA/CHMP/174469/2016"),
        "expected EMA reference number"
    );
}

#[test]
fn classifies_refusal_summary_and_ignores_other_document_types() {
    let html = r#"
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="assessment-report" class="bcl-file">
        <h5 class="file-title">Refusal public assessment report</h5>
        <div class="file-language-item">
          <p lang="en"><a href="/en/documents/assessment-report/turalio-refusal_en.pdf">English</a></p>
        </div>
      </div>
    </div>
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="smop-initial" class="bcl-file">
        <h5 class="file-title">Questions and answers on the refusal of the marketing authorisation for Turalio</h5>
        <div class="file-metadata-row reference-number"><span class="value">EMA/336104/2020</span></div>
        <div class="file-language-item">
          <p lang="en"><a href="/en/documents/smop-initial/questions-answers-refusal-turalio_en.pdf">English</a></p>
          <div class="dates-metadata">
            <small class="first-published"><time datetime="2020-06-26T12:00:00Z">26/06/2020</time></small>
          </div>
        </div>
      </div>
    </div>"#;
    let docs = parse_medicine_page(None, html, Some("Refused"), None).value;
    assert!(
        docs.product_information.is_none(),
        "refused medicine should not report product information"
    );
    let op = docs.opinion_summary.expect("expected refusal summary link");
    assert_eq!(
        op.kind,
        DocumentKind::RefusalSummary,
        "expected refusal summary classification"
    );
}

#[test]
fn rejects_off_host_pdf_links() {
    let html = r#"
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="product-information" class="bcl-file">
        <h5 class="file-title">Injected</h5>
        <div class="file-language-item">
          <p lang="en"><a href="https://evil.example/en/documents/fake_en.pdf">English</a></p>
        </div>
      </div>
    </div>"#;
    let docs = parse_medicine_page(None, html, Some("Authorised"), None).value;
    assert!(
        docs.product_information.is_none(),
        "off-host PDF links must be ignored"
    );
    assert!(
        resolve_ema_pdf_url("https://www.ema.europa.eu.evil.example/fake_en.pdf").is_none(),
        "a host that only begins with EMA's name must be ignored"
    );
}

#[test]
fn keeps_unparseable_datetime_attribute_as_source_text() {
    let html = r#"
    <div class="mt-4 ema-file-wrapper">
      <div data-ema-document-type="product-information" class="bcl-file">
        <h5 class="file-title">Example : EPAR - Product Information</h5>
        <div class="file-language-item">
          <p lang="en"><a href="/en/documents/product-information/example_en.pdf">English</a></p>
          <div class="dates-metadata">
            <small class="last-updated"><time datetime="not-a-date"></time></small>
          </div>
        </div>
      </div>
    </div>"#;
    let pi = parse_medicine_page(None, html, Some("Authorised"), None)
        .value
        .product_information
        .expect("expected product information link");
    let date = pi.stated_date().expect("unparseable datetime must be kept");
    assert_eq!(date.date(), None, "unparseable date has no parsed calendar");
    assert_eq!(
        date.source_text(),
        Some("not-a-date"),
        "unparseable datetime text must be preserved"
    );
}
