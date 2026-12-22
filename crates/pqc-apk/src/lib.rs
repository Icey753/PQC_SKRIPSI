//! Android APK cryptographic asset extractor (in-memory ZIP, DEX L1-L2, and AXML).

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
