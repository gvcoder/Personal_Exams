use crate::models::ExtractedDocument;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::io::{Cursor, Read};
use zip::ZipArchive;

pub fn extract_document(file_name: &str, base64_data: &str) -> Result<ExtractedDocument, String> {
    let bytes = STANDARD
        .decode(base64_data.trim())
        .map_err(|e| format!("Failed to decode file data: {}", e))?;

    let lower = file_name.to_lowercase();
    let (source_type, raw_text) = if lower.ends_with(".docx") {
        ("docx", extract_docx(&bytes)?)
    } else if lower.ends_with(".pdf") {
        ("pdf", extract_pdf(&bytes)?)
    } else if lower.ends_with(".txt") || lower.ends_with(".md") || lower.ends_with(".csv") {
        ("txt", String::from_utf8_lossy(&bytes).to_string())
    } else {
        return Err(
            "Unsupported file type. Please upload a .txt, .md, .docx, or .pdf file.".into(),
        );
    };

    let cleaned = normalize_whitespace(&raw_text);
    if cleaned.trim().len() < 40 {
        return Err("Extracted document contains too little text (minimum 40 characters required).".into());
    }

    let word_count = cleaned.split_whitespace().count();
    Ok(ExtractedDocument {
        file_name: file_name.to_string(),
        source_type: source_type.to_string(),
        char_count: cleaned.chars().count(),
        word_count,
        text: cleaned,
    })
}

fn extract_docx(bytes: &[u8]) -> Result<String, String> {
    let cursor = Cursor::new(bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| format!("Invalid DOCX archive: {}", e))?;

    let mut xml_content = String::new();
    let mut doc_file = archive
        .by_name("word/document.xml")
        .map_err(|_| "DOCX is missing word/document.xml.".to_string())?;
    doc_file
        .read_to_string(&mut xml_content)
        .map_err(|e| format!("Failed to read DOCX content: {}", e))?;

    let mut reader = Reader::from_str(&xml_content);
    reader.config_mut().trim_text(false);

    let mut out = String::new();
    let mut in_text = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"t" {
                    in_text = true;
                }
            }
            Ok(Event::End(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"t" {
                    in_text = false;
                } else if name.as_ref() == b"p" || name.as_ref() == b"tr" {
                    out.push('\n');
                }
            }
            Ok(Event::Text(t)) => {
                if in_text {
                    let text = t
                        .unescape()
                        .map_err(|e| format!("XML decode error: {}", e))?;
                    out.push_str(&text);
                }
            }
            Ok(Event::Empty(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"tab" {
                    out.push(' ');
                } else if name.as_ref() == b"br" {
                    out.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("Failed parsing DOCX XML: {}", e)),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}

fn extract_pdf(bytes: &[u8]) -> Result<String, String> {
    pdf_extract::extract_text_from_mem(bytes)
        .map_err(|e| format!("Failed to extract text from PDF: {}", e))
}

fn normalize_whitespace(input: &str) -> String {
    let mut lines = Vec::new();
    for line in input.lines() {
        let collapsed: Vec<&str> = line.split_whitespace().collect();
        if !collapsed.is_empty() {
            lines.push(collapsed.join(" "));
        }
    }
    lines.join("\n")
}
