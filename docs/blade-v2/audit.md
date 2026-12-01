# Pakem Blade Compiler V2 — Phase 0 Audit & Baseline

> **Status:** Phase 0 (Audit and Baseline Only — tidak ada rewrite atau perubahan API).  
> **Target Crate:** `pakem-blade` v1.0.5 (`edition = "2024"`, Rust `1.99.1`).  
> **Repository:** `d:\FRAMEWORK RUST\framework_anak_pekalongan\pakem-blade`

---

## 1. Struktur Crate, Module & Integrasi Workspace

| File / Path | Peran |
|---|---|
| `Cargo.toml` | Crate mandiri `pakem-blade` v1.0.5 (`edition = "2024"`, license MIT) |
| `src/lib.rs` | Monolit **3.108 baris** (seluruh engine, regex, evaluator, dan 23 unit test berada di satu file) |
| `framework/src/core/blade.rs` | Re-export penuh `pub use pakem_blade::*;` ke framework inti `pakem` |
| `benches/` | **Belum tersedia** (tidak ada benchmark Blade di `pakem-blade` maupun `framework/benches/`) |

### Dependencies (`Cargo.toml`)
- `regex = "1"`
- `serde = { version = "1.0", features = ["derive"] }`
- `serde_json = "1"`
- `chrono = "0.4"`
- `indonesian-script = "0.1.2"`

---

## 2. Public API Inventory (`src/lib.rs`)

API publik berikut **wajib dijaga kompatibilitasnya** selama migrasi:
- **Context & Helpers:** `BladeContext` (`new`, `insert`, `insert_val`, `get`, `has`, `push_to_stack`, `prepend_to_stack`, `get_stack`, `check_and_mark_once`, `check_user_can`, `check_user_has_role`, `has_error`, `get_error`, `is_truthy`, `eval_val`, `eval_truthy`, `split_concat_tokens`, `find_argument_split`, `find_token_outside_parens`, `split_arguments`, `parse_blade_array`, `format_thousands`, `parse_date_parts`, `format_php_date`, `format_tanggal_indo`, `format_tanggal_eng`)
- **Plugin & Extensibility:** `BladePluginRunner` (trait), `NoopPluginRunner`, `CustomDirectiveHandler`, `RegisteredDirective`, `register_global_directive`
- **Engine:** `BladeEngine` (`templates: HashMap<String, String>`, `plugin_runner: Arc<dyn BladePluginRunner>`, `wasm_filters: HashMap<String, (String, String)>`), `empty()`, `new()`, `with_plugin_runner()`, `register_wasm_filter()`, `reload_templates()`, `render()`, `render_string()`, `eval_expr_with_filters()`, `format_rupiah()`, `slug()`, `production_shield_html()`, `minify_html()`

---

## 3. Alur Template Parsing & Rendering Saat Ini

1. **Source Loading (`reload_templates` / `collect_templates`):**
   - Memindai folder views secara rekursif untuk file `.blade.rs` dan `.html`.
   - Menyimpan source mentah ke `HashMap<String, String>` dengan 3 variasi key (`path/file.blade.rs`, `path/file`, `path.file`).
   - **Belum ada compile/AST cache:** setiap pemanggilan `render()` meng-clone `String` mentah dan menjalankan seluruh pipeline `process_template()` dari awal.
2. **Rendering Pipeline (`process_template`, dibatasi `depth > 25`):**
   - Menggunakan **56 `LazyLock<Regex>`** (baris 1225–1278) + regex custom directive (`GLOBAL_DIRECTIVES`).
   - Menjalankan belasan *pass* `Regex::replace_all` berurutan di atas `String`:
     `RE_COMMENT` → `RE_ONCE` → `process_inheritance` (`@extends`, `@section`, `@yield`, `@hasSection`) → `process_includes` → `process_components` → `@push`/`@prepend`/`@stack` → `normalize_conditionals` → `process_loops` → `process_if_blocks` → `process_switch` → `@csrf`/`@method` → `process_vite` → `process_errors` → `process_attributes` → `process_debug_helpers` → `process_indonesian_script` → `RE_WASM` → `RE_EVAL_IS` → `GLOBAL_DIRECTIVES` → `RE_RAW` → `RE_VAR` → `process_production_shield`.
3. **HTML Escaping & Raw Output:**
   - `{{ expr }}` memanggil `html_escape::encode_safe` (mengganti `&`, `<`, `>`, `"`, `'`) secara default.
   - `{!! expr !!}` merender output mentah (*raw*) tanpa escaping.
   - `encode_safe` melakukan 5× `.replace(...)` berurutan (5 alokasi `String` per interpolasi).

---

## 4. Baseline Test, Lint & Formatting

| Perintah | Hasil |
|---|---|
| `cargo test --offline` | **23 passed; 0 failed** (0 doc-test), selesai dalam `0.04s` |
| `cargo clippy --offline --no-deps` | **0 error**, **37 warnings** (sebagian besar `collapsible_if` dll.) |
| `cargo fmt --check` | **Terdapat perbedaan format** di `src/lib.rs` (banyak baris melebihi panjang standar rustfmt) |
| Benchmark | **Tidak ada benchmark** yang tersedia saat ini |

---

## 5. Temuan Risiko & Bottleneck

### Keamanan (Safety & Security)
1. **Path Traversal pada `@is` / `@script`:** `process_indonesian_script` (baris 2850) langsung memformat `resources/scripts/{script_name}` tanpa normalisasi/penolakan `..` atau path absolut.
2. **Panic pada Expression Evaluator:** `eval_val` dan `eval_truthy` memiliki **6 pemanggilan `.unwrap()`** (baris 728, 813, 935, 954, 1072, 1108) pada parsing tanda kurung `(` / `.get(var).unwrap()`. Template dengan sintaks cacat berisiko memicu panic.
3. **Kontekstual Escaping:** `encode_safe` hanya melakukan HTML text escaping standar, belum membedakan konteks atribut, URL, atau `<script>`/`<style>`.
4. **Raw Output & Script Injection:** `{!! ... !!}`, `@json`, `@dump`/`@dd`, dan `@is` menghasilkan HTML/JS mentah; batas kepercayaan harus terdokumentasi jelas.

### Performa & Arsitektur
1. **Multi-pass Regex & Alokasi String Tinggi:** Setiap `render()` membuat puluhan `String` sementara akibat `replace_all(...).to_string()` berulang-ulang.
2. **Zero Compile Cache:** Template di-parse ulang di setiap request HTTP, padahal template statis tidak berubah di production.
3. **5× Alokasi pada `encode_safe`:** Escaping variabel melakukan 5 pass `.replace()` berturut-turut meskipun input tidak mengandung karakter spesial HTML.
4. **Monolit 3.108 baris:** Seluruh kode ada di `src/lib.rs`, menyulitkan pengujian terisolasi per tahap (lexer/parser/renderer/cache).
