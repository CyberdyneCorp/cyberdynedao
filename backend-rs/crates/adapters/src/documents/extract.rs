//! Plain text of PDF, Word, Excel and CSV files.

use std::io::{Cursor, Read};

use calamine::{Data, HeaderRow, Reader as _, SheetType, Xlsx};
use chrono::{NaiveDateTime, NaiveTime};
use cyberdyne_domain::python_json::float_repr;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
/// A small archive can unpack into gigabytes.
const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;

/// Empty for types that hold no readable text.
pub fn text(data: &[u8], mime: &str) -> Result<String, String> {
    match mime {
        "application/pdf" => pdf(data),
        DOCX => docx(data),
        XLSX => xlsx(data),
        "text/csv" => Ok(csv(&String::from_utf8_lossy(data))),
        _ if mime.starts_with("text/") => Ok(String::from_utf8_lossy(data).into_owned()),
        _ => Ok(String::new()),
    }
}

fn pdf(data: &[u8]) -> Result<String, String> {
    let document = lopdf::Document::load_mem(data).map_err(|error| error.to_string())?;
    // A page that cannot be read, such as one with an unknown font, does not hide the others.
    let pages: Vec<String> = document
        .get_pages()
        .keys()
        .map(|page| document.extract_text(&[*page]).unwrap_or_default())
        .map(|text| text.trim().to_owned())
        .collect();
    Ok(pages.join("\n\n"))
}

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

fn part(archive: &mut Archive<'_>, name: &str) -> Result<String, String> {
    let file = archive.by_name(name).map_err(|error| error.to_string())?;
    let mut content = Vec::new();
    file.take(MAX_PART_BYTES)
        .read_to_end(&mut content)
        .map_err(|error| error.to_string())?;
    Ok(String::from_utf8_lossy(&content).into_owned())
}

fn attribute(element: &BytesStart<'_>, name: &str) -> Option<String> {
    let value = element.try_get_attribute(name).ok()??.value;
    Some(String::from_utf8_lossy(&value).into_owned())
}

/// The archive names its main part; it is nearly always `word/document.xml`.
fn main_document(archive: &mut Archive<'_>) -> Result<String, String> {
    let relations = part(archive, "_rels/.rels")?;
    let mut reader = Reader::from_str(&relations);
    loop {
        match reader.read_event().map_err(|error| error.to_string())? {
            Event::Empty(element) | Event::Start(element) => {
                let kind = attribute(&element, "Type").unwrap_or_default();
                let target = attribute(&element, "Target");
                if let Some(target) = target.filter(|_| kind.ends_with("/officeDocument")) {
                    return Ok(target.trim_start_matches('/').to_owned());
                }
            }
            Event::Eof => return Err("the file has no main document".to_owned()),
            _ => {}
        }
    }
}

fn docx(data: &[u8]) -> Result<String, String> {
    let mut archive = ZipArchive::new(Cursor::new(data)).map_err(|error| error.to_string())?;
    let name = main_document(&mut archive)?;
    paragraphs(&part(&mut archive, &name)?)
}

