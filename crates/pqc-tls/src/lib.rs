//! Passive two-stage TLS probe (`X25519MLKEM768` -> classic fallback) and X.509 parser.

/// Returns the underlying `pqc-core` version linked by this extractor.
pub fn core_version() -> &'static str {
    pqc_core::version()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_pqc_core() {
        assert_eq!(core_version(), pqc_core::version());
    }
}
