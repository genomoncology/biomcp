//! BioMCP's PDF reader on small PDFs written byte by byte: before lopdf loads a document, every
//! object its tables list is measured, so a table or object stream that lists one object many
//! times, a document holding more than lopdf may build, or a damaged file is refused, and a
//! damaged file is reported as damaged (1068).
#[path = "pdf_structure/publisher.rs"]
mod publisher;
use biomcp_adapters::pdf::embedded;
use biomcp_types::{PdfTextState, Reason};
use lopdf::{Stream, dictionary};
use publisher::{compressed, with_first_member};

const SENTENCE: &str = "There is a risk of serious infections in patients treated with the drug.";

fn read(bytes: &[u8]) -> Result<biomcp_adapters::pdf::Embedded, Reason> {
    embedded(bytes, 100, &|| false)
}

/// What the page draws.
fn page_content() -> String {
    format!("BT /F1 9 Tf 72 700 Td ({SENTENCE}) Tj ET")
}

/// The bodies of a one-page PDF that draws [`SENTENCE`] in Helvetica, objects 1 to 5.
fn page_bodies() -> Vec<Vec<u8>> {
    let content = page_content();
    [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R \
         /Resources << /Font << /F1 5 0 R >> >> >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ]
    .map(String::into_bytes)
    .to_vec()
}

/// A PDF written byte by byte, so its table can list what lopdf's writer never would. Object
/// `n` is `bodies[n - 1]`; `listed` maps the file so far and each object's offset to the
/// table's entries, object number and offset.
fn raw_pdf(
    bodies: &[Vec<u8>],
    listed: impl FnOnce(&[u8], &[usize]) -> Vec<(usize, usize)>,
) -> Vec<u8> {
    raw_after(b"%PDF-1.7\n".to_vec(), bodies, listed)
}

fn raw_after(
    mut out: Vec<u8>,
    bodies: &[Vec<u8>],
    listed: impl FnOnce(&[u8], &[usize]) -> Vec<(usize, usize)>,
) -> Vec<u8> {
    let mut offsets = Vec::new();
    for (index, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", index + 1).bytes());
        out.extend(body);
        out.extend(b"\nendobj\n");
    }
    let entries: std::collections::BTreeMap<usize, usize> =
        listed(&out, &offsets).into_iter().collect();
    let size = entries.keys().max().map_or(1, |number| number + 1);
    let xref = out.len();
    out.extend(format!("xref\n0 {size}\n").bytes());
    for number in 0..size {
        let entry = entries.get(&number).map_or_else(
            || "0000000000 65535 f\r\n".to_owned(),
            |offset| format!("{offset:010} 00000 n\r\n"),
        );
        out.extend(entry.bytes());
    }
    out.extend(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").bytes(),
    );
    out
}

/// Whether the reader refuses `bytes` as a damaged file, read but not too large or garbled.
fn damaged(bytes: &[u8]) -> bool {
    read(bytes).is_ok_and(|read| read.state == PdfTextState::Damaged)
}

/// Each object listed once, at its own offset.
fn as_written(_: &[u8], offsets: &[usize]) -> Vec<(usize, usize)> {
    offsets
        .iter()
        .enumerate()
        .map(|(index, offset)| (index + 1, *offset))
        .collect()
}

#[test]
fn a_table_listing_one_object_many_times_is_refused_before_loading() {
    // lopdf parses every entry at its offset. 200 entries at one 4 MB array took 17 s and
    // 50 GB; here 1,000 entries at a 200 KB array would build 100 million objects.
    let mut bodies = page_bodies();
    bodies.push(format!("[{}]", "0 ".repeat(100_000)).into_bytes());
    let fine = read(&raw_pdf(&bodies, as_written)).expect("readable PDF");
    assert_eq!(fine.state, PdfTextState::Text, "the PDF built here reads");
    let repeated = raw_pdf(&bodies, |_, offsets| {
        let mut listed = as_written(&[], offsets);
        listed.extend((7..1007).map(|number| (number, offsets[5])));
        listed
    });
    assert!(damaged(&repeated), "refused as damaged");
    // An entry inside another object's string parses that object's rest again.
    bodies.push(format!("(7 0 obj [{}])", "0 ".repeat(100_000)).into_bytes());
    let inside = raw_pdf(&bodies, |file, offsets| {
        let mut listed = as_written(&[], offsets);
        let nested = file
            .windows(8)
            .rposition(|w| w == b"(7 0 obj")
            .expect("nested header");
        listed.push((8, nested + 1));
        listed
    });
    assert!(damaged(&inside));
}

