<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-dark.png" />
  <img src="docs/assets/banner-light.png" alt="pqc-cbom — Post-Quantum Cryptography Inventory Engine" width="1000" />
</picture>

<br />

**Modular Post-Quantum Cryptography (PQC) inventory engine in Rust with JavaScript/TypeScript bindings.**

Scans Android APK bytecode (DEX/AXML) and public web services (TLS/X.509), classifies quantum risk<br />
against NIST IR 8547, and emits standardized OWASP CycloneDX CBOM 1.6 JSON and statistical CSV.

[![Version][version-shield]][repo-url]
[![License][license-shield]](LICENSE)
[![Rust][rust-shield]][cargo-manifest]
[![Standard][cbom-shield]][arch-html]
[![NIST][nist-shield]][arch-html]

<br />

<a href="#quickstart"><img alt="Quickstart" src="https://img.shields.io/badge/Quickstart-1E3A8A?style=for-the-badge&logo=rust&logoColor=white" height="38" /></a>
<a href="#architecture"><img alt="Architecture" src="https://img.shields.io/badge/Architecture-0284C7?style=for-the-badge&logo=diagramsdotnet&logoColor=white" height="38" /></a>
<a href="#pqc-readiness-levels"><img alt="Readiness Levels" src="https://img.shields.io/badge/Readiness_Levels-059669?style=for-the-badge&logo=shield&logoColor=white" height="38" /></a>

<br />

<sub>
  <a href="#overview">Overview</a> &middot;
  <a href="#targets--distribution">Targets</a> &middot;
  <a href="#architecture">Architecture</a> &middot;
  <a href="#pqc-readiness-levels">Readiness Levels</a> &middot;
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#evaluation--methodology">Evaluation</a>
</sub>

<br /><br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.png" />
  <img src="docs/assets/architecture-light.png" alt="Arsitektur Modular pqc-cbom (Archify)" width="980" />
</picture>

<sub>
  Modular Cargo workspace architecture generated &amp; verified with Archify (9/9 showcase checks) &mdash;
  automatically adapts to GitHub light and dark themes.
</sub>

</div>

---

## Overview

`pqc-cbom` is a deterministic cryptographic discovery library and CLI designed to bridge the gap between mobile binary auditing and web transport auditing in a single **Post-Quantum Cryptography (PQC)** inventory pipeline:

- **Cross-target discovery** — analyzes Android APK archives in-memory (`DEX` Level 1–2 & `AndroidManifest.xml` AXML) alongside passive two-stage HTTPS/TLS probing (`X25519MLKEM768` hybrid probe with automatic classic fallback + X.509 certificate inspection).
- **Single source of truth (`pqc-core`)** — normalizes JCA/JCE algorithm names, ASN.1 OIDs, and TLS `NamedGroup` values through one NIST IR 8547 rule engine that separates **HNDL** (*Harvest Now, Decrypt Later*) risk from **Forgery** risk and quantum-safe primitives.
- **Multi-runtime bindings** — compiles the exact same Rust core to native CLI (`pqc-cli`), WebAssembly (`pqc-wasm` via `wasm-bindgen`), and Node.js native addons (`pqc-napi` via `napi-rs`) with a 100% output parity target.
- **Standards-first output** — produces **OWASP CycloneDX CBOM 1.6** JSON for tooling interoperability and flat **CSV** summaries ready for stratified prevalence analysis (Wilson 95% CI, precision/recall/F1, Cohen's Kappa).

> [!NOTE]
> Developed as a **Category A7 (Library / Package)** undergraduate thesis artifact at **Politeknik Statistika STIS** (D-IV Komputasi Statistik — Peminatan Sistem Informasi, TA 2026/2027), aligned with **NIST IR 8547**, **NIST FIPS 203/204/205**, **OWASP CycloneDX 1.6**, and the **BSSN PQC Roadmap 2027–2035**.

---

## Targets & Distribution

| Interface | Runtime | Supported Scans | Crate / Path | Status |
| :--- | :--- | :--- | :--- | :--- |
| <img src="https://api.iconify.design/mdi/console.svg?color=%238B949E" width="16" height="16" alt="" /> **CLI Scanner (`pqc-cbom`)** | Native (Windows / Linux / macOS) | APK (DEX/AXML) + Web (TLS/X.509) | [`crates/pqc-cli`](crates/pqc-cli/Cargo.toml) | Scaffolded (`v0.1.0`) |
| <img src="https://api.iconify.design/mdi/nodejs.svg?color=%238B949E" width="16" height="16" alt="" /> **Node.js Native (`pqc-napi`)** | Node.js / CI (`napi-rs`) | APK (DEX/AXML) + Web (TLS/X.509) | [`crates/pqc-napi`](crates/pqc-napi/Cargo.toml) | Scaffolded (`v0.1.0`) |
| <img src="https://api.iconify.design/mdi/web.svg?color=%238B949E" width="16" height="16" alt="" /> **WebAssembly (`pqc-wasm`)** | Browser (`wasm-bindgen`) | APK (in-memory ZIP/DEX/AXML) | [`crates/pqc-wasm`](crates/pqc-wasm/Cargo.toml) | Scaffolded (`v0.1.0`) |
| <img src="https://api.iconify.design/mdi/language-rust.svg?color=%238B949E" width="16" height="16" alt="" /> **Rust Core (`pqc-core`)** | Cargo library | Normalizer, Rule Engine, CBOM 1.6 & CSV | [`crates/pqc-core`](crates/pqc-core/Cargo.toml) | Scaffolded (`v0.1.0`) |
| <img src="https://api.iconify.design/mdi/language-typescript.svg?color=%238B949E" width="16" height="16" alt="" /> **TypeScript Wrapper** | ESM / TypeScript | Unified JS/TS API over WASM & NAPI | [`bindings/js`](bindings/js/package.json) | Scaffolded (`v0.1.0`) |

---

## Architecture

Every subsystem lives inside a single Cargo workspace ([`Cargo.toml`](Cargo.toml)) with strict responsibility boundaries:

| Layer | Crates | Responsibility |
| :--- | :--- | :--- |
| **Extractors** | [`pqc-apk`](crates/pqc-apk/src/lib.rs), [`pqc-tls`](crates/pqc-tls/src/lib.rs) | In-memory ZIP/DEX (`type_ids`, `method_ids`, `const-string`) + AXML parser; two-stage passive TLS probe (`rustls` + `aws-lc-rs`) + `x509-parser` |
| **Core Engine** | [`pqc-core`](crates/pqc-core/src/lib.rs) | Algorithm normalization (JCA/OID/TLS), NIST IR 8547 threat classification, Level 0–3 readiness scoring, CycloneDX CBOM 1.6 JSON & CSV serializers |
| **Bindings & CLI** | [`pqc-wasm`](crates/pqc-wasm/src/lib.rs), [`pqc-napi`](crates/pqc-napi/src/lib.rs), [`pqc-cli`](crates/pqc-cli/src/main.rs) | Browser WASM, Node.js native addon, TypeScript wrapper ([`bindings/js`](bindings/js/src/index.ts)), and batch CLI runner |

<details>
<summary><strong>Workspace Layout &amp; Directory Map</strong></summary>

```text
pqc-cbom/
├── Cargo.toml                         # Root Cargo workspace (edition 2024, resolver 3)
├── LICENSE                            # MIT License
├── .gitattributes                     # Consistent LF line endings & binary asset rules
├── crates/
│   ├── pqc-core/                      # Normalizer, NIST IR 8547 rule engine, CBOM 1.6 & CSV
│   ├── pqc-apk/                       # In-memory ZIP/DEX (L1–L2) & AXML AndroidManifest parser
│   ├── pqc-tls/                       # 2-stage TLS probe (X25519MLKEM768 -> classic) & X.509
│   ├── pqc-wasm/                      # wasm-bindgen bindings (browser APK scanning)
│   ├── pqc-napi/                      # napi-rs bindings (Node.js APK + TLS scanning)
│   └── pqc-cli/                       # CLI batch scanner (`pqc-cbom`)
├── bindings/
│   └── js/                            # TypeScript wrapper & integration tests
├── benchmarks/
│   ├── cryptoapi-bench/               # DEX/APK accuracy benchmark fixtures & scripts
│   └── tls-testbed/                   # Local OpenSSL 3.5+ testbed (hybrid vs classic TLS)
├── experiments/
│   ├── sampling/                      # Stratified random sampling for F-Droid & web services
│   └── analysis/                      # Prevalence estimation, Wilson 95% CI, Cohen's Kappa
└── docs/
    ├── architecture/                  # Archify JSON spec & interactive standalone HTML
    ├── assets/                        # Adaptive light/dark hero banners & architecture PNGs
    └── bimbingan/                     # Thesis supervision logs & design notes
```

</details>

---

## PQC Readiness Levels

`pqc-core` separates quantum threat urgency into three classes — **HNDL Vulnerable** (Shor key exchange: RSA/DH/ECDH → target **ML-KEM / FIPS 203**), **Forgery Vulnerable** (Shor signatures: RSA/ECDSA/EdDSA → target **ML-DSA / FIPS 204** or **SLH-DSA / FIPS 205**), and **Quantum-Safe** (Grover quadratic speedup only: AES-256, SHA-256) — and assigns a deterministic readiness tier per target:

| Level | Web Service (HTTPS :443) | Android Application (DEX References) |
| :---: | :--- | :--- |
| **0** | Does not support TLS 1.3 | Classically weak algorithms detected (`MD5`/`SHA-1` signatures, `DES`, `RSA < 2048`-bit) |
| **1** | TLS 1.3 with classical key exchange only | Classical public-key algorithms only |
| **2** | Hybrid PQC key exchange (`X25519MLKEM768`) + classical X.509 certificate | PQC algorithms coexisting with classical public-key algorithms |
| **3** | PQC / hybrid key exchange **and** PQC / hybrid certificate | PQC algorithms present without quantum-vulnerable public-key algorithms |

<sub>Level 0 takes precedence whenever its criteria are met. Targets with no detected public-key cryptography are recorded as unclassified.</sub>

---

## Quickstart

### Prerequisites

| Tool | Recommended Version | Purpose |
| :--- | :--- | :--- |
| **Rust & Cargo** | Stable (`edition = "2024"`, e.g. `1.85+`) | Workspace build, unit/integration tests, CLI |
| **Node.js** | `20+` / `22+` | TypeScript wrapper (`bindings/js`) & NAPI-RS tests |
| **wasm-pack** *(Stage 3)* | Latest | Building `pqc-wasm` for browser targets |

### Build & Verify from Source

```bash
git clone https://github.com/Icey753/PQC_SKRIPSI.git
cd PQC_SKRIPSI

# Type-check all 6 crates in the workspace
cargo check --workspace

# Run unit tests across all crates
cargo test --workspace

# Run the CLI binary
cargo run -p pqc-cli
```

> [!IMPORTANT]
> The repository is currently at **Stage 0 (Workspace Scaffold)**. Core domain types, extractors, and JS/TS bindings are being implemented incrementally via pull requests (`pqc-core` → `pqc-apk` & `pqc-tls` → `pqc-wasm` & `pqc-napi` → benchmarks & sampling).

---

## Evaluation & Methodology

<details>
<summary><strong>Research Scope, Benchmarks, and Statistical Plan</strong></summary>

1. **Functional & Cross-Target Parity** — unit/integration tests across Rust, JS, and TS; OWASP CycloneDX CBOM 1.6 JSON schema validation; **100% output parity** verification between `pqc-cli`, `pqc-wasm`, and `pqc-napi`.
2. **Detection Accuracy** — precision, recall, F1-score, binomial confidence intervals, and **Cohen's Kappa** against `CryptoAPI-Bench` (compiled to DEX/APK + manual ground-truth labels) and a local **OpenSSL 3.5+** TLS testbed (`X25519MLKEM768` vs classical).
3. **Computational Performance** — per-file and per-domain scan latency, peak memory usage, and binding overhead comparison (native Rust vs WASM vs NAPI-RS).
4. **Real-World Prevalence** — stratified random sampling on **F-Droid** open-source APKs and public HTTPS web services, reporting HNDL/forgery prevalence and Level 0–3 distributions with **95% Wilson score confidence intervals** (explicitly separating edge/CDN-mediated PQC-TLS from classical X.509 certificates).

**Out of Scope:** iOS apps, native `.so`/C++ binaries, Flutter/React Native frameworks, heavy obfuscation, port scanning, server-side source inspection, and full web management portals.

</details>

---

## Ethics & License

> [!WARNING]
> All debugging and active testing are conducted strictly against local testbeds (`CryptoAPI-Bench` and local OpenSSL 3.5+ servers). Public web service scans perform a single passive, rate-limited TLS handshake on port 443, and all empirical findings are reported **exclusively in aggregate and anonymized form**.

Licensed under the [MIT License](LICENSE) — Copyright © 2026 Icey753.

<!-- MARKDOWN LINKS & IMAGES -->
[repo-url]: https://github.com/Icey753/PQC_SKRIPSI
[cargo-manifest]: Cargo.toml
[arch-html]: #architecture
[version-shield]: https://img.shields.io/badge/version-v0.1.0-0284C7?style=flat-square
[license-shield]: https://img.shields.io/badge/license-MIT-059669?style=flat-square
[rust-shield]: https://img.shields.io/badge/rust-edition%202024-EA580C?style=flat-square&logo=rust&logoColor=white
[cbom-shield]: https://img.shields.io/badge/CycloneDX-CBOM%201.6-1E3A8A?style=flat-square
[nist-shield]: https://img.shields.io/badge/NIST-IR%208547-0F172A?style=flat-square
<!-- Dynamic badges to enable after publishing the first GitHub Release:
[version-shield]: https://img.shields.io/github/v/release/Icey753/PQC_SKRIPSI?style=flat-square
-->
