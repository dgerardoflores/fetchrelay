//! Ordered API test plans shared by the desktop app and CLI.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::collection::SavedRequest;

/// A portable flow plan. Requests are identified by collection request ID or name.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub steps: Vec<PlanStep>,
    #[serde(default = "default_stop")]
    pub stop_on_failure: bool,
}

fn default_stop() -> bool {
    true
}

/// One request and the checks and values to carry into subsequent steps.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanStep {
    pub request: String,
    #[serde(default)]
    pub expect_status: Vec<u16>,
    /// Variable names mapped to JSON pointers in the response.
    #[serde(default)]
    pub extract: BTreeMap<String, String>,
}

/// A validated step referring to a request in the collection.
pub struct Step<'a> {
    pub request: &'a SavedRequest,
    pub expected: Vec<u16>,
    pub extract: BTreeMap<String, String>,
    pub stop_on_failure: bool,
}

impl Plan {
    /// Resolve the entire plan before any request is sent.
    pub fn resolve<'a>(&self, requests: &[&'a SavedRequest]) -> Result<Vec<Step<'a>>, String> {
        if self.steps.is_empty() {
            return Err("flow has no steps".into());
        }
        self.steps
            .iter()
            .map(|step| {
                if step.expect_status.iter().any(|s| !(100..=599).contains(s)) {
                    return Err(format!(
                        "invalid expected HTTP status for '{}'",
                        step.request
                    ));
                }
                if step.extract.iter().any(|(name, pointer)| {
                    name.trim().is_empty() || (!pointer.is_empty() && !pointer.starts_with('/'))
                }) {
                    return Err(format!(
                        "invalid extraction in '{}': use a variable name and a JSON pointer",
                        step.request
                    ));
                }
                let by_id: Vec<_> = requests
                    .iter()
                    .copied()
                    .filter(|r| r.id == step.request)
                    .collect();
                let matches: Vec<_> = if by_id.is_empty() {
                    requests
                        .iter()
                        .copied()
                        .filter(|r| r.name == step.request)
                        .collect()
                } else {
                    by_id
                };
                let request = match matches.as_slice() {
                    [request] => *request,
                    [] => return Err(format!("flow request '{}' was not found", step.request)),
                    _ => {
                        return Err(format!(
                            "flow request '{}' is ambiguous; use its id",
                            step.request
                        ));
                    }
                };
                Ok(Step {
                    request,
                    expected: step.expect_status.clone(),
                    extract: step.extract.clone(),
                    stop_on_failure: self.stop_on_failure,
                })
            })
            .collect()
    }
}

/// Extract all values before changing locals, so a failed extraction is atomic.
pub fn extract(
    body: &str,
    pointers: &BTreeMap<String, String>,
) -> Result<Vec<(String, String)>, String> {
    if pointers.is_empty() {
        return Ok(Vec::new());
    }
    let json: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| "flow extraction requires a JSON response".to_owned())?;
    pointers
        .iter()
        .map(|(name, pointer)| {
            let value = json.pointer(pointer).ok_or_else(|| {
                format!("flow extraction: JSON pointer '{pointer}' for '{name}' was not found")
            })?;
            let value = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            Ok((name.clone(), value))
        })
        .collect()
}
