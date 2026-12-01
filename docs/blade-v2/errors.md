# Pakem Blade V2 — Diagnostics & Error Model (Phase 1)

Dokumen ini mendefinisikan model error terstruktur agar kegagalan parsing atau rendering tidak pernah memicu `panic!` dan selalu memberikan lokasi baris/kolom yang jelas.

---

## 1. Struktur Error (`BladeError`)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BladeError {
    pub kind: BladeErrorKind,
    pub template: Option<String>,
    pub span: Option<Span>,
    pub message: String,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BladeErrorKind {
    // Lexer errors
    UnterminatedComment,
    UnterminatedEcho,
    UnterminatedDirectiveArgs,
    UnterminatedStringLiteral,
    UnterminatedComponentTag,

    // Parser / Nesting errors
    UnexpectedClosingDirective,
    UnclosedDirectiveBlock,
    MismatchedClosingDirective,
    EmptyDirectiveCondition,
    InvalidSwitchStructure,

    // Resolution / Security errors
    TemplateNotFound,
    RecursionLimitExceeded,
    InvalidTemplatePath,      // Anti path-traversal (`..`, absolute path)
    InvalidExpressionSyntax,
}
```

---

## 2. Format Output Diagnostik

Setiap error diformat secara konsisten:
```text
[BladeError::UnclosedDirectiveBlock] views/dashboard.blade.rs:14:5
  Blok `@foreach($users as $user)` tidak memiliki penutup `@endforeach`.
  Hint: Tambahkan `@endforeach` sebelum akhir blok/template.
```

---

## 3. Semantik Escaping & Keamanan

1. **Default Safe Escaping:** Semua `EchoEscaped` (`{{ ... }}`) wajib melewati HTML escape (`&`, `<`, `>`, `"`, `'`).
2. **Explicit Raw Output:** Hanya `EchoRaw` (`{!! ... !!}`), `@json`, `@dump`/`@dd`, dan output `<script>` dari `@is`/`@script` yang melewati escaping — dan didokumentasikan sebagai *trust-sensitive*.
3. **Path Safety:** `@include*`, `@extends`, `<x-component>`, dan `@is`/`@script` wajib memvalidasi nama/path template agar tidak mengandung `..`, null byte, atau absolute path traversal ke luar direktori root yang diizinkan.
4. **Zero-Panic Guarantee:** Seluruh `.unwrap()` pada expression evaluator (`eval_val`/`eval_truthy`) wajib diganti dengan handling `Option`/`Result` di Phase 4.
