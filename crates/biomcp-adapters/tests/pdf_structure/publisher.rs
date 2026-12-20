//! A synthetic page with a compressed stream length.
use super::{page_bodies, page_content};

// Object 4 uses a length in object stream 7, following a different member.
// Build the cross-reference stream independently of the member index.
pub(super) fn compressed(
    index: &str,
    value: &str,
    container: u8,
    slot: u8,
    generation: u8,
) -> Vec<u8> {
    with_first_member("10 ", index, value, container, slot, generation)
}

pub(super) fn with_first_member(
    first: &str,
    index: &str,
    value: &str,
    container: u8,
    slot: u8,
    generation: u8,
) -> Vec<u8> {
    let mut bodies = page_bodies();
    let content = page_content();
    let length = content.len();
    let font = bodies.pop();
    bodies.truncate(3);
    bodies
        .push(format!("<< /Length 6 {generation} R >>\nstream\n{content}\nendstream").into_bytes());
    bodies.extend(font);
    let mut file = b"%PDF-1.7\n".to_vec();
    let mut rows = vec![0, 0, 0, 0, 0, 255, 255];
    let normal = |rows: &mut Vec<u8>, offset: usize| {
        rows.push(1);
        // The file is small, so the low four of the eight bytes hold the offset.
        rows.extend(offset.to_be_bytes().into_iter().skip(4));
        rows.extend([0, 0]);
    };
    for (i, body) in bodies.iter().enumerate() {
        normal(&mut rows, file.len());
        file.extend(format!("{} 0 obj\n", i + 1).bytes());
        file.extend(body);
        file.extend(b"\nendobj\n");
    }
    rows.extend([2, 0, 0, 0, container, 0, slot]);
    normal(&mut rows, file.len());
    let held = format!("{index}{first}{}", value.replace('L', &length.to_string()));
    file.extend(format!("7 0 obj\n<< /Type /ObjStm /First {} /N 2 /Length {} >>\nstream\n{held}\nendstream\nendobj\n", index.len(), held.len()).bytes());
    let at = file.len();
    normal(&mut rows, at);
    rows.extend([2, 0, 0, 0, 7, 0, 0]);
    file.extend(
        format!(
            "8 0 obj\n<< /Type /XRef /Size 10 /Root 1 0 R /W [1 4 2] /Length {} >>\nstream\n",
            rows.len()
        )
        .bytes(),
    );
    file.extend(rows);
    file.extend(format!("\nendstream\nendobj\nstartxref\n{at}\n%%EOF\n").bytes());
    file
}

fn ordinary(value: &str) -> String {
    let mut bodies = page_bodies();
    bodies.push(value.as_bytes().to_vec());
    bodies.push(b"<< /Length 6 0 R >>\nstream\nBT\nendstream".to_vec());
    bodies.push(b"900".to_vec());
    String::from_utf8_lossy(&super::raw_pdf(&bodies, super::as_written)).into_owned()
}

fn start(file: &[u8]) -> usize {
    file.windows(6)
        .rposition(|w| w == b"\nxref\n")
        .map_or(0, |at| at + 1)
}

#[test]
fn only_the_in_use_generation_can_supply_a_length() {
    let file = ordinary("2");
    super::readable(file.as_bytes());
    let other = file.replace("8 0 obj", "6 5 obj").replace("6 0 R", "6 5 R");
    assert!(super::damaged(other.as_bytes()), "different generation");
    let prev = start(file.as_bytes());
    let mut freed = file.replace("8 0 obj", "6 0 obj");
    let at = freed.len();
    freed += &format!(
        "xref\n6 1\n0000000000 00001 f\r\ntrailer\n<< /Size 9 /Root 1 0 R /Prev {prev} >>\nstartxref\n{at}\n%%EOF\n"
    );
    super::unsupported(freed.as_bytes());

    let mut bodies = page_bodies();
    bodies.push(b"2".to_vec());
    bodies.push(b"<< /Length 6 0 R >>\nstream\nBT\nendstream".to_vec());
    bodies
        .push(b"<< /Type /ObjStm /N 1 /First 4 /Length 7 >>\nstream\n6 0 900\nendstream".to_vec());
    let file = String::from_utf8_lossy(&super::raw_pdf(&bodies, super::as_written)).into_owned();
    let offset = file.find("6 0 obj").expect("length");
    let newer = file.replace("6 0 obj", "6 1 obj").replace(
        &format!("{offset:010} 00000 n"),
        &format!("{offset:010} 00001 n"),
    );
    assert!(
        super::damaged(newer.as_bytes()),
        "unlisted member and wrong generation"
    );
    super::unsupported(file.as_bytes());
    super::unsupported(ordinary(&format!("{}2", " ".repeat(1024))).as_bytes());
    let trailing = format!("2\nendobj\n{}", " ".repeat(1024));
    super::unsupported(ordinary(&trailing).as_bytes());
    // qpdf writes comments like these after a length, so ordinary notes must fit the bound.
    let noted = "2\nendobj\n\n%% Contents for page 3\n%% Original object ID: 12 0\n7 0 obj\nnull";
    super::readable(ordinary(noted).as_bytes());
}

