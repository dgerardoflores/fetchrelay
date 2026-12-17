//! Read flow plans for the CLI.

pub(crate) use fetchrelay_core::flow::{Plan, Step, extract};
use std::path::Path;

pub(crate) fn load(path: &Path) -> Result<Plan, String> {
    let contents = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read flow {}: {e}", path.display()))?;
    serde_json::from_str(&contents).map_err(|e| format!("invalid flow {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fetchrelay_core::domain::collection::SavedRequest;

    #[test]
    fn validates_and_orders_steps() {
        let a = SavedRequest::new_in("c".into(), "A".into());
        let b = SavedRequest::new_in("c".into(), "B".into());
        let plan: Plan = serde_json::from_str(
            r#"{"steps":[{"request":"B","expect_status":[404]},{"request":"A"},{"request":"B"}]}"#,
        )
        .unwrap();
        let steps = plan.resolve(&[&a, &b]).unwrap();
        assert_eq!(
            steps
                .iter()
                .map(|s| s.request.name.as_str())
                .collect::<Vec<_>>(),
            ["B", "A", "B"]
        );
        assert_eq!(steps[0].expected, [404]);
        assert!(steps[0].stop_on_failure);
    }

    #[test]
    fn rejects_missing_ambiguous_and_invalid_steps() {
        let a = SavedRequest::new_in("c".into(), "A".into());
        let b = SavedRequest::new_in("c".into(), "A".into());
        for (json, error) in [
            (r#"{"steps":[]}"#, "no steps"),
            (r#"{"steps":[{"request":"missing"}]}"#, "not found"),
            (r#"{"steps":[{"request":"A"}]}"#, "ambiguous"),
            (
                r#"{"steps":[{"request":"A","expect_status":[0]}]}"#,
                "invalid expected",
            ),
        ] {
            let plan: Plan = serde_json::from_str(json).unwrap();
            assert!(plan.resolve(&[&a, &b]).err().unwrap().contains(error));
        }
        let json = serde_json::json!({"steps":[{"request":a.id}]});
        let plan: Plan = serde_json::from_value(json).unwrap();
        assert!(plan.resolve(&[&a, &b]).is_ok());
    }
}