/// An object stream, object 6, holding a 200 KB array that its index lists `times` times.
fn object_stream_pdf(times: usize, kind: &str) -> Vec<u8> {
    let index: String = (10..10 + times)
        .map(|number| format!("{number} 0 "))
        .collect();
    let content = format!("{index}[{}]", "0 ".repeat(100_000));
    let mut bodies = page_bodies();
    bodies.push(
        format!(
            "<< /Type /{kind} /N {times} /First {} /Length {} >>\nstream\n{content}\nendstream",
            index.len(),
            content.len()
        )
        .into_bytes(),
    );
    raw_pdf(&bodies, as_written)
}

#[test]
fn an_object_stream_listing_one_object_many_times_is_refused_before_loading() {
    // 100 listings of one array in an object stream took 3 GB from 1,271 bytes.
    let fine = read(&object_stream_pdf(1, "ObjStm")).expect("readable PDF");
    assert_eq!(fine.state, PdfTextState::Text);
    assert!(damaged(&object_stream_pdf(1000, "ObjStm")));
    // lopdf reads names with their #xx escapes decoded, and so does the measuring.
    assert!(damaged(&object_stream_pdf(1000, "Obj#53tm")));
}

#[test]
fn documents_holding_too_much_for_lopdf_to_build_are_refused_before_loading() {
    // Over a million objects, or 18 MiB of object streams.
    let mut bodies = page_bodies();
    bodies.push(format!("[{}]", "0 ".repeat(1 << 20)).into_bytes());
    let objects = read(&raw_pdf(&bodies, as_written)).expect("refused, not failed");
    assert_eq!(objects.state, PdfTextState::TooLarge);
    let mut bodies = page_bodies();
    for _ in 0..18 {
        let mut stream = Stream::new(dictionary! {}, vec![b' '; (1 << 20) - 16]);
        stream.compress().expect("compressible");
        let mut body = format!(
            "<< /Type /ObjStm /N 0 /First 0 /Filter /FlateDecode /Length {} >>\nstream\n",
            stream.content.len()
        )
        .into_bytes();
        body.extend(&stream.content);
        body.extend(b"\nendstream");
        bodies.push(body);
    }
    let streams = read(&raw_pdf(&bodies, as_written)).expect("refused, not failed");
    assert_eq!(streams.state, PdfTextState::TooLarge);
}

#[test]
fn a_damaged_file_is_refused_as_damaged_not_repaired() {
    let whole = raw_pdf(&page_bodies(), as_written);
    assert_eq!(
        read(&whole).expect("readable PDF").state,
        PdfTextState::Text
    );
    let cut = whole.get(..whole.len() / 2).expect("half");
    assert!(damaged(cut), "a file cut short is damaged");
    let (head, rest) = whole.split_at(b"%PDF-1.7\n".len());
    let shifted = [head, b"0000".as_slice(), rest].concat();
    assert!(
        damaged(&shifted),
        "a table whose offsets miss their objects is not repaired"
    );
}

#[test]
fn a_chain_of_too_many_cross_reference_sections_is_refused() {
    let written = raw_pdf(&page_bodies(), as_written);
    let table = written
        .windows(6)
        .rposition(|w| w == b"\nxref\n")
        .expect("table")
        + 1;
    let end = written
        .windows(9)
        .rposition(|w| w == b"startxref")
        .expect("startxref");
    let (mut file, mut previous) = (written.get(..end).expect("head").to_vec(), table);
    for _ in 0..40 {
        let at = file.len();
        let section = format!(
            "xref\n0 1\n0000000000 65535 f\r\ntrailer\n<< /Size 6 /Root 1 0 R /Prev {previous} >>\n"
        );
        file.extend(section.bytes());
        previous = at;
    }
    file.extend(format!("startxref\n{previous}\n%%EOF\n").bytes());
    let read = read(&file).expect("refused, not failed");
    assert_eq!(read.state, PdfTextState::TooLarge);
}

