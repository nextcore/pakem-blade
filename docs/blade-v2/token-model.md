# Pakem Blade V2 — Token Model & Source Span (Phase 1)

Dokumen ini mendefinisikan struktur token dan representasi posisi sumber (`Span`) yang akan diimplementasikan di **Phase 2 (`src/lexer.rs`)**.

---

## 1. Source Span (`Span`)

Setiap token dan node AST wajib membawa `Span` tanpa menyalin string sumber secara berlebihan:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Byte offset awal (inklusif) pada source template.
    pub start: usize,
    /// Byte offset akhir (eksklusif) pada source template.
    pub end: usize,
    /// Nomor baris berbasis 1 (1-indexed).
    pub line: u32,
    /// Nomor kolom berbasis 1 (1-indexed, hitungan char/UTF-8).
    pub col: u32,
}
```

Aturan:
- `start <= end` dan keduanya selalu berada pada batas karakter UTF-8 yang valid (`source.is_char_boundary(...)`).
- Pemetaan `line` dan `col` dihitung satu kali saat pemindaian byte (increment `line` pada `\n`, reset `col = 1`).
- Token `Text` dapat menyimpan slice `&'a str` (atau range `start..end`) sehingga *zero-copy*.

---

## 2. Token Model (`Token<'a>`)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind<'a> {
    /// Teks HTML/statis biasa di luar tag Blade.
    Text(&'a str),

    /// Komentar Blade: {{-- ... --}}
    Comment(&'a str),

    /// Output ter-escape default: {{ expr }}
    EchoEscaped { raw_expr: &'a str },

    /// Output mentah tanpa escape: {!! expr !!}
    EchoRaw { raw_expr: &'a str },

    /// Direktif Blade: @nama atau @nama(argumen)
    Directive {
        name: &'a str,
        args: Option<&'a str>,
    },

    /// Tag pembuka komponen: <x-nama attrs...> atau self-closing <x-nama attrs... />
    ComponentOpen {
        name: &'a str,
        raw_attrs: &'a str,
        self_closing: bool,
    },

    /// Tag penutup komponen: </x-nama>
    ComponentClose {
        name: &'a str,
    },

    /// Akhir input.
    Eof,
}
```

---

## 3. Aturan Lexer terhadap Quote & Delimiter Seimbang

1. **String Literal dalam Delimiter:** Saat memindai argumen direktif `@if(...)` atau `{{ ... }}`, tanda `'...'` dan `"..."` (termasuk escape `\'` / `\"`) mengabaikan kurung `)` atau `}}` di dalamnya sampai quote ditutup.
2. **Balanced Parentheses:** Pada `@directive(...)`, Lexer menghitung kedalaman `(` dan `)` di luar string literal. Contoh: `@if(count($items) > 0)` tidak berhenti pada `)` milik `count($items)`.
3. **Email / CSS `@` di HTML:** `@` yang bukan merupakan nama direktif valid (mis. `user@domain.com`, `@media`, `@keyframes`) diperlakukan sebagai `Text`, kecuali cocok dengan direktif terdaftar atau pola direktif Blade.
4. **No Panic:** Jika EOF tercapai sebelum `}}`, `!!}`, `--}}`, atau `)` tertutup, Lexer mengembalikan `BladeError` terstruktur dengan `Span` pembuka (bukan `panic!`).