#[test]
fn a_hybrid_section_cannot_lead_past_a_newer_deletion() {
    // lopdf follows nothing from a section /XRefStm names. Following its /Prev reached the old
    // length before the section that frees it, so a stream lopdf empties read as complete text
    // (1610 third review).
    let mut file = ordinary("2").into_bytes();
    let stream = String::from_utf8_lossy(&file)
        .find("7 0 obj")
        .expect("stream");
    let listed = format!("7 1\n{stream:010} 00000 n\r\ntrailer\n<< /Size 10 /Root 1 0 R");
    let base = start(&file);
    let freed = file.len();
    file.extend(format!("xref\n6 1\n0000000000 00001 f\r\n{listed} /Prev {base} >>\n").bytes());
    let hybrid = file.len();
    file.extend(format!("9 0 obj\n<< /Type /XRef /Size 10 /Root 1 0 R /Prev {base} /W [1 4 2] /Index [9 1] /Length 7 >>\nstream\n\u{1}").bytes());
    file.extend(hybrid.to_be_bytes().into_iter().skip(4));
    file.extend(b"\0\0\nendstream\nendobj\n");
    let at = file.len();
    file.extend(
        format!("xref\n{listed} /Prev {freed} /XRefStm {hybrid} >>\nstartxref\n{at}\n%%EOF\n")
            .bytes(),
    );
    super::unsupported(&file);
}

#[test]
fn rewritten_ordinary_length_is_unsupported() {
    let mut file = ordinary("2");
    let prev = start(file.as_bytes());
    let length = file.len();
    file += "6 0 obj\n5\nendobj\n";
    let stream = file.len();
    file += "7 0 obj\n<< /Length 6 0 R >>\nstream\nBT ET\nendstream\nendobj\n";
    let at = file.len();
    file += &format!(
        "xref\n6 2\n{length:010} 00000 n\r\n{stream:010} 00000 n\r\ntrailer\n<< /Root 1 0 R /Size 9 /Prev {prev} >>\nstartxref\n{at}\n%%EOF\n"
    );
    super::unsupported(file.as_bytes());
}

#[test]
fn a_compressed_length_needs_one_definition_across_sections() {
    let base = compressed("9 0 6 3 ", "L", 7, 1, 0);
    let prev = base
        .windows(7)
        .position(|w| w == b"8 0 obj")
        .expect("xref stream");
    let mut rewritten = base.clone();
    let container = rewritten.len();
    let held = format!("6 0 {}", page_content().len());
    rewritten.extend(format!("10 0 obj\n<< /Type /ObjStm /N 1 /First 4 /Length {} >>\nstream\n{held}\nendstream\nendobj\n",held.len()).bytes());
    let at = rewritten.len();
    rewritten.extend(format!("11 0 obj\n<< /Type /XRef /Size 12 /Root 1 0 R /Prev {prev} /W [1 4 2] /Index [6 1 10 2] /Length 21 >>\nstream\n").bytes());
    rewritten.extend([2, 0, 0, 0, 10, 0, 0]);
    for offset in [container, at] {
        rewritten.push(1);
        rewritten.extend(offset.to_be_bytes().into_iter().skip(4));
        rewritten.extend([0, 0]);
    }
    rewritten.extend(format!("\nendstream\nendobj\nstartxref\n{at}\n%%EOF\n").bytes());
    super::unsupported(&rewritten);

    let mut hybrid = base;
    let at = hybrid.len();
    hybrid.extend(format!("xref\n6 1\n0000000000 00000 f\r\ntrailer\n<< /Size 10 /Root 1 0 R /XRefStm {prev} >>\nstartxref\n{at}\n%%EOF\n").bytes());
    super::unsupported(&hybrid);

    let mut old = page_bodies();
    old[4].extend(b"\nendobj\n7 0 obj\nnull");
    let initial = super::raw_pdf(&old, |bytes, offsets| {
        let mut entries = super::as_written(bytes, offsets);
        // Reserve 6 as a free number by listing object 7 after the page.
        entries.push((
            7,
            bytes
                .windows(7)
                .position(|w| w == b"7 0 obj")
                .expect("object 7"),
        ));
        entries
    });
    let table = start(&initial);
    let mut reused = initial;
    let at = reused.len();
    reused.extend(
        b"8 0 obj\n<< /Type /ObjStm /N 1 /First 4 /Length 5 >>\nstream\n6 0 2\nendstream\nendobj\n",
    );
    let stream = reused.len();
    reused.extend(b"9 0 obj\n<< /Length 6 0 R >>\nstream\nBT\nendstream\nendobj\n");
    let xref = reused.len();
    reused.extend(format!("10 0 obj\n<< /Type /XRef /Size 11 /Root 1 0 R /Prev {table} /W [1 4 2] /Index [6 1 8 3] /Length 28 >>\nstream\n").bytes());
    reused.extend([2, 0, 0, 0, 8, 0, 0]);
    for offset in [at, stream, xref] {
        reused.push(1);
        reused.extend(offset.to_be_bytes().into_iter().skip(4));
        reused.extend([0, 0]);
    }
    reused.extend(format!("\nendstream\nendobj\nstartxref\n{xref}\n%%EOF\n").bytes());
    super::readable(&reused);
}

#[test]
fn a_number_free_in_an_older_revision_may_hold_a_length() {
    let mut file = String::from_utf8_lossy(&super::raw_pdf(&page_bodies(), super::as_written))
        .replace("xref\n", "xref\n9 1\n0000000000 00000 f\r\n");
    let prev = file.find("xref\n").expect("table");
    file = file.replace(
        &format!("start{}", &file[file.rfind("xref\n").expect("start")..]),
        &format!("startxref\n{prev}\n%%EOF\n"),
    );
    super::readable(file.as_bytes());
    let length = file.len();
    file += "9 0 obj\n2\nendobj\n";
    let stream = file.len();
    file += "10 0 obj\n<< /Length 9 0 R >>\nstream\nBT\nendstream\nendobj\n";
    let at = file.len();
    file += &format!(
        "xref\n9 2\n{length:010} 00000 n\r\n{stream:010} 00000 n\r\ntrailer\n<< /Root 1 0 R /Size 11 /Prev {prev} >>\nstartxref\n{at}\n%%EOF\n"
    );
    super::readable(file.as_bytes());
}
