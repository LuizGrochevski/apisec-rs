# apisec-rs 🛡️🦀

[English](README.md) | **Português (BR)**

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Tokio](https://img.shields.io/badge/Tokio-async-blue?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Android%20(Termux)-green?style=for-the-badge)
![OWASP](https://img.shields.io/badge/OWASP-API%20Top%2010-red?style=for-the-badge)
[![CI](https://github.com/LuizGrochevski/apisec-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/LuizGrochevski/apisec-rs/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)

apisec-rs é uma ferramenta de teste de segurança de APIs desenvolvida em **Rust**, que lê uma spec **OpenAPI/Swagger** e testa uma API rodando de verdade em busca de falhas comuns — indo além da validação de conformidade com a spec e partindo para tentativas reais de exploração.

Faz parte da mesma família de projetos de segurança que o **[Sentinel-RS](https://github.com/LuizGrochevski/Sentinel-RS)**, **Subleak-RS** e **TrapRS**.

---

## ⚡ Início rápido

```bash
cargo install --git https://github.com/LuizGrochevski/apisec-rs
apisec-rs --spec ./openapi.json --target https://api.exemplo.com
```

---

## 🚀 Funcionalidades

- 📥 Leitura de spec **OpenAPI/Swagger** local (JSON/YAML) ou via URL
- 🔓 Detecção de **autenticação quebrada** (OWASP API2) com requisições reais e schema-válidas
- 🕵️ Detecção heurística de **IDOR/BOLA** (OWASP API1)
- 🧱 Verificação de **headers de segurança ausentes** (HSTS, CSP, X-Frame-Options, X-Content-Type-Options)
- 🚦 Verificação de **rate limiting ausente** via burst de requisições
- 🧬 Geração automática de **payloads mínimos válidos** a partir do schema (resolução de `$ref`, campos obrigatórios)
- 🔗 Substituição automática de **path params e query params** obrigatórios com valores dummy
- 📊 Exportação de relatórios em **JSON e Markdown**, além do terminal colorido

---

## 🧠 Arquitetura

```
OpenAPI/Swagger Spec (arquivo ou URL)
   ↓
Parser de Spec (resolução de $ref, path/query params, request body)
   ↓
Geração de Requisições Reais (payload mínimo válido)
   ↓
Checks Concorrentes
   ├── Broken Authentication (2xx sem token = confirmado)
   ├── IDOR/BOLA (múltiplos IDs retornando sucesso)
   ├── Missing Security Headers
   └── Missing Rate Limiting (burst de requisições)
   ↓
Relatório (terminal colorido, JSON, Markdown)
```

---

## 🛠️ Tecnologias

| Tecnologia | Uso |
|---|---|
| Rust | Linguagem principal |
| Tokio | Runtime assíncrono |
| Reqwest | Cliente HTTP |
| Clap | CLI arguments |
| Serde / serde_json | Serialização JSON |
| serde_yaml | Parsing de specs YAML |
| Colored | Output colorido no terminal |
| Anyhow | Tratamento de erros |

---

## 📦 Instalação

### Com cargo
```bash
cargo install --git https://github.com/LuizGrochevski/apisec-rs
```

### A partir do código-fonte (Linux)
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

## 📄 Exemplos de uso

**Teste básico contra uma API pública**
```bash
./apisec-rs \
  --spec https://petstore3.swagger.io/api/v3/openapi.json \
  --target https://petstore3.swagger.io/api/v3
```

**Com token de autenticação (usado nos checks que precisam de sessão válida)**
```bash
./apisec-rs --spec ./openapi.json --target https://api.exemplo.com --token SEU_TOKEN_AQUI
```

**Exportando relatório em Markdown**
```bash
./apisec-rs \
  --spec https://petstore3.swagger.io/api/v3/openapi.json \
  --target https://petstore3.swagger.io/api/v3 \
  --output markdown --out-file report.md
```

**Exportando relatório em JSON**
```bash
./apisec-rs --spec ./openapi.json --target https://api.exemplo.com --output json --out-file report.json
```

---

## 📊 Exemplo de saída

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

Para cada endpoint que a spec declara como exigindo autenticação, o apisec-rs monta uma requisição **real e schema-válida** (com body e path/query params preenchidos) e a envia **sem nenhum token**.

- Um retorno **2xx** é reportado como **HIGH confirmado** — prova real de que a autenticação foi contornada.
- Um retorno **400/404/500** é reportado separadamente como **inconclusivo** (com trecho da resposta), já que um erro de validação não prova nada sobre a autenticação em si.

Essa distinção elimina falsos positivos que ferramentas mais simples costumam gerar ao tratar qualquer resposta não-401/403 como uma falha de segurança.

---

## 🕵️ IDOR / BOLA (OWASP API1)

Para endpoints `GET` com um único path param do tipo ID, o apisec-rs testa múltiplos valores (incluindo IDs fora do range esperado). Se dois ou mais retornarem sucesso sem nenhuma diferenciação de dono observável, o achado é reportado como **MEDIUM** para verificação manual — a confirmação total de IDOR exige duas contas de usuário reais, então a ferramenta é honesta sobre essa limitação.

---

## 🛣️ Roadmap

- [x] Parsing de spec OpenAPI/Swagger (arquivo local ou URL)
- [x] Geração de payloads reais a partir do schema (resolução de `$ref`)
- [x] Substituição de path e query params obrigatórios
- [x] Check de autenticação quebrada (sem falsos positivos)
- [x] Check heurístico de IDOR/BOLA
- [x] Check de headers de segurança ausentes
- [x] Check de rate limiting ausente
- [x] Exportação de relatório em JSON e Markdown
- [ ] Suporte a fluxos OAuth2/API-key nos checks autenticados
- [ ] Taxa de requisição configurável no check de rate limiting
- [ ] Exportação de relatório em HTML

---

## 👨‍💻 Autor

**Luiz Felipe Grochevski** — [LinkedIn](https://www.linkedin.com/in/luiz-felipe-grochevski) | [GitHub](https://github.com/LuizGrochevski)

---

## ⚠️ Aviso

Este projeto é destinado exclusivamente para fins educacionais, laboratoriais e auditorias autorizadas em ambientes controlados. Use apenas contra APIs próprias ou com permissão explícita — a ferramenta envia requisições não autenticadas, incluindo operações de escrita (POST/PUT/DELETE), ao alvo.

