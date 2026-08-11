use std::collections::HashMap;
use std::process::Command;

use serde::Deserialize;

const MUTE_TOKEN: &str = "herdr-focus-notify";

#[derive(Debug, Deserialize)]
struct PaneGetEnvelope {
    result: Option<PaneGetResult>,
}

#[derive(Debug, Deserialize)]
struct PaneGetResult {
    pane: Option<PaneInfo>,
}

#[derive(Debug, Deserialize)]
struct PaneInfo {
    #[serde(default)]
    tokens: HashMap<String, String>,
}

pub(crate) fn pane_notifications_muted(pane_id: &str, herdr_bin: &str) -> bool {
    let output = Command::new(herdr_bin)
        .args(["pane", "get", pane_id])
        .output();

    let Ok(output) = output else {
        return false;
    };
    if !output.status.success() {
        return false;
    }

    let Ok(json) = String::from_utf8(output.stdout) else {
        return false;
    };

    pane_notifications_muted_from_get_json(&json).unwrap_or(false)
}

fn pane_notifications_muted_from_get_json(json: &str) -> Result<bool, String> {
    let envelope: PaneGetEnvelope =
        serde_json::from_str(json).map_err(|err| format!("invalid pane get json: {err}"))?;

    Ok(envelope
        .result
        .and_then(|result| result.pane)
        .and_then(|pane| pane.tokens.get(MUTE_TOKEN).cloned())
        .is_some_and(|value| value_disables_notifications(&value)))
}

fn value_disables_notifications(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "0" | "false" | "no" | "off"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_explicit_mute_token_from_pane_get_json() {
        for value in ["0", "false", "NO", " off "] {
            let json = format!(
                r#"{{"result":{{"pane":{{"tokens":{{"herdr-focus-notify":"{value}"}}}}}}}}"#
            );

            assert!(pane_notifications_muted_from_get_json(&json).unwrap());
        }
    }

    #[test]
    fn missing_or_enabled_token_does_not_mute_notifications() {
        for json in [
            r#"{"result":{"pane":{"tokens":{}}}}"#,
            r#"{"result":{"pane":{"tokens":{"herdr-focus-notify":"on"}}}}"#,
            r#"{"result":{}}"#,
        ] {
            assert!(!pane_notifications_muted_from_get_json(json).unwrap());
        }
    }

    #[test]
    fn unreadable_pane_state_fails_open() {
        assert!(pane_notifications_muted_from_get_json("not json").is_err());
        assert!(!pane_notifications_muted(
            "w1:p2",
            "/definitely/missing-herdr"
        ));
    }
}
