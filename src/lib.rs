//! Read-only, local DMT desktop v1 interoperability.
use anyhow::{Result, ensure};
use serde_json::{Value, json, value::RawValue};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::Path,
};

const MIB: usize = 1024 * 1024;
const TABLE: usize = 8 * MIB;
const LIMIT: usize = 64 * MIB;
const FIELDS: [&str; 5] = ["hash", "bytes", "count", "columns", "score"];

fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    ensure!(path.is_file(), "Expected a regular file");
    let mut data = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;
    ensure!(
        !data.is_empty() && data.len() <= limit,
        "File must contain 1 to {limit} bytes"
    );
    Ok(data)
}

pub fn document(path: &Path) -> Result<Value> {
    parse(&read(path, 16384)?)
}

/// Parse an offer or metadata document. Equivalent spellings of a whole
/// `usdCents` value, such as `1200.0` and `1.2e3`, become the same integer.
pub fn parse(bytes: &[u8]) -> Result<Value> {
    let invalid = |_| anyhow::anyhow!("Invalid JSON document");
    let mut value: Value = serde_json::from_slice(bytes).map_err(invalid)?;
    if value["usdCents"].is_f64() {
        let fields: HashMap<String, &RawValue> = serde_json::from_slice(bytes).map_err(invalid)?;
        if let Some(cents) = fields.get("usdCents").and_then(|raw| whole(raw.get())) {
            value["usdCents"] = json!(cents);
        }
    }
    Ok(value)
}

// Read the exact decimal text. Going through f64 would round
// 1200.00000000000000001 to 1200 and hide a fractional cent.
fn whole(number: &str) -> Option<u64> {
    let (mantissa, exponent) = number.split_once(['e', 'E']).unwrap_or((number, "0"));
    let (units, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{units}{fraction}");
    let significant = digits.trim_end_matches('0');
    let trailing = digits.len() - significant.len();
    let zeros = exponent
        .parse::<i64>()
        .ok()?
        .checked_add(trailing as i64 - fraction.len() as i64)?;
    // A negative count leaves a fraction. No u64 has more than 19 trailing zeros.
    let zeros = usize::try_from(zeros).ok().filter(|n| *n <= 19)?;
    format!("{significant}{}", "0".repeat(zeros)).parse().ok()
}

pub fn profile(path: &Path, csv: Option<bool>) -> Result<Value> {
    let data = read(path, LIMIT)?;
    let table = csv.unwrap_or_else(|| {
        data.len() <= TABLE
            && path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("csv"))
    });
    assess(&data, table)
}

pub fn assess(data: &[u8], table: bool) -> Result<Value> {
    ensure!(
        (1..=LIMIT).contains(&data.len()),
        "Expected 1 byte to 64 MiB"
    );
    let mut result = json!({"bytes":data.len(),"hash":format!("{:x}",Sha256::digest(data)),
        "count":null,"columns":null,"score":null});
    if table {
        ensure!(data.len() <= TABLE, "CSV scoring limit is 8 MiB");
        let text = std::str::from_utf8(data)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        ensure!(!text.contains('\0'), "Invalid CSV text");
        score(text, &mut result)?;
    }
    Ok(result)
}

// Keep CR/LF bytes inside quoted fields. Bound each row as it is read.
fn record(input: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<Vec<String>> {
    let mut row = Vec::new();
    loop {
        ensure!(row.len() < 256, "Too many CSV columns");
        let mut field = String::new();
        if input.next_if_eq(&'"').is_some() {
            loop {
                let c = input
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("Unclosed CSV quote"))?;
                if c == '"' && input.next_if_eq(&'"').is_none() {
                    break;
                }
                field.push(c);
            }
            while matches!(input.peek(), Some(' ' | '\t')) {
                input.next();
            }
        } else {
            while let Some(c) = input.next_if(|c| !matches!(c, ',' | '\r' | '\n')) {
                field.push(c);
            }
        }
        row.push(field);
        match input.next() {
            Some(',') => continue,
            Some('\r') => {
                input.next_if_eq(&'\n');
            }
            Some('\n') | None => (),
            _ => anyhow::bail!("Malformed quoted CSV field"),
        }
        return Ok(row);
    }
}

