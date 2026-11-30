//! The per-request `_meta` protocol fields.
//!
//! The wire is stateless, so every id-bearing request carries what the
//! server needs to serve it:
//! `params._meta.io.modelcontextprotocol/{protocolVersion,
//! clientCapabilities}`. `clientInfo` is optional. A request missing a
//! required field is rejected with `-32602` and, on HTTP, `400`.
//! `server/discover` requires the fields unconditionally; the rest of the
//! method surface requires them while `server.enforce_request_meta` is on
//! (the default).

use serde_json::Value;

use crate::shared::messages::TransportRejection;

/// The `_meta` keys every request must carry.
const REQUIRED_KEYS: [&str; 2] = [
    "io.modelcontextprotocol/protocolVersion",
    "io.modelcontextprotocol/clientCapabilities",
];

/// Return the first required per-request `_meta` key missing from a
/// request body, or `None` when all are present.
pub fn missing_request_meta_key(body: &Value) -> Option<&'static str> {
    let Some(meta) = body
        .as_object()
        .and_then(|obj| obj.get("params"))
        .and_then(|p| p.get("_meta"))
    else {
        return Some("params._meta");
    };
    let meta = meta.as_object();
    REQUIRED_KEYS
        .into_iter()
        .find(|key| meta.and_then(|o| o.get(*key)).is_none())
}

/// Build the rejection for a missing required `_meta` key: `-32602` with
/// HTTP `400`.
pub fn missing_meta_rejection(missing: &str, jsonrpc_id: Option<Value>) -> TransportRejection {
    TransportRejection {
        status: 400,
        error_code: -32602,
        message: format!(
            "the request is missing the required `_meta` key `{missing}`; \
             every request MUST carry \
             `params._meta.io.modelcontextprotocol/{{protocolVersion, \
             clientCapabilities}}`"
        ),
        data: None,
        jsonrpc_id,
    }
}

/// The check `server.enforce_request_meta` turns on: the required
/// per-request `_meta` keys on every id-bearing method. Notifications
/// (id-less bodies) and `server/discover` (enforced unconditionally in
/// `validate_transport_headers`) are skipped here. Returns the rejection
/// to send, or `None` to accept.
pub fn enforce_request_meta_triple(body: &Value) -> Option<TransportRejection> {
    let obj = body.as_object()?;
    let body_id = obj.get("id").cloned();
    body_id.as_ref()?;
    let method = obj.get("method").and_then(Value::as_str).unwrap_or("");
    if method == "server/discover" {
        return None;
    }
    missing_request_meta_key(body).map(|missing| missing_meta_rejection(missing, body_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforce_request_meta_triple_accepts_the_required_keys() {
        let body = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/list",
            "params": { "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": { "name": "c", "version": "1" },
                "io.modelcontextprotocol/clientCapabilities": {}
            }}
        });
        assert!(enforce_request_meta_triple(&body).is_none());
    }

    #[test]
    fn client_info_is_optional() {
        let body = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/list",
            "params": { "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {}
            }}
        });
        assert!(enforce_request_meta_triple(&body).is_none());
    }

    #[test]
    fn enforce_request_meta_triple_rejects_missing_capabilities_with_400() {
        let body = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "x", "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": { "name": "c", "version": "1" }
            }}
        });
        let rej = enforce_request_meta_triple(&body).expect("rejected");
        assert_eq!(rej.error_code, -32602);
        assert_eq!(rej.status, 400);
        assert!(rej.message.contains("clientCapabilities"));
    }

    #[test]
    fn a_request_without_meta_names_the_missing_meta() {
        let body = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}
        });
        let rej = enforce_request_meta_triple(&body).expect("rejected");
        assert!(rej.message.contains("params._meta"), "{}", rej.message);
    }

    #[test]
    fn enforce_request_meta_triple_skips_notifications_and_discover() {
        let notif = serde_json::json!({
            "jsonrpc": "2.0", "method": "notifications/cancelled", "params": {}
        });
        assert!(enforce_request_meta_triple(&notif).is_none());
        let discover = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "server/discover", "params": {}
        });
        assert!(enforce_request_meta_triple(&discover).is_none());
    }
}
