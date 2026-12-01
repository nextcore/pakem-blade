# Pakem Blade Compiler V2 — Rencana Migrasi Bertahap

Dokumen ini merangkum rute migrasi dari implementasi regex saat ini menuju arsitektur:
`Source → Lexer → Parser → AST → Compiler → Cache → Renderer → HTML`

---

## Prinsip Migrasi
1. **Zero Breaking Change pada Public API:** `BladeEngine`, `BladeContext`, `BladePluginRunner`, `register_global_directive`, dan seluruh direktif existing tetap berfungsi identik.
2. **Modularisasi Bertahap:** Memecah `src/lib.rs` (3.108 baris) menjadi modul internal (`lexer.rs`, `parser.rs`, `ast.rs`, `compiler.rs`, `cache.rs`, `renderer.rs`, `expr.rs`) sambil tetap mengekspor API yang sama dari `lib.rs`.
3. **Dual-Path Verification:** Selama Phase 2–4, engine regex lama tetap dipertahankan untuk uji paritas (*golden output comparison*) sebelum jalur AST dijadikan default.

---

## Peta File Target (Rencana Fase)

| Fase | Target | Modul / File yang Akan Ditambah atau Disentuh |
|---|---|---|
| **Phase 0 (Selesai)** | Audit & baseline | `docs/blade-v2/{audit.md, syntax-compatibility.md, migration-plan.md}` |
| **Phase 1 (Berikutnya)** | Grammar, Token Model & Diagnostics Spec | `docs/blade-v2/{grammar.md, token-model.md, errors.md}` |
| **Phase 2** | Lexer / Tokenizer dengan `Span` (`line:col`) | `src/lexer.rs` + unit test token & error delimiter |
| **Phase 3** | Parser & AST + validasi nesting | `src/ast.rs`, `src/parser.rs` + test nesting & unclosed block |
| **Phase 4** | Integrasi Renderer + eliminasi `.unwrap()` ekspresi | `src/renderer.rs`, `src/expr.rs` + test paritas old vs new |
| **Phase 5** | Compiled Cache (versioned key + hash + dev/prod mode) | `src/cache.rs` + test cache hit/invalidation |
| **Phase 6** | Konstruk Lanjutan (Layout, Include, Components, Slots, Custom Directives) | Validasi path aman (anti traversal) & integrasi penuh |
| **Phase 7** | Benchmark, Hardening & Pelepasan `regex` | `benches/blade_bench.rs` (cold compile vs warm render) |

---

## Rekomendasi Immediate Next Step
Setujui hasil **Phase 0** ini terlebih dahulu, lalu lanjutkan ke **Phase 1 — Grammar, Token Model, dan Diagnostics Design** sebelum menulis kode Lexer/AST.