/// What an element inside a run stands for.
fn run_symbol(element: &BytesStart<'_>) -> &'static str {
    match element.local_name().as_ref() {
        b"tab" | b"ptab" => "\t",
        b"cr" => "\n",
        b"noBreakHyphen" => "-",
        // Page and column breaks are not text.
        b"br"
            if matches!(
                attribute(element, "w:type").as_deref(),
                None | Some("textWrapping")
            ) =>
        {
            "\n"
        }
        _ => "",
    }
}

/// Paragraphs directly in the body, so without tables, notes, or suggested insertions.
fn paragraphs(xml: &str) -> Result<String, String> {
    const RUN: &[&[u8]] = &[b"document", b"body", b"p", b"r"];
    const LINKED_RUN: &[&[u8]] = &[b"document", b"body", b"p", b"hyperlink", b"r"];
    let in_run = |path: &[Vec<u8>]| path == RUN || path == LINKED_RUN;

    let mut reader = Reader::from_str(xml);
    let mut path: Vec<Vec<u8>> = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    loop {
        match reader.read_event().map_err(|error| error.to_string())? {
            Event::Start(element) => {
                if in_run(&path)
                    && let Some(line) = lines.last_mut()
                {
                    line.push_str(run_symbol(&element));
                }
                path.push(element.local_name().as_ref().to_vec());
                if path == RUN[..3] {
                    lines.push(String::new());
                }
            }
            Event::Empty(element) => {
                if path == RUN[..2] && element.local_name().as_ref() == b"p" {
                    lines.push(String::new());
                } else if in_run(&path)
                    && let Some(line) = lines.last_mut()
                {
                    line.push_str(run_symbol(&element));
                }
            }
            Event::End(_) => {
                path.pop();
            }
            event @ (Event::Text(_) | Event::GeneralRef(_)) => {
                let is_text = path
                    .split_last()
                    .is_some_and(|(last, run)| last == b"t" && in_run(run));
                if let Some(line) = lines.last_mut().filter(|_| is_text) {
                    line.push_str(&character_data(&event)?);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(lines.join("\n"))
}

fn character_data(event: &Event<'_>) -> Result<String, String> {
    match event {
        Event::Text(text) => {
            let text = text.decode().map_err(|error| error.to_string())?;
            Ok(text.into_owned())
        }
        Event::GeneralRef(entity) => {
            let name = entity.decode().map_err(|error| error.to_string())?;
            quick_xml::escape::unescape(&format!("&{name};"))
                .map(|text| text.into_owned())
                .map_err(|error| error.to_string())
        }
        _ => Ok(String::new()),
    }
}

fn xlsx(data: &[u8]) -> Result<String, String> {
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(data))
        .map_err(|error: calamine::XlsxError| error.to_string())?;
    workbook.with_header_row(HeaderRow::Row(0));
    let names: Vec<String> = workbook
        .sheets_metadata()
        .iter()
        .filter(|sheet| sheet.typ == SheetType::WorkSheet)
        .map(|sheet| sheet.name.clone())
        .collect();
    let mut sheets = Vec::new();
    for name in names {
        let range = workbook
            .worksheet_range(&name)
            .map_err(|error| error.to_string())?;
        let first_column = range.start().map_or(0, |(_, column)| column as usize);
        let mut lines = vec![format!("# {name}")];
        for row in range.rows() {
            let blanks = std::iter::repeat_n(String::new(), first_column);
            let cells: Vec<String> = blanks.chain(row.iter().map(cell)).collect();
            lines.push(cells.join(" | "));
        }
        sheets.push(lines.join("\n"));
    }
    Ok(sheets.join("\n\n"))
}

fn cell(value: &Data) -> String {
    match value {
        Data::Empty => String::new(),
        Data::Bool(true) => "True".to_owned(),
        Data::Bool(false) => "False".to_owned(),
        // The file does not tell 3 from 3.0.
        Data::Float(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
            format!("{number:.0}")
        }
        Data::Float(number) => float_repr(*number),
        Data::DateTime(moment) if moment.is_duration() => moment
            .as_duration()
            .map(|duration| elapsed(duration.num_seconds()))
            .unwrap_or_default(),
        Data::DateTime(moment) => {
            let is_time = (0.0..1.0).contains(&moment.as_f64());
            moment
                .as_datetime()
                .map(|moment| match is_time {
                    true => time_text(moment.time()),
                    false => moment_text(moment),
                })
                .unwrap_or_default()
        }
        other => other.to_string(),
    }
}

fn time_text(time: NaiveTime) -> String {
    time.format("%H:%M:%S%.6f")
        .to_string()
        .trim_end_matches(".000000")
        .to_owned()
}

fn moment_text(moment: NaiveDateTime) -> String {
    format!("{} {}", moment.date(), time_text(moment.time()))
}

fn elapsed(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let clock = format!("{}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60);
    match days {
        0 => clock,
        1 | -1 => format!("{days} day, {clock}"),
        _ => format!("{days} days, {clock}"),
    }
}

/// Cells separated by ` | `. Quotes protect commas and line breaks, and double themselves.
fn csv(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut letters = text.chars().peekable();
    let mut quoted = false;
    let mut cell_start = true;
    while let Some(letter) = letters.next() {
        let opens = cell_start;
        cell_start = false;
        match letter {
            '"' if quoted && letters.next_if_eq(&'"').is_some() => out.push('"'),
            '"' if quoted => quoted = false,
            '"' if opens => quoted = true,
            _ if quoted => out.push(letter),
            ',' => {
                out.push_str(" | ");
                cell_start = true;
            }
            '\r' | '\n' => {
                if letter == '\r' {
                    letters.next_if_eq(&'\n');
                }
                // The last line break ends a row without starting another.
                if letters.peek().is_some() {
                    out.push('\n');
                }
                cell_start = true;
            }
            _ => out.push(letter),
        }
    }
    out
}
