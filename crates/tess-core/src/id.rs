//! Stable node IDs (`03 §4.1`).

use crate::NodeKind;

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SEPARATOR: u8 = 0x1f;

/// A stable, content-independent node id, rendered as `n_` + Crockford base32.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(String);

impl NodeId {
    /// Derives an id exactly as `03 §4.1` specifies.
    ///
    /// `package_key` is the manifest path and package name, not a display path.
    /// `disambiguator` is empty for unique symbols.
    pub fn derive(
        language: &str,
        package_key: &str,
        qualified_name: &str,
        kind: NodeKind,
        disambiguator: &str,
    ) -> Self {
        let mut hasher = blake3::Hasher::new();
        for part in [language, package_key, qualified_name, kind.as_str()] {
            hasher.update(part.as_bytes());
            hasher.update(&[SEPARATOR]);
        }
        hasher.update(disambiguator.as_bytes());

        let digest = hasher.finalize();
        Self(format!("n_{}", encode_base32(&digest.as_bytes()[..16])))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A short content hash for a disambiguator: 8 bytes as lowercase hex.
pub fn short_hash(text: &str) -> String {
    let digest = blake3::hash(text.as_bytes());
    let mut out = String::with_capacity(16);
    for byte in &digest.as_bytes()[..8] {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The evidence snippet hash an edge id is built from (`03 §4.2`).
pub fn snippet_hash(bytes: &[u8]) -> String {
    let digest = blake3::hash(bytes);
    let mut out = String::with_capacity(67);
    out.push_str("b3:");
    for byte in digest.as_bytes() {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Crockford base32: no padding, alphabet without I, L, O and U.
pub(crate) fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(26);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = ((buffer >> bits) & 0x1f) as usize;
            out.push(CROCKFORD[index] as char);
        }
    }
    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(CROCKFORD[index] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_prefixed_and_uses_the_crockford_alphabet() {
        let id = NodeId::derive(
            "rust",
            "Cargo.toml::demo",
            "demo::Point",
            NodeKind::Struct,
            "",
        );
        let body = id.as_str().strip_prefix("n_").expect("n_ prefix");

        assert_eq!(body.len(), 26, "128 bits encode to 26 base32 characters");
        assert!(
            body.chars().all(|c| CROCKFORD.contains(&(c as u8))),
            "unexpected character in {body}"
        );
    }

    #[test]
    fn identity_ignores_position_and_content_only_differs_with_inputs() {
        let a = NodeId::derive(
            "rust",
            "Cargo.toml::demo",
            "demo::Point",
            NodeKind::Struct,
            "",
        );
        let b = NodeId::derive(
            "rust",
            "Cargo.toml::demo",
            "demo::Point",
            NodeKind::Struct,
            "",
        );
        let c = NodeId::derive(
            "rust",
            "Cargo.toml::demo",
            "demo::Point",
            NodeKind::Struct,
            "0",
        );
        let d = NodeId::derive(
            "rust",
            "Cargo.toml::demo",
            "demo::Point",
            NodeKind::Enum,
            "",
        );

        assert_eq!(a, b);
        assert_ne!(a, c, "the disambiguator must change the id");
        assert_ne!(a, d, "the kind must change the id");
    }
}
