//! Read iteration rows from a Postman-style JSON or CSV data file.
use std::path::Path;

use serde_json::Value;

pub(crate) fn load(path: &Path) -> Result<Vec<Vec<(String, Value)>>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let rows = if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("csv")) {
        let mut reader = csv::Reader::from_reader(bytes.as_slice());
        let headers = reader.headers().map_err(|e| e.to_string())?.clone();
        let mut rows = Vec::new();
        for row in reader.records() {
            let row = row.map_err(|e| e.to_string())?;
            rows.push(headers.iter().zip(row.iter()).map(|(k,v)| (k.to_owned(), Value::String(v.to_owned()))).collect());
        }
        rows
    } else {
        let value: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let array = value.as_array().ok_or("Iteration JSON must be an array of objects")?;
        array.iter().map(|row| {
            row.as_object().map(|map| map.iter().map(|(k,v)| (k.clone(),v.clone())).collect())
                .ok_or_else(|| "Each iteration must be an object".to_owned())
        }).collect::<Result<Vec<_>,_>>()?
    };
    if rows.is_empty() { return Err("Iteration data has no rows".into()); }
    Ok(rows)
}
