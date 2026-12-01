# Pakem Blade V2 — Panduan Migrasi & Release Readiness (Phase 7)

## Ringkasan Arsitektur Baru
`pakem-blade` kini menyediakan pipeline terstruktur di samping engine regex lama:
```text
Source -> lexer::tokenize -> parser::parse -> ast::TemplateAst -> cache::TemplateCache -> renderer::render_cached_v2 -> HTML
```

---

## Cara Menggunakan Jalur V2

### 1. Render Sekali (Cold Compile + Render)
```rust
let html = engine.render_v2("dashboard.index", &ctx)?;
// atau dari string:
let html = engine.render_string_v2("<h1>{{ $title }}</h1>", &ctx)?;
```

### 2. Render dengan Cache (Disarankan untuk Production)
```rust
use pakem_blade::cache::{CacheMode, TemplateCache};

let cache = TemplateCache::new(CacheMode::Production); // atau CacheMode::Development
let html = engine.render_cached_v2("dashboard.index", &cache, &ctx)?;
```

---

## Catatan Keamanan & Hardening
1. **Default Escaping:** `{{ expr }}` selalu di-escape HTML via `push_html_escaped()` (fast-path tanpa alokasi jika tidak ada karakter `& < > " '`).
2. **Explicit Raw Output:** Hanya `{!! expr !!}`, `@json`, `@dump`/`@dd`, dan output `<script>` dari `@is`/`@script` yang melewati HTML escaping.
3. **Path Traversal Protection:** `@include*`, `@extends`, `<x-component>`, `@eval_is`, dan `@is`/`@script` menolak `..`, null byte, maupun path absolut dengan `BladeErrorKind::InvalidTemplatePath`.
4. **Zero-Panic Parsing:** Seluruh template cacat mengembalikan `Result<_, BladeError>` beserta lokasi `line:col`.

---

## Catatan Kompatibilitas & Gap
- Engine regex lama (`render()`, `render_string()`) dan dependensi `regex` tetap dipertahankan sementara untuk rollback instan sampai seluruh aplikasi bermigrasi penuh ke `render_v2()` / `render_cached_v2()`.
- `@verbatim ... @endverbatim` dan escape `@@` dicatat sebagai peningkatan opsional pasca-V2.
