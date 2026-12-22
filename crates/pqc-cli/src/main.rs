//! CLI entrypoint for `pqc-cbom` batch scanning.

fn main() {
    println!(
        "pqc-cbom CLI v{} (apk={}, tls={})",
        pqc_core::version(),
        pqc_apk::core_version(),
        pqc_tls::core_version()
    );
}