#[test]
fn a_file_whose_end_names_two_tables_is_damaged() {
    // lopdf takes `startxref` from just before the last `%%EOF`; a second table named after it
    // once made the measuring check a harmless table while lopdf loaded an attack (1068).
    let mut file = raw_pdf(&page_bodies(), as_written);
    assert_eq!(read(&file).expect("readable PDF").state, PdfTextState::Text);
    let table = file
        .windows(6)
        .rposition(|w| w == b"\nxref\n")
        .expect("table")
        + 1;
    file.extend(format!("startxref\n{table}\n").bytes());
    assert!(damaged(&file), "data after the last %%EOF");
    let padded = [raw_pdf(&page_bodies(), as_written), b"\n\0 \r\n".to_vec()].concat();
    assert_eq!(
        read(&padded).expect("readable PDF").state,
        PdfTextState::Text,
        "trailing space"
    );
}

#[test]
fn many_streams_sharing_one_length_object_are_measured_once_each() {
    // Each indirect /Length once searched the whole table: 200,000 such streams took 21 s.
    let mut bodies = page_bodies();
    bodies.push(b"2".to_vec());
    for _ in 0..20_000 {
        bodies.push(b"<< /Length 6 0 R >>\nstream\nBT\nendstream".to_vec());
    }
    let read = read(&raw_pdf(&bodies, as_written)).expect("readable PDF");
    assert_eq!(read.state, PdfTextState::Text);
}

#[test]
fn maps_past_the_budget_are_removed_without_being_expanded() {
    // 50,000 small maps that each expand to 4 MiB took 72 s when every one was expanded.
    let mut map = Stream::new(dictionary! {}, vec![b' '; (4 << 20) - 1]);
    map.compress().expect("compressible");
    let mut bodies = page_bodies();
    for index in 0..2_000 {
        let map_number = 7 + 2 * index;
        bodies.push(
            format!("<< /Type /Font /Subtype /Type0 /BaseFont /M /Encoding /Identity-H /ToUnicode {map_number} 0 R >>")
                .into_bytes(),
        );
        let mut body = format!(
            "<< /Filter /FlateDecode /Length {} >>\nstream\n",
            map.content.len()
        )
        .into_bytes();
        body.extend(&map.content);
        body.extend(b"\nendstream");
        bodies.push(body);
    }
    let read = read(&raw_pdf(&bodies, as_written)).expect("readable PDF");
    assert_eq!(read.state, PdfTextState::Text);
    assert!(read.text.as_str().contains(SENTENCE));
}

#[test]
fn a_length_object_a_newer_section_moves_into_an_object_stream_is_unsupported() {
    // An older table gives object 6, a stream's /Length, as 10; a newer cross-reference stream
    // places it in an object stream holding 400,000. lopdf takes the newer: many such streams
    // made it copy overlapping data, 2.48 GB from 925 KB (1068 fourth review). The data here
    // reads either way, so only the measuring can refuse it.
    let mut stream = b"<< /Length 6 0 R >>\nstream\n0123456789\nendstream\n".to_vec();
    stream.resize(stream.len() + 400_000 - 21, b'x');
    stream.extend(b"\nendstream");
    let held = "6 0 400000";
    let mut bodies = page_bodies();
    bodies.push(b"10".to_vec());
    bodies.push(stream);
    bodies.push(
        format!(
            "<< /Type /ObjStm /N 1 /First 4 /Length {} >>\nstream\n{held}\nendstream",
            held.len()
        )
        .into_bytes(),
    );
    readable(&raw_pdf(bodies.get(..7).expect("one length"), as_written));
    let written = raw_pdf(&bodies, as_written);
    // The table alone gives 10, but the load also holds the other object 6.
    unsupported(&written);
    let table = written
        .windows(6)
        .rposition(|w| w == b"\nxref\n")
        .expect("table")
        + 1;
    let end = written
        .windows(9)
        .rposition(|w| w == b"startxref")
        .expect("startxref");
    let mut file = written.get(..end).expect("head").to_vec();
    let at = file.len();
    let offset = u32::try_from(at).expect("small file").to_be_bytes();
    let mut rows = vec![2, 0, 0, 0, 8, 0, 0];
    rows.extend([1, offset[0], offset[1], offset[2], offset[3], 0, 0]);
    file.extend(
        format!(
            "9 0 obj\n<< /Type /XRef /Size 10 /W [1 4 2] /Index [6 1 9 1] /Prev {table} /Root 1 0 R /Length {} >>\nstream\n",
            rows.len()
        )
        .bytes(),
    );
    file.extend(&rows);
    file.extend(format!("\nendstream\nendobj\nstartxref\n{at}\n%%EOF\n").bytes());
    unsupported(&file);
}

