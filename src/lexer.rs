//! Pakem Blade Compiler V2 — Lexer / Tokenizer (Phase 2)
//!
//! Memindai source template Blade dalam satu pass (single-pass) menjadi deretan [`Token`]
//! dengan informasi posisi [`Span`] (`start`, `end`, `line`, `col`).
//! Modul ini tidak mengeksekusi ekspresi dan belum menggantikan renderer existing.

use std::fmt;

/// Posisi rentang byte dan baris/kolom (1-indexed) pada source template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Byte offset awal (inklusif).
    pub start: usize,
    /// Byte offset akhir (eksklusif).
    pub end: usize,
    /// Nomor baris berbasis 1.
    pub line: u32,
    /// Nomor kolom berbasis 1 (hitungan karakter UTF-8).
    pub col: u32,
}

impl Span {
    pub const fn new(start: usize, end: usize, line: u32, col: u32) -> Self {
        Self {
            start,
            end,
            line,
            col,
        }
    }
}

/// Token hasil pemindaian leksikal template Blade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    pub span: Span,
}

/// Jenis token pada grammar Pakem Blade V2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind<'a> {
    /// Teks HTML/statis biasa di luar tag Blade.
    Text(&'a str),

    /// Komentar Blade: `{{-- ... --}}`.
    Comment(&'a str),

    /// Output ter-escape HTML secara default: `{{ expr }}`.
    EchoEscaped { raw_expr: &'a str },

    /// Output mentah tanpa escape: `{!! expr !!}`.
    EchoRaw { raw_expr: &'a str },

    /// Direktif Blade: `@nama` atau `@nama(argumen)`.
    Directive {
        name: &'a str,
        args: Option<&'a str>,
    },

    /// Tag pembuka komponen: `<x-nama attrs...>` atau self-closing `<x-nama attrs... />`.
    ComponentOpen {
        name: &'a str,
        raw_attrs: &'a str,
        self_closing: bool,
    },

    /// Tag penutup komponen: `</x-nama>`.
    ComponentClose { name: &'a str },

    /// Akhir input template.
    Eof,
}

/// Kategori error terstruktur untuk Lexer/Parser/Renderer Blade V2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BladeErrorKind {
    UnterminatedComment,
    UnterminatedEcho,
    UnterminatedDirectiveArgs,
    UnterminatedStringLiteral,
    UnterminatedComponentTag,
    UnexpectedClosingDirective,
    UnclosedDirectiveBlock,
    MismatchedClosingDirective,
    EmptyDirectiveCondition,
    InvalidSwitchStructure,
    TemplateNotFound,
    RecursionLimitExceeded,
    InvalidTemplatePath,
    InvalidExpressionSyntax,
}

/// Error terstruktur dengan lokasi sumber (`Span`) dan saran perbaikan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BladeError {
    pub kind: BladeErrorKind,
    pub template: Option<String>,
    pub span: Option<Span>,
    pub message: String,
    pub hint: Option<String>,
}

impl BladeError {
    pub fn new(kind: BladeErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self {
            kind,
            template: None,
            span: Some(span),
            message: message.into(),
            hint: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        self.template = Some(template.into());
        self
    }
}

impl fmt::Display for BladeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let loc = match (&self.template, self.span) {
            (Some(t), Some(s)) => format!(" {}:{}:{}", t, s.line, s.col),
            (None, Some(s)) => format!(" {}:{}", s.line, s.col),
            (Some(t), None) => format!(" {}", t),
            (None, None) => String::new(),
        };
        write!(
            f,
            "[BladeError::{:?}]{}\n  {}",
            self.kind, loc, self.message
        )?;
        if let Some(hint) = &self.hint {
            write!(f, "\n  Hint: {}", hint)?;
        }
        Ok(())
    }
}

impl std::error::Error for BladeError {}

/// Daftar at-rule CSS umum yang bukan direktif Blade jika tidak diikuti `(`.
const CSS_AT_RULES: &[&str] = &[
    "media",
    "keyframes",
    "import",
    "font-face",
    "charset",
    "supports",
    "layer",
    "page",
    "namespace",
    "property",
    "container",
    "scope",
];

/// Memindai `source` menjadi daftar [`Token`] (diakhiri [`TokenKind::Eof`]).
///
/// Dijamin tidak pernah `panic!` untuk input cacat; mengembalikan [`BladeError`] terstruktur.
pub fn tokenize(source: &str) -> Result<Vec<Token<'_>>, BladeError> {
    Lexer::new(source).tokenize_all()
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn advance_ascii(&mut self, n: usize) {
        for &b in &self.bytes[self.pos..self.pos + n] {
            if b == b'\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        self.pos += n;
    }

    fn advance_char(&mut self) -> Option<char> {
        let ch = self.rest().chars().next()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn tokenize_all(&mut self) -> Result<Vec<Token<'a>>, BladeError> {
        let mut tokens = Vec::new();
        let mut text_start = self.pos;
        let mut text_line = self.line;
        let mut text_col = self.col;

        while !self.is_eof() {
            let b = self.bytes[self.pos];

            if b == b'{' {
                if self.rest().starts_with("{{--") {
                    Self::flush_text(
                        &mut tokens,
                        self.src,
                        text_start,
                        self.pos,
                        text_line,
                        text_col,
                    );
                    tokens.push(self.scan_comment()?);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
                if self.rest().starts_with("{{") {
                    Self::flush_text(
                        &mut tokens,
                        self.src,
                        text_start,
                        self.pos,
                        text_line,
                        text_col,
                    );
                    tokens.push(self.scan_echo_escaped()?);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
                if self.rest().starts_with("{!!") {
                    Self::flush_text(
                        &mut tokens,
                        self.src,
                        text_start,
                        self.pos,
                        text_line,
                        text_col,
                    );
                    tokens.push(self.scan_echo_raw()?);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
            } else if b == b'@' && self.is_directive_start(text_start) {
                if let Some(tok) =
                    self.try_scan_directive(text_start, text_line, text_col, &mut tokens)?
                {
                    tokens.push(tok);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
            } else if b == b'<' {
                if self.rest().starts_with("</x-") {
                    Self::flush_text(
                        &mut tokens,
                        self.src,
                        text_start,
                        self.pos,
                        text_line,
                        text_col,
                    );
                    tokens.push(self.scan_component_close()?);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
                if self.rest().starts_with("<x-") {
                    Self::flush_text(
                        &mut tokens,
                        self.src,
                        text_start,
                        self.pos,
                        text_line,
                        text_col,
                    );
                    tokens.push(self.scan_component_open()?);
                    text_start = self.pos;
                    text_line = self.line;
                    text_col = self.col;
                    continue;
                }
            }

            self.advance_char();
        }

        Self::flush_text(
            &mut tokens,
            self.src,
            text_start,
            self.pos,
            text_line,
            text_col,
        );
        tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(self.pos, self.pos, self.line, self.col),
        });
        Ok(tokens)
    }

    fn flush_text(
        tokens: &mut Vec<Token<'a>>,
        src: &'a str,
        start: usize,
        end: usize,
        line: u32,
        col: u32,
    ) {
        if end > start {
            tokens.push(Token {
                kind: TokenKind::Text(&src[start..end]),
                span: Span::new(start, end, line, col),
            });
        }
    }

    fn is_directive_start(&self, text_start: usize) -> bool {
        if self.pos > text_start {
            let prev = self.bytes[self.pos - 1];
            if prev.is_ascii_alphanumeric() || prev == b'_' || prev == b'.' || prev == b'-' {
                return false;
            }
        }
        self.bytes
            .get(self.pos + 1)
            .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
    }

    fn scan_comment(&mut self) -> Result<Token<'a>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(4); // "{{--"
        let inner_start = self.pos;

        while !self.is_eof() {
            if self.rest().starts_with("--}}") {
                let inner_end = self.pos;
                self.advance_ascii(4);
                return Ok(Token {
                    kind: TokenKind::Comment(&self.src[inner_start..inner_end]),
                    span: Span::new(start, self.pos, line, col),
                });
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedComment,
            Span::new(start, self.pos, line, col),
            "Komentar Blade `{{--` tidak ditutup dengan `--}}`.",
        )
        .with_hint("Tambahkan `--}}` untuk menutup komentar."))
    }

    fn scan_echo_escaped(&mut self) -> Result<Token<'a>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(2); // "{{"
        let expr_start = self.pos;

        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b == b'\'' || b == b'"' {
                self.scan_quoted_literal(b)?;
                continue;
            }
            if self.rest().starts_with("}}") {
                let expr_end = self.pos;
                self.advance_ascii(2);
                return Ok(Token {
                    kind: TokenKind::EchoEscaped {
                        raw_expr: self.src[expr_start..expr_end].trim(),
                    },
                    span: Span::new(start, self.pos, line, col),
                });
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedEcho,
            Span::new(start, self.pos, line, col),
            "Ekspresi `{{` tidak ditutup dengan `}}`.",
        )
        .with_hint("Tambahkan `}}` untuk menutup interpolasi."))
    }

    fn scan_echo_raw(&mut self) -> Result<Token<'a>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(3); // "{!!"
        let expr_start = self.pos;

        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b == b'\'' || b == b'"' {
                self.scan_quoted_literal(b)?;
                continue;
            }
            if self.rest().starts_with("!!}") {
                let expr_end = self.pos;
                self.advance_ascii(3);
                return Ok(Token {
                    kind: TokenKind::EchoRaw {
                        raw_expr: self.src[expr_start..expr_end].trim(),
                    },
                    span: Span::new(start, self.pos, line, col),
                });
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedEcho,
            Span::new(start, self.pos, line, col),
            "Ekspresi raw `{!!` tidak ditutup dengan `!!}`.",
        )
        .with_hint("Tambahkan `!!}` untuk menutup raw echo."))
    }

    fn try_scan_directive(
        &mut self,
        text_start: usize,
        text_line: u32,
        text_col: u32,
        tokens: &mut Vec<Token<'a>>,
    ) -> Result<Option<Token<'a>>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;

        // Hitung panjang nama direktif tanpa memajukan cursor dulu
        let mut name_end = self.pos + 1;
        while name_end < self.bytes.len()
            && (self.bytes[name_end].is_ascii_alphanumeric() || self.bytes[name_end] == b'_')
        {
            name_end += 1;
        }
        let name = &self.src[self.pos + 1..name_end];

        // Cek apakah ada spasi horizontal lalu '('
        let mut lookahead = name_end;
        while lookahead < self.bytes.len()
            && (self.bytes[lookahead] == b' ' || self.bytes[lookahead] == b'\t')
        {
            lookahead += 1;
        }
        let has_parens = lookahead < self.bytes.len() && self.bytes[lookahead] == b'(';

        // Pertahankan CSS @at-rule sebagai Text jika tidak diikuti '('
        if !has_parens && CSS_AT_RULES.iter().any(|r| r.eq_ignore_ascii_case(name)) {
            return Ok(None);
        }

        Self::flush_text(tokens, self.src, text_start, start, text_line, text_col);
        self.advance_ascii(name_end - start);

        if !has_parens {
            return Ok(Some(Token {
                kind: TokenKind::Directive { name, args: None },
                span: Span::new(start, self.pos, line, col),
            }));
        }

        // Majukan ke '('
        self.advance_ascii(lookahead - self.pos);
        let paren_start = self.pos;
        let paren_line = self.line;
        let paren_col = self.col;
        self.advance_ascii(1); // '('

        let args_start = self.pos;
        let mut depth = 1usize;

        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b == b'\'' || b == b'"' {
                self.scan_quoted_literal(b)?;
                continue;
            }
            if b == b'(' {
                depth += 1;
                self.advance_ascii(1);
                continue;
            }
            if b == b')' {
                depth -= 1;
                if depth == 0 {
                    let args_end = self.pos;
                    self.advance_ascii(1);
                    return Ok(Some(Token {
                        kind: TokenKind::Directive {
                            name,
                            args: Some(self.src[args_start..args_end].trim()),
                        },
                        span: Span::new(start, self.pos, line, col),
                    }));
                }
                self.advance_ascii(1);
                continue;
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedDirectiveArgs,
            Span::new(paren_start, self.pos, paren_line, paren_col),
            format!("Argumen direktif `@{}(` tidak ditutup dengan `)`.", name),
        )
        .with_hint("Periksa tanda kurung yang belum tertutup pada argumen direktif."))
    }

    fn scan_component_open(&mut self) -> Result<Token<'a>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(3); // "<x-"

        let name_start = self.pos;
        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b':') {
                self.advance_ascii(1);
            } else {
                break;
            }
        }
        let name = &self.src[name_start..self.pos];
        if name.is_empty() {
            return Err(BladeError::new(
                BladeErrorKind::UnterminatedComponentTag,
                Span::new(start, self.pos, line, col),
                "Nama komponen `<x-...>` tidak boleh kosong.",
            ));
        }

        let attrs_start = self.pos;
        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b == b'\'' || b == b'"' {
                self.scan_quoted_literal(b)?;
                continue;
            }
            if b == b'>' {
                let raw_end = self.pos;
                let before = self.src[attrs_start..raw_end].trim_end();
                let (raw_attrs, self_closing) = if let Some(stripped) = before.strip_suffix('/') {
                    (stripped.trim(), true)
                } else {
                    (before.trim(), false)
                };
                self.advance_ascii(1); // '>'
                return Ok(Token {
                    kind: TokenKind::ComponentOpen {
                        name,
                        raw_attrs,
                        self_closing,
                    },
                    span: Span::new(start, self.pos, line, col),
                });
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedComponentTag,
            Span::new(start, self.pos, line, col),
            format!("Tag komponen `<x-{}` tidak ditutup dengan `>`.", name),
        ))
    }

    fn scan_component_close(&mut self) -> Result<Token<'a>, BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(4); // "</x-"

        let name_start = self.pos;
        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b':') {
                self.advance_ascii(1);
            } else {
                break;
            }
        }
        let name = &self.src[name_start..self.pos];

        while !self.is_eof() && self.bytes[self.pos].is_ascii_whitespace() {
            self.advance_ascii(1);
        }

        if !self.is_eof() && self.bytes[self.pos] == b'>' {
            self.advance_ascii(1);
            return Ok(Token {
                kind: TokenKind::ComponentClose { name },
                span: Span::new(start, self.pos, line, col),
            });
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedComponentTag,
            Span::new(start, self.pos, line, col),
            format!(
                "Tag penutup komponen `</x-{}` tidak ditutup dengan `>`.",
                name
            ),
        ))
    }

    fn scan_quoted_literal(&mut self, quote: u8) -> Result<(), BladeError> {
        let start = self.pos;
        let line = self.line;
        let col = self.col;
        self.advance_ascii(1); // opening quote

        while !self.is_eof() {
            let b = self.bytes[self.pos];
            if b == b'\\' {
                self.advance_ascii(1);
                if !self.is_eof() {
                    self.advance_char();
                }
                continue;
            }
            if b == quote {
                self.advance_ascii(1);
                return Ok(());
            }
            self.advance_char();
        }

        Err(BladeError::new(
            BladeErrorKind::UnterminatedStringLiteral,
            Span::new(start, self.pos, line, col),
            format!("String literal `{}` tidak ditutup.", quote as char),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_basic_tokens_and_spans() {
        let src = "{{-- note --}}\n<h1>{{ $title }}</h1>\n<div>{!! $raw !!}</div>";
        let tokens = tokenize(src).expect("valid template");

        assert_eq!(tokens[0].kind, TokenKind::Comment(" note "));
        assert_eq!(tokens[0].span, Span::new(0, 14, 1, 1));

        assert_eq!(tokens[1].kind, TokenKind::Text("\n<h1>"));
        assert_eq!(tokens[1].span, Span::new(14, 19, 1, 15));

        assert_eq!(
            tokens[2].kind,
            TokenKind::EchoEscaped { raw_expr: "$title" }
        );
        assert_eq!(tokens[2].span.line, 2);
        assert_eq!(tokens[2].span.col, 5);

        assert_eq!(tokens[4].kind, TokenKind::EchoRaw { raw_expr: "$raw" });
        assert_eq!(tokens[4].span.line, 3);
        assert!(matches!(tokens.last().unwrap().kind, TokenKind::Eof));
    }

    #[test]
    fn test_lexer_nested_parens_and_quoted_delimiters() {
        let src = r#"@if(count($items) > 0 && $role == 'admin (super) }}'){{ "ok }}" }}@endif"#;
        let tokens = tokenize(src).expect("balanced delimiters and quotes");

        assert_eq!(
            tokens[0].kind,
            TokenKind::Directive {
                name: "if",
                args: Some(r#"count($items) > 0 && $role == 'admin (super) }}'"#),
            }
        );
        assert_eq!(
            tokens[1].kind,
            TokenKind::EchoEscaped {
                raw_expr: r#""ok }}""#
            }
        );
        assert_eq!(
            tokens[2].kind,
            TokenKind::Directive {
                name: "endif",
                args: None
            }
        );
    }

    #[test]
    fn test_lexer_preserves_emails_and_css_at_rules() {
        let src = "<style>@media screen { body {} }</style><p>admin@pakem.my.id</p>@csrf";
        let tokens = tokenize(src).expect("valid html with email and css");

        assert_eq!(
            tokens[0].kind,
            TokenKind::Text("<style>@media screen { body {} }</style><p>admin@pakem.my.id</p>")
        );
        assert_eq!(
            tokens[1].kind,
            TokenKind::Directive {
                name: "csrf",
                args: None
            }
        );
    }

    #[test]
    fn test_lexer_components_and_slots() {
        let src =
            r#"<x-alert type="info" /><x-card :count="$n"><x-slot:header>Judul</x-slot></x-card>"#;
        let tokens = tokenize(src).expect("valid components");

        assert_eq!(
            tokens[0].kind,
            TokenKind::ComponentOpen {
                name: "alert",
                raw_attrs: r#"type="info""#,
                self_closing: true,
            }
        );
        assert_eq!(
            tokens[1].kind,
            TokenKind::ComponentOpen {
                name: "card",
                raw_attrs: r#":count="$n""#,
                self_closing: false,
            }
        );
        assert_eq!(
            tokens[2].kind,
            TokenKind::ComponentOpen {
                name: "slot:header",
                raw_attrs: "",
                self_closing: false,
            }
        );
        assert_eq!(tokens[3].kind, TokenKind::Text("Judul"));
        assert_eq!(tokens[4].kind, TokenKind::ComponentClose { name: "slot" });
        assert_eq!(tokens[5].kind, TokenKind::ComponentClose { name: "card" });
    }

    #[test]
    fn test_lexer_malformed_inputs_return_structured_errors_without_panic() {
        let err_comment = tokenize("{{-- unclosed").unwrap_err();
        assert_eq!(err_comment.kind, BladeErrorKind::UnterminatedComment);
        assert_eq!(err_comment.span.unwrap().line, 1);

        let err_echo = tokenize("hi\n{{ $x").unwrap_err();
        assert_eq!(err_echo.kind, BladeErrorKind::UnterminatedEcho);
        assert_eq!(err_echo.span.unwrap().line, 2);

        let err_raw = tokenize("{!! $x").unwrap_err();
        assert_eq!(err_raw.kind, BladeErrorKind::UnterminatedEcho);

        let err_dir = tokenize("@if(count($a) > 0").unwrap_err();
        assert_eq!(err_dir.kind, BladeErrorKind::UnterminatedDirectiveArgs);

        let err_str = tokenize("@if('unclosed)").unwrap_err();
        assert_eq!(err_str.kind, BladeErrorKind::UnterminatedStringLiteral);

        let err_comp = tokenize("<x-card title=\"abc\"").unwrap_err();
        assert_eq!(err_comp.kind, BladeErrorKind::UnterminatedComponentTag);
    }

    #[test]
    fn test_lexer_utf8_multibyte_column_tracking() {
        let src = "Halo 🌍 {{ $nama }}";
        let tokens = tokenize(src).expect("utf8 ok");
        assert_eq!(tokens[0].kind, TokenKind::Text("Halo 🌍 "));
        assert_eq!(tokens[1].kind, TokenKind::EchoEscaped { raw_expr: "$nama" });
        assert_eq!(tokens[1].span.col, 8);
    }
}