fn score(text: &str, result: &mut Value) -> Result<()> {
    let mut input = text.chars().peekable();
    let (mut columns, mut count, mut filled, mut regular, mut cells) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut distinct = HashSet::new();
    while input.peek().is_some() {
        let row = record(&mut input)?;
        if row.len() == 1 && row[0].is_empty() {
            continue;
        }
        cells += row.len();
        if columns == 0 {
            columns = row.len();
            let headers: HashSet<_> = row.iter().map(|x| x.trim()).collect();
            ensure!(
                columns >= 2 && !headers.contains("") && headers.len() == columns,
                "Expected at least two distinct nonempty CSV headers"
            );
            continue;
        }
        count += 1;
        ensure!(
            count <= 100_000 && count * columns <= 1_000_000 && cells <= 1_000_256,
            "CSV scoring limits exceeded"
        );
        filled += row
            .iter()
            .take(columns)
            .filter(|x| !x.trim().is_empty())
            .count();
        regular += usize::from(row.len() == columns);
        distinct.insert(row);
    }
    ensure!(count > 0, "Expected CSV records");
    let stats = [
        filled as f64 / (count * columns) as f64,
        distinct.len() as f64 / count as f64,
        regular as f64 / count as f64,
    ];
    result["count"] = json!(count);
    result["columns"] = json!(columns);
    result["missing"] = json!(columns * count - filled);
    result["duplicates"] = json!(count - distinct.len());
    result["irregular"] = json!(count - regular);
    result["scores"] = json!(stats.map(|s| (1000.0 * s).round() / 10.0));
    result["score"] = json!((100.0 * stats.iter().sum::<f64>() / 3.0).round() as u64);
    Ok(())
}

fn integer(v: &Value, min: u64, max: u64) -> Result<u64> {
    v.as_u64()
        .filter(|x| (min..=max).contains(x))
        .ok_or_else(|| anyhow::anyhow!("Invalid DMT integer or range"))
}

/// Validate and project onto the desktop export allowlist.
pub fn offer(value: &Value) -> Result<Value> {
    ensure!(value["version"] == 1, "Expected offer version 1");
    let hash = value["hash"].as_str().unwrap_or_default();
    ensure!(
        hash.len() == 64
            && hash
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "Invalid fingerprint"
    );
    for (key, max) in [("title", 100), ("contact", 160), ("terms", 800)] {
        let s = value[key].as_str().unwrap_or_default();
        ensure!(
            !s.trim().is_empty() && s.encode_utf16().count() <= max,
            "Invalid {key}"
        );
    }
    ensure!(
        matches!(
            value["license"].as_str(),
            Some("Research only" | "Commercial use" | "Evaluation only")
        ),
        "Invalid license"
    );
    integer(&value["usdCents"], 1, 999_999_999)?;
    let bytes = integer(&value["bytes"], 1, LIMIT as u64)?;
    if !["score", "count", "columns"]
        .iter()
        .all(|k| value.get(k) == Some(&Value::Null))
    {
        integer(&value["score"], 0, 100)?;
        let n = integer(&value["count"], 1, 100_000)?;
        let width = integer(&value["columns"], 2, 256)?;
        ensure!(
            bytes <= TABLE as u64 && n * width <= 1_000_000,
            "Invalid table size"
        );
    }
    let mut out = json!({});
    for key in FIELDS.into_iter().chain([
        "version", "title", "contact", "terms", "license", "usdCents",
    ]) {
        out[key] = value[key].clone();
    }
    Ok(out)
}

pub fn draft(profile: &Value, metadata: &Value) -> Result<Value> {
    ensure!(metadata.is_object(), "Expected offer metadata");
    let mut value = metadata.clone();
    value["version"] = json!(1);
    for k in FIELDS {
        value[k] = profile[k].clone();
    }
    offer(&value)
}

pub fn verify(path: &Path, listing: &Value) -> Result<Value> {
    let listing = offer(listing)?;
    let data = read(path, LIMIT)?;
    let fingerprint = assess(&data, false)?;
    if fingerprint["hash"] != listing["hash"] {
        return Ok(json!({"matches":false,"reason":"fingerprint"}));
    }
    let identical = if listing["score"].is_null() {
        fingerprint
    } else {
        assess(&data, true)?
    };
    Ok(compare(&identical, &listing))
}

pub fn compare(profile: &Value, listing: &Value) -> Value {
    let matches = FIELDS.iter().all(|k| profile[k] == listing[k]);
    if profile["hash"] != listing["hash"] {
        return json!({"matches":false,"reason":"fingerprint"});
    }
    json!({"matches":matches,"reason":if matches{"match"}else{"statistics"}})
}