fn readable(file: &[u8]) {
    assert!(
        read(file).is_ok_and(|result| {
            result.state == PdfTextState::Text && result.text.as_str().contains(SENTENCE)
        }),
        "page text survived"
    );
}

#[test]
fn padding_before_eof_may_push_startxref_outside_the_library_window() {
    let file = String::from_utf8(raw_pdf(&page_bodies(), as_written)).expect("ASCII");
    let padded = file.replace("\n%%EOF", "                 \n%%EOF");
    readable(padded.as_bytes());
    for bad in ["123", "startxref\n0", "%%EOF\njunk"] {
        let ambiguous = padded.replace("                 ", &format!("                 {bad}"));
        assert!(damaged(ambiguous.as_bytes()), "refused {bad}");
    }
    let trailing = format!("{padded}startxref\n0\n");
    assert!(damaged(trailing.as_bytes()), "no second table after EOF");
}

#[test]
fn a_valid_stream_dictionary_over_the_reader_limit_is_unsupported() {
    let mut bodies = page_bodies();
    bodies.push(
        format!(
            "<< /Note ({}) /Length 2 >>\nstream\nBT\nendstream",
            "x".repeat(65536)
        )
        .into_bytes(),
    );
    unsupported(&raw_pdf(&bodies, as_written));
}

#[test]
fn only_one_matching_definition_of_a_compressed_length_is_usable() {
    let index = "9 0 6 3 ";
    readable(&compressed(index, "L ", 7, 1, 0));
    for file in [
        compressed(index, "L", 7, 0, 0),
        compressed(index, "L", 4, 1, 0),
        compressed(index, "L", 7, 1, 1),
        compressed("6 0 6 3 ", "L", 7, 1, 0),
        compressed("9 0 6 0 ", "L", 7, 1, 0),
        compressed("9 0\0 6 3 ", "L", 7, 1, 0),
        compressed(index, "L 0 R", 7, 1, 0),
        compressed(index, "L 400000", 7, 1, 0),
        compressed(index, "400000", 7, 1, 0),
    ] {
        assert!(damaged(&file), "only an exact integer at the named slot");
    }
}

#[test]
fn resolving_a_compressed_length_also_charges_the_library_cache() {
    // The stream alone fits both limits. Holding a second parsed copy of
    // its array in the length lookup cache would exceed the object limit.
    let first = format!("[{}] ", "0 ".repeat(524_270));
    let index = format!("9 0 6 {} ", first.len());
    let file = with_first_member(&first, &index, "L", 7, 1, 0);
    assert_eq!(
        read(&file).expect("bounded refusal").state,
        PdfTextState::TooLarge
    );
}

fn unsupported(bytes: &[u8]) {
    assert!(
        read(bytes)
            .is_ok_and(|result| result.state == PdfTextState::Unsupported
                && result.text.as_str().is_empty()),
        "unsupported PDF with no text"
    );
}

#[test]
fn repeated_dictionary_names_keep_the_last_value() {
    let mut bodies = page_bodies();
    bodies.push(
        b"<< /Interpolate false /Interpolate false /Length 9 /L#65ngth 2 >>\nstream\nBT\nendstream"
            .to_vec(),
    );
    let file = String::from_utf8(raw_pdf(&bodies, as_written)).expect("ASCII");
    readable(
        file.replace("/Root 1 0 R", "/Root 1 0 R /Root 1 0 R")
            .as_bytes(),
    );
}

