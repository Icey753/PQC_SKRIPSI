# pqc-cbom

Package modular inventarisasi Post-Quantum Cryptography (PQC) berbasis **OWASP CycloneDX CBOM 1.6** untuk aplikasi Android (APK/DEX) dan layanan web publik (TLS/X.509).

## Struktur Workspace

```text
pqc-cbom/
├── Cargo.toml               # Root Cargo workspace
├── crates/
│   ├── pqc-core/            # Normalizer, rule engine NIST IR 8547, generator CBOM 1.6 & CSV
│   ├── pqc-apk/             # Ekstraktor ZIP/DEX (L1-L2) & AXML AndroidManifest
│   ├── pqc-tls/             # Probe TLS 2-tahap (X25519MLKEM768 -> classic) & X.509 parser
│   ├── pqc-wasm/            # Binding wasm-bindgen (scan APK di browser)
│   ├── pqc-napi/            # Binding napi-rs (scan APK & TLS di Node.js)
│   └── pqc-cli/             # CLI batch scanner (`pqc-cbom`)
├── bindings/
│   └── js/                  # Wrapper TypeScript & integration test Node/WASM
├── benchmarks/
│   ├── cryptoapi-bench/     # Evaluasi akurasi DEX/APK
│   └── tls-testbed/         # Testbed lokal OpenSSL 3.5+ (hybrid vs classic)
├── experiments/
│   ├── sampling/            # Skrip stratified random sampling F-Droid & layanan web publik
│   └── analysis/            # Estimasi prevalensi, Wilson CI 95%, Cohen's Kappa
└── docs/
    ├── architecture/        # Catatan arsitektur & ADR
    └── bimbingan/           # Log KKB & notula bimbingan
```

## Quickstart

```bash
cargo check --workspace
cargo test --workspace
cargo run -p pqc-cli
```
