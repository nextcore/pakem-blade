# Pakem Blade V2 — Contoh Spec Valid & Invalid (Phase 1)

Dokumen ini menjadi acuan *test fixtures* untuk Phase 2 (Lexer) dan Phase 3 (Parser/AST).

---

## A. Contoh Template Valid

### 1. Balanced Parentheses & String Quotes
```blade
@if(count($items) > 0 && $user.role == 'admin (super)')
    <p>{{ $user.name ?? 'Tamu' | uppercase }}</p>
@endif
```
- **Ekspektasi:** `@if` menangkap argumen penuh `count($items) > 0 && $user.role == 'admin (super)'` tanpa terpotong pada `)` di dalam `count(...)` maupun di dalam string `'admin (super)'`.

### 2. Escaped vs Raw Output & Komentar
```blade
{{-- Komentar ini tidak muncul di HTML --}}
<h1>{{ $title }}</h1>
<div>{!! $trusted_html !!}</div>
```
- **Ekspektasi:** `{{ $title }}` ter-escape HTML (`<` → `&lt;`), `{!! $trusted_html !!}` tetap mentah, komentar hilang.

### 3. Nested Loops & Conditionals + `@forelse`
```blade
@forelse($orders as $order)
    @if($order.total > 0)
        <span>{{ $order.total | rupiah }}</span>
    @endif
@empty
    <p>Belum ada pesanan.</p>
@endforelse
```

### 4. Komponen & Named Slot
```blade
<x-card title="Ringkasan" :count="$total">
    <x-slot:header>Judul</x-slot>
    Isi utama
</x-card>
```

---

## B. Contoh Template Invalid (Harus Mengembalikan `BladeError`, Bukan Panic)

### 1. Unterminated Echo / Comment
```blade
<p>Halo {{ $user.name</p>
```
- **Error:** `BladeErrorKind::UnterminatedEcho` menunjuk ke `line:col` pembuka `{{`.

### 2. Unclosed Block Directive
```blade
@foreach($items as $item)
    <li>{{ $item }}</li>
```
- **Error:** `BladeErrorKind::UnclosedDirectiveBlock` (`@foreach` tanpa `@endforeach`).

### 3. Mismatched Closing Directive
```blade
@if($ok)
    <p>OK</p>
@endforeach
```
- **Error:** `BladeErrorKind::MismatchedClosingDirective` (mengharapkan `@endif`, menemukan `@endforeach`).

### 4. Unexpected Closing Directive
```blade
<p>Teks</p>
@endif
```
- **Error:** `BladeErrorKind::UnexpectedClosingDirective`.

### 5. Path Traversal pada `@is` / `@include`
```blade
@is('../../etc/passwd')
@include('../../../secret')
```
- **Error:** `BladeErrorKind::InvalidTemplatePath`.
