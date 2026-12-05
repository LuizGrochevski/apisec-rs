# apisec-rs 🛡️🦀

**English** | [Português (BR)](README.pt-BR.md)

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Tokio](https://img.shields.io/badge/Tokio-async-blue?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Android%20(Termux)-green?style=for-the-badge)
![OWASP](https://img.shields.io/badge/OWASP-API%20Top%2010-red?style=for-the-badge)
[![CI](https://github.com/LuizGrochevski/apisec-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/LuizGrochevski/apisec-rs/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)

apisec-rs is an API security testing tool written in **Rust**. It reads an **OpenAPI/Swagger** spec and tests a live API for common flaws — going beyond spec-conformance validation into real exploitation attempts.

It belongs to the same family of security projects as **[Sentinel-RS](https://github.com/LuizGrochevski/Sentinel-RS)**, **Subleak-RS** and **TrapRS**.

---

## ⚡ Quick start

```bash
cargo install --git https://github.com/LuizGrochevski/apisec-rs
apisec-rs --spec ./openapi.json --target https://api.example.com
```

---

## 🚀 Features

- 📥 Reads a local **OpenAPI/Swagger** spec (JSON/YAML) or one from a URL
- 🔓 **Broken authentication** detection (OWASP API2) with real, schema-valid requests
- 🕵️ Heuristic **IDOR/BOLA** detection (OWASP API1)
- 🧱 **Missing security headers** check (HSTS, CSP, X-Frame-Options, X-Content-Type-Options)
- 🚦 **Missing rate limiting** check via a burst of requests
- 🧬 Automatic generation of **minimal valid payloads** from the schema (`$ref` resolution, required fields)
- 🔗 Automatic substitution of required **path and query params** with dummy values
- 📊 Report export in **JSON and Markdown**, plus colored terminal output

---

## 🧠 Architecture

```
OpenAPI/Swagger spec (file or URL)
   ↓
Spec parser ($ref resolution, path/query params, request body)
   ↓
Real request generation (minimal valid payload)
   ↓
Concurrent checks
   ├── Broken Authentication (2xx without a token = confirmed)
   ├── IDOR/BOLA (multiple IDs returning success)
   ├── Missing Security Headers
   └── Missing Rate Limiting (burst of requests)
   ↓
Report (colored terminal, JSON, Markdown)
```

---

## 🛠️ Tech stack

| Technology | Purpose |
|---|---|
| Rust | Main language |
| Tokio | Async runtime |
| Reqwest | HTTP client |
| Clap | CLI arguments |
| Serde / serde_json | JSON serialization |
| serde_yaml | YAML spec parsing |
| Colored | Colored terminal output |
| Anyhow | Error handling |

---

## 📦 Installation

### With cargo
```bash
cargo install --git https://github.com/LuizGrochevski/apisec-rs
```

### From source (Linux)
```bash
git clone https://github.com/LuizGrochevski/apisec-rs.git
cd apisec-rs
cargo build --release
```

### Termux (Android/ARM)
```bash
pkg update && pkg upgrade
pkg install rust clang make git
git clone https://github.com/LuizGrochevski/apisec-rs.git
cd apisec-rs
cargo build --release
```

---

## 📄 Usage examples

**Basic test against a public API**
```bash
./apisec-rs \
  --spec https://petstore3.swagger.io/api/v3/openapi.json \
  --target https://petstore3.swagger.io/api/v3
```

**With an auth token (used by the checks that need a valid session)**
```bash
./apisec-rs --spec ./openapi.json --target https://api.example.com --token YOUR_TOKEN_HERE
```

**Exporting a Markdown report**
```bash
./apisec-rs \
  --spec https://petstore3.swagger.io/api/v3/openapi.json \
  --target https://petstore3.swagger.io/api/v3 \
  --output markdown --out-file report.md
```

**Exporting a JSON report**
```bash
./apisec-rs --spec ./openapi.json --target https://api.example.com --output json --out-file report.json
```

---

## 📊 Sample output

```
Loaded 19 endpoints from spec
[HIGH] GET /pet/findByStatus — Endpoint declares auth required but returned 200 (success) without any token, using a real generated request (broken_auth)
[HIGH] DELETE /pet/{petId} — Endpoint declares auth required but returned 200 (success) without any token, using a real generated request (broken_auth)
[MEDIUM] GET /pet/{petId} — Returned success for 2 different petId values (3, 9999) with no observable ownership check — possible IDOR/BOLA (OWASP API1) (possible_idor)
[MEDIUM] POST /pet — Missing headers: strict-transport-security, x-content-type-options, x-frame-options, content-security-policy (missing_security_headers)
[LOW] GET /pet/findByTags — No 429 seen after 20 rapid requests — rate limiting may be absent (missing_rate_limit)

48 findings total
Report written to report.md
```

---

## 🔓 Broken Authentication (OWASP API2)

For every endpoint the spec declares as requiring authentication, apisec-rs builds a **real, schema-valid** request (with body and path/query params filled in) and sends it **without any token**.

- A **2xx** response is reported as a **confirmed HIGH** — real proof that authentication was bypassed.
- A **400/404/500** response is reported separately as **inconclusive** (with an excerpt of the response), since a validation error proves nothing about authentication itself.

This distinction removes the false positives that simpler tools tend to produce by treating any non-401/403 response as a security failure.

---

## 🕵️ IDOR / BOLA (OWASP API1)

For `GET` endpoints with a single ID-type path param, apisec-rs tries several values (including IDs outside the expected range). If two or more return success with no observable ownership differentiation, the finding is reported as **MEDIUM** for manual verification — fully confirming an IDOR requires two real user accounts, so the tool is honest about that limitation.

---

## 🛣️ Roadmap

- [x] OpenAPI/Swagger spec parsing (local file or URL)
- [x] Real payload generation from the schema (`$ref` resolution)
- [x] Substitution of required path and query params
- [x] Broken authentication check (no false positives)
- [x] Heuristic IDOR/BOLA check
- [x] Missing security headers check
- [x] Missing rate limiting check
- [x] Report export in JSON and Markdown
- [ ] OAuth2/API-key flow support in authenticated checks
- [ ] Configurable request rate in the rate limiting check
- [ ] HTML report export

---

## 👨‍💻 Author

**Luiz Felipe Grochevski** — [LinkedIn](https://www.linkedin.com/in/luiz-felipe-grochevski) | [GitHub](https://github.com/LuizGrochevski)

---

## ⚠️ Disclaimer

This project is intended solely for educational and lab purposes and for authorized audits in controlled environments. Only use it against your own APIs or with explicit permission — the tool sends unauthenticated requests, including write operations (POST/PUT/DELETE), to the target.

## License

[MIT](LICENSE)