#[test]
fn empty_user_password_reads_and_a_required_password_is_unsupported() {
    use lopdf::{Document, EncryptionState, EncryptionVersion, Object, Permissions};
    for (legacy, user_password) in [(true, ""), (false, ""), (false, "required")] {
        let mut doc = Document::load_mem(&raw_pdf(&page_bodies(), as_written)).expect("plain PDF");
        doc.trailer.set(
            "ID",
            Object::Array(vec![Object::string_literal(vec![7; 16]); 2]),
        );
        let version = if legacy {
            EncryptionVersion::V1 {
                document: &doc,
                owner_password: "owner",
                user_password,
                permissions: Permissions::all(),
            }
        } else {
            EncryptionVersion::V2 {
                document: &doc,
                owner_password: "owner",
                user_password,
                key_length: 128,
                permissions: Permissions::all(),
            }
        };
        let state = EncryptionState::try_from(version).expect("supported protection");
        doc.encrypt(&state).expect("encrypted PDF");
        let mut out = Vec::new();
        doc.save_to(&mut out).expect("written PDF");
        if user_password.is_empty() {
            readable(&out);
            let end = out.windows(6).position(|w| w == b"endobj").expect("marker");
            out[end] = b'x';
            assert!(
                damaged(&out),
                "encrypted copies must stay within their own span"
            );
        } else {
            unsupported(&out);
        }
    }
}

#[test]
fn unlisted_first_object_counts_towards_the_load() {
    let prefix = format!("%PDF-1.7\n999 0 obj [{}]\nendobj\n", "/".repeat(1 << 20));
    let file = raw_after(prefix.into_bytes(), &page_bodies(), as_written);
    assert_eq!(read(&file).expect("bounded").state, PdfTextState::TooLarge);
}

#[test]
fn intermediate_filter_output_counts_even_when_final_output_is_empty() {
    let mut stream = Stream::new(dictionary! {}, vec![b' '; (1 << 20) - 16]);
    stream.compress().expect("flate");
    let mut twice = Stream::new(dictionary! {}, stream.content);
    twice.compress().expect("second flate");
    let mut body = format!("<< /Type /ObjStm /N 0 /First 0 /Filter [/FlateDecode /FlateDecode /ASCIIHexDecode] /Length {} >>\nstream\n",twice.content.len()).into_bytes();
    body.extend(twice.content);
    body.extend(b"\nendstream");
    let mut bodies = page_bodies();
    bodies.push(body.clone());
    readable(&raw_pdf(&bodies, as_written));
    bodies.extend(vec![body; 16]);
    assert_eq!(
        read(&raw_pdf(&bodies, as_written)).expect("bounded").state,
        PdfTextState::TooLarge
    );
}

#[test]
fn a_decode_parameter_lopdf_ignores_cannot_hide_an_object_stream_index() {
    // lopdf skips an array inside /DecodeParms, so it loads these two rows as they are, where
    // the index lists one array twice. With the predictor they hold one number. Listing a larger
    // array 20 times made lopdf copy 1.3 GB from 2.5 KB (1610 second review).
    let rows = [
        format!("\0{:123}", " 900 0%      \u{10}"),
        format!("\u{2}{:123}", "\n0 9 0 9 0 [/ \0/]"),
    ];
    let mut stream = Stream::new(dictionary! {}, rows.concat().into_bytes());
    stream.compress().expect("flate");
    let hex: String = stream
        .content
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mut states = Vec::new();
    for predictor in [
        "<< /Predictor 12 /Columns 123 >>",
        "[<< /Predictor 12 /Columns 123 >>]",
    ] {
        let mut bodies = page_bodies();
        bodies.push(
            format!(
                "<< /Type /ObjStm /N 1 /First 136 /Filter [/ASCIIHexDecode /FlateDecode] /DecodeParms [null {predictor}] /Length {} >>\nstream\n{hex}\nendstream",
                hex.len()
            )
            .into_bytes(),
        );
        states.push(read(&raw_pdf(&bodies, as_written)).expect("read").state);
    }
    assert_eq!(states, [PdfTextState::Text, PdfTextState::Damaged]);
}
