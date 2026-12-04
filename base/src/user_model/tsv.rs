//! Minimal reader and writer of tab separated values for builds without
//! `std`, where the `csv` crate is not available. Follows the same rules:
//! fields are quoted with `"` only if needed and `""` is a literal quote.

use crate::prelude::*;

/// Appends a record to `out`
pub(crate) fn write_record(out: &mut String, fields: &[String]) {
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            out.push('\t');
        }
        let needs_quotes =
            field.contains(['\t', '"', '\n', '\r']) || (fields.len() == 1 && field.is_empty());
        if needs_quotes {
            out.push('"');
            for c in field.chars() {
                if c == '"' {
                    out.push('"');
                }
                out.push(c);
            }
            out.push('"');
        } else {
            out.push_str(field);
        }
    }
    out.push('\n');
}

/// Reads all the records. Like the `csv` crate with its default settings it
/// skips empty lines and the records that do not have as many fields as the
/// first one.
pub(crate) fn read_records(input: &str) -> Vec<Vec<String>> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    // whether the current line has any content at all
    let mut dirty = false;
    let mut chars = input.chars().peekable();

    let mut end_record = |record: &mut Vec<String>, field: &mut String, dirty: &mut bool| {
        if *dirty {
            record.push(core::mem::take(field));
            let width = records.first().map(|r| r.len());
            let row = core::mem::take(record);
            if width.is_none() || width == Some(row.len()) {
                records.push(row);
            }
        }
        *dirty = false;
    };

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => {
                in_quotes = true;
                dirty = true;
            }
            '\t' => {
                record.push(core::mem::take(&mut field));
                dirty = true;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                end_record(&mut record, &mut field, &mut dirty);
            }
            '\n' => end_record(&mut record, &mut field, &mut dirty),
            _ => {
                field.push(c);
                dirty = true;
            }
        }
    }
    end_record(&mut record, &mut field, &mut dirty);
    records
}
