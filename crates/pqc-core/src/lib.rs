//! Core domain types, algorithm normalizer, NIST IR 8547 risk classifier,
//! and CycloneDX CBOM 1.6 / CSV serializers for `pqc-cbom`.

/// Returns the crate version from Cargo metadata.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }
}
