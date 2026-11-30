//! The request a server needs the client to fulfil: `elicitation/create`.
//!
//! The pipeline engine builds each one as a [`ServerJsonRpcRequest`]
//! carrying an [`ElicitationCreateParams`] body. MRTR (SEP-2322) renders
//! every such request as one `inputRequests` entry of an
//! [`InputRequiredResult`](crate::v_2026_07_28::wire::mrtr::InputRequiredResult),
//! keyed by the request's `id`.

use serde::Serialize;
use serde_json::Value;

/// A request the server needs the client to fulfil. `id` is the
/// correlation token of the request's `inputRequests` entry.
#[derive(Debug, Clone, Serialize)]
pub struct ServerJsonRpcRequest {
    pub jsonrpc: &'static str,
    pub id: Value,
    pub method: String,
    pub params: Value,
}

/// `elicitation/create` parameters.
///
/// The `mode` field determines which sibling field is required:
///
/// - `mode: "form"` → `requestedSchema`
/// - `mode: "url"` → `url`
///
/// A URL-mode request carries no id of its own: the MRTR `inputRequests`
/// key and the sealed `requestState` correlate the answer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElicitationCreateParams {
    /// Elicitation mode: `"form"` or `"url"`.
    pub mode: String,
    pub message: String,
    /// Form mode: a JSON Schema describing the requested input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_schema: Option<Value>,
    /// URL mode: URL the client should navigate the user to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(rename = "_meta", skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn server_jsonrpc_request_serializes() {
        let request = ServerJsonRpcRequest {
            jsonrpc: "2.0",
            id: Value::String("srv-req-1".to_owned()),
            method: "elicitation/create".to_owned(),
            params: json!({ "message": "Do you confirm?" }),
        };
        let v = serde_json::to_value(&request).unwrap();
        assert_eq!(
            v,
            json!({
                "jsonrpc": "2.0",
                "id": "srv-req-1",
                "method": "elicitation/create",
                "params": { "message": "Do you confirm?" }
            })
        );
    }

    #[test]
    fn elicitation_params_form_mode_serializes() {
        let params = ElicitationCreateParams {
            mode: "form".to_owned(),
            message: "Confirm deployment?".to_owned(),
            requested_schema: Some(json!({
                "type": "object",
                "properties": { "confirm": { "type": "boolean" } },
            })),
            url: None,
            meta: None,
        };
        let v = serde_json::to_value(&params).unwrap();
        assert_eq!(v["mode"], "form");
        assert_eq!(v["message"], "Confirm deployment?");
        assert!(v["requestedSchema"].is_object());
        assert!(v.get("url").is_none());
        assert!(v.get("elicitationId").is_none());
    }

    /// `ElicitRequestURLParams` is `mode`, `message` and `url`.
    #[test]
    fn elicitation_params_url_mode_serializes() {
        let params = ElicitationCreateParams {
            mode: "url".to_owned(),
            message: "Complete auth".to_owned(),
            requested_schema: None,
            url: Some("https://auth.example.com/flow".to_owned()),
            meta: Some(json!({ "k": 1 })),
        };
        let v = serde_json::to_value(&params).unwrap();
        assert_eq!(
            v,
            json!({
                "mode": "url",
                "message": "Complete auth",
                "url": "https://auth.example.com/flow",
                "_meta": { "k": 1 }
            })
        );
    }
}
