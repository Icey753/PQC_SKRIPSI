//! Node.js native (`napi-rs`) entrypoints for APK and TLS scanning.

/// Returns the core engine version exposed to Node.js callers.
pub fn engine_version() -> &'static str {
    let _ = pqc_tls::core_version();
    pqc_apk::core_version()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_all_extractors() {
        assert_eq!(engine_version(), pqc_core::version());
    }
}
