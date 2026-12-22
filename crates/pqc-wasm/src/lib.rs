//! WebAssembly (`wasm-bindgen`) entrypoints for client-side APK scanning.

/// Returns the core engine version exposed to WASM callers.
pub fn engine_version() -> &'static str {
    pqc_apk::core_version()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_apk_and_core() {
        assert_eq!(engine_version(), pqc_core::version());
    }
}
