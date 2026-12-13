//! JSON Schema emission for the wire types (`02 §7.1`).
//!
//! Compiled only with the `schema` feature, so the shipped library carries no
//! schema generator. The binary prints this document; `scripts/gen-protocol.mjs`
//! turns it into TypeScript.

use std::collections::BTreeMap;

use schemars::schema_for;
use serde_json::{json, Map, Value};

use crate::{HealthResult, InitializeParams, InitializeResult, ShutdownResult, PROTOCOL_VERSION};

/// The wrapper only exists to pull the payload types into one `$defs` map.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct ProtocolSchema {
    initialize_params: InitializeParams,
    initialize_result: InitializeResult,
    health_result: HealthResult,
    shutdown_result: ShutdownResult,
}

/// The root schema: draft, version marker, and one `$defs` entry per wire type.
pub fn schema() -> Value {
    let generated = serde_json::to_value(schema_for!(ProtocolSchema)).expect("schema serializes");
    let draft = generated
        .get("$schema")
        .cloned()
        .unwrap_or_else(|| json!("https://json-schema.org/draft/2020-12/schema"));

    let mut definitions: Map<String, Value> = generated
        .get("$defs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    definitions.remove("ProtocolSchema");

    // Sorted so the committed file is stable and diffs are readable.
    let definitions = definitions.into_iter().collect::<BTreeMap<_, _>>();

    json!({
        "$schema": draft,
        "title": "TesseraProtocol",
        "x-protocol-version": PROTOCOL_VERSION,
        "$defs": definitions,
    })
}
