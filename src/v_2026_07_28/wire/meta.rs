//! Per-request `_meta` namespace types for MCP revision `2026-07-28`.
//!
//! The revision is stateless (SEP-2575 + SEP-2567): every request
//! stands on its own, so a single `_meta` object on any request body
//! can carry:
//!
//! - the client's identity triple (protocol version, client info,
//!   client capabilities) under the reserved
//!   [`META_NAMESPACE`](crate::v_2026_07_28::wire::meta::META_NAMESPACE)
//!   prefix,
//! - trace context propagation (W3C `traceparent` / `tracestate` /
//!   `baggage`, unprefixed),
//! - progress tracking (`progressToken`, unprefixed).
//!
//! MRTR's `requestState` and `inputResponses` are top-level params,
//! not `_meta` keys (`v_2026_07_28/wire/mrtr.rs`); the
//! tasks-extension keys ship under
//! `v_2026_07_28/extensions/tasks/wire.rs`.
//!
//! Dispatch reads the individual keys it needs directly off the raw
//! `_meta` object by the `META_KEY_*` constants below. The body
//! parser in `shared::meta` enforces the `io.modelcontextprotocol/`
//! namespace rules before any handler inspects these keys.

// ---------------------------------------------------------------------------
// Namespace + well-known key constants.
// ---------------------------------------------------------------------------

/// Reverse-DNS namespace reserved for spec-defined `_meta` keys.
/// Vendor extensions MUST use a different prefix.
pub const META_NAMESPACE: &str = "io.modelcontextprotocol";

/// SEP-2575 per-request protocol version. The wire has no handshake,
/// so every request self-identifies the revision the client is
/// speaking via this key.
pub const META_KEY_PROTOCOL_VERSION: &str = "io.modelcontextprotocol/protocolVersion";

/// SEP-2575 per-request client identity (`{name, title?, version, …}`).
pub const META_KEY_CLIENT_INFO: &str = "io.modelcontextprotocol/clientInfo";

/// SEP-2575 per-request client capability advertisement.
pub const META_KEY_CLIENT_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";

/// W3C trace-parent propagation key. The OpenTelemetry keys
/// (`traceparent`, `tracestate`, `baggage`) are unprefixed.
pub const META_KEY_TRACEPARENT: &str = "traceparent";

/// Per-response server identity (`{name, version, …}`), on every result's
/// `_meta`.
pub const META_KEY_SERVER_INFO: &str = "io.modelcontextprotocol/serverInfo";

/// Progress-token key — the value the server should echo on
/// `notifications/progress` events. The spec defines it unprefixed.
pub const META_KEY_PROGRESS_TOKEN: &str = "progressToken";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn well_known_constants_match_spec_strings() {
        // Compile-time pin: if a constant drifts off the spec
        // string, MCPG silently fails to parse the key. Regression
        // guard.
        assert_eq!(META_NAMESPACE, "io.modelcontextprotocol");
        assert_eq!(
            META_KEY_PROTOCOL_VERSION,
            "io.modelcontextprotocol/protocolVersion"
        );
        assert_eq!(META_KEY_CLIENT_INFO, "io.modelcontextprotocol/clientInfo");
        assert_eq!(
            META_KEY_CLIENT_CAPABILITIES,
            "io.modelcontextprotocol/clientCapabilities"
        );
        assert_eq!(META_KEY_TRACEPARENT, "traceparent");
        assert_eq!(META_KEY_SERVER_INFO, "io.modelcontextprotocol/serverInfo");
        assert_eq!(META_KEY_PROGRESS_TOKEN, "progressToken");
    }
}
