use std::io::{Cursor, Write};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

async fn extracted(data: &[u8], content_type: &str) -> String {
    Documents
        .extract(data.to_vec(), content_type)
        .await
        .unwrap()
}

fn docx(body: &str) -> Vec<u8> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let relations = r#"<Relationships xmlns="r"><Relationship Id="1" Type="http://schemas/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let document = format!(r#"<w:document xmlns:w="w"><w:body>{body}</w:body></w:document>"#);
    for (name, content) in [("_rels/.rels", relations), ("word/document.xml", &document)] {
        let options = SimpleFileOptions::default();
        archive.start_file(name, options).unwrap();
        archive.write_all(content.as_bytes()).unwrap();
    }
    archive.finish().unwrap().into_inner()
}

#[tokio::test]
async fn csv_rows_keep_their_cells() {
    let file = b"name,score\r\nada,99\r\n\r\n\"b,\"\"x\"\"\",,\"two\nlines\"\n\"q\"z,x\"y\n";
    assert_eq!(
        extracted(file, "text/csv; charset=utf-8").await,
        "name | score\nada | 99\n\nb,\"x\" |  | two\nlines\nqz | x\"y"
    );
}

/// The file was written by openpyxl, and the text is what the Python service extracted, less
/// cells that only hold a formula nobody has computed.
#[tokio::test]
async fn sheets_show_values_as_text() {
    let text = extracted(include_bytes!("fixtures/book.xlsx"), XLSX).await;
    assert_eq!(
        text,
        "# Data\ncity | pop | ok |  |  | \nlisbon | 545000 | True |  |  | \n | 0.1 | False |  |  | \n\
         \x20|  |  |  |  | \n2024-01-02 00:00:00 | 2024-01-02 03:04:05 | 12:30:00 | 1e+20 | -3.25 | \
         1 day, 2:00:00\n\n# Second & last\n | \n | a & b\n\n# Empty"
    );
}

#[tokio::test]
async fn paragraphs_of_the_body_are_joined() {
    let file = docx(
        r#"<w:p><w:pPr><w:t>no</w:t></w:pPr><w:r><w:t>hello</w:t></w:r></w:p>
        <w:p><w:r><w:t xml:space="preserve">tab</w:t><w:tab/><w:t>a &amp; b</w:t><w:br/></w:r>
            <w:hyperlink><w:r><w:t>link</w:t><w:br w:type="page"/></w:r></w:hyperlink></w:p>
        <w:tbl><w:tr><w:tc><w:p><w:r><w:t>in table</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
        <w:p/><w:p><w:r><w:t>last</w:t></w:r></w:p>"#,
    );
    assert_eq!(
        extracted(&file, DOCX).await,
        "hello\ntab\ta & b\nlink\n\nlast"
    );
}

/// The file was written by ReportLab.
#[tokio::test]
async fn pdf_pages_are_separated() {
    let text = extracted(include_bytes!("fixtures/pages.pdf"), "application/pdf").await;
    assert_eq!(
        text,
        "cyberdyne attachment pdf\nsecond line, café\n\npage two"
    );
}

#[tokio::test]
async fn plain_text_is_decoded_and_bounded() {
    assert_eq!(
        extracted(b"just \xff text", "text/plain").await,
        "just \u{fffd} text"
    );
    let long = "é".repeat(50_000);
    let text = extracted(long.as_bytes(), "text/markdown").await;
    assert_eq!(text.chars().count(), 20_000);
}

#[tokio::test]
async fn other_types_have_no_text() {
    assert_eq!(extracted(b"\x00\x01", "application/octet-stream").await, "");
}

#[tokio::test]
async fn damaged_files_fail() {
    for mime in ["application/pdf", DOCX, XLSX] {
        assert!(
            Documents.extract(b"nope".to_vec(), mime).await.is_err(),
            "{mime}"
        );
    }
}

#[tokio::test]
async fn markdown_becomes_a_pdf() {
    let markdown = format!(
        "# Heading\n\nSome **bold** text, α ≤ β ✓.\n\n- one\n- two\n\n1. first\n2. second\n\n{}{}",
        "A paragraph that must wrap. ".repeat(400),
        "x".repeat(300),
    );
    let title = Some("Meeting Summary".to_owned());
    let pdf = Documents.render_pdf(markdown, title).await.unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let text = extracted(&pdf, "application/pdf").await;
    for part in ["Meeting Summary", "Heading", "bold", "second", "must wrap"] {
        assert!(text.contains(part), "{part} is not in {text}");
    }
    let pages = lopdf::Document::load_mem(&pdf).unwrap().get_pages().len();
    assert!(pages > 1, "{pages}");
}

#[tokio::test]
async fn an_empty_document_is_still_a_pdf() {
    let pdf = Documents.render_pdf(String::new(), None).await.unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}
