# Pakem Blade V2 — Spesifikasi Grammar (Phase 1)

Dokumen ini mendefinisikan batas grammar resmi untuk Pakem Blade V2 berdasarkan audit kode `pakem-blade/src/lib.rs` (Phase 0). **Tidak mengasumsikan ekspresi Rust bebas.**

---

## 1. Struktur Tingkat Template (`Template`)

Sebuah template adalah urutan node:
```ebnf
Template     := Node*
Node         := Text
              | Comment          (* {{ -- ... -- }} *)
              | EchoEscaped      (* {{ expr }} *)
              | EchoRaw          (* {!! expr !!} *)
              | BlockDirective   (* @if ... @endif, @foreach ... @endforeach, dll. *)
              | InlineDirective  (* @extends, @yield, @include, @csrf, @wasm, @eval_is, @is, dll. *)
              | ComponentTag     (* <x-name ... /> atau <x-name ...> ... </x-name> *)
```

### Aturan Delimiter & Escaping
- `{{-- ... --}}`: Komentar Blade, dihapus tanpa output (mendukung multi-baris).
- `{{ expr }}`: **Escaped Echo** — hasil `eval_expr_with_filters(expr)` di-escape HTML (`&`, `<`, `>`, `"`, `'`) secara default.
- `{!! expr !!}`: **Raw Echo** — hasil `eval_expr_with_filters(expr)` ditulis apa adanya (**trust-sensitive / tanpa escaping**).
- Delimiter di dalam string literal (`'...'` atau `"..."`) di dalam ekspresi atau argumen direktif tidak boleh memotong blok lebih awal.

---

## 2. Grammar Ekspresi (`Expr`) & Filter Pipeline

Berdasarkan `BladeContext::eval_val`, `eval_truthy`, dan `BladeEngine::eval_expr_with_filters`:

```ebnf
PipelineExpr := BaseExpr ( '|' FilterCall )*
FilterCall   := Ident
              | Ident ':' ArgList
              | Ident '(' ArgList? ')'

BaseExpr     := '(' BaseExpr ')'
              | BaseExpr ( '+' | '-' ) BaseExpr
              | BaseExpr '??' BaseExpr
              | BoolExpr '?' BaseExpr ':' BaseExpr
              | Literal
              | HelperCall
              | VarPath

VarPath      := '$'? Ident ( '.' Ident | '->' Ident )*
Literal      := StringLiteral | NumberLiteral | 'true' | 'false'
HelperCall   := 'count' '(' VarPath ')'
              | VarPath ( '.count()' | '->count()' )
              | 'old' '(' StringLiteral ( ',' BaseExpr )? ')'
```

### Batasan & Ambiguitas yang Didokumentasikan
1. **Operator `||` vs Filter `|`:** Operator logika `||` tidak boleh dipecah sebagai separator filter pipeline (saat ini ditangani dengan workaround `__LOGICAL_OR__`). Di Lexer/Parser V2, tokenisasi ekspresi membedakan `||` (`OrOr`) dan `|` (`Pipe`).
2. **Tidak ada eksekusi kode Rust arbitrer:** Hanya ekspresi pada grammar di atas, helper bawaan (`count`, `old`, `isset`, `empty`, `can`, `cannot`, `role`, `auth`, `guest`, `production`), serta hook sandbox (`@wasm`, `@eval_is`) yang diizinkan.
3. **Presedensi:** Tanda kurung `(...)` paling tinggi, diikuti aritmatika `+`/`-`, `??` (null coalescing), ternary `? :`, lalu pipeline filter `|` dari kiri ke kanan.

---

## 3. Direktif Blok, Nesting & Terminator

| Pembuka | Cabang / Tengah Opsional | Penutup Wajib | Catatan |
|---|---|---|---|
| `@if(cond)` | `@elseif(cond)`, `@else` | `@endif` | Mendukung nesting tak terbatas |
| `@unless(cond)` | `@else` | `@endif` / `@endunless` | Varian kondisional |
| `@isset(var)` | `@else` | `@endif` / `@endisset` | Varian kondisional |
| `@empty(var)` | `@else` | `@endif` / `@endempty` | Di luar `@forelse` |
| `@auth` / `@guest` | `@else` | `@endif` / `@endauth` / `@endguest` | Status autentikasi |
| `@can(perm)` / `@cannot(perm)` / `@role(r)` | `@else` | `@endif` / `@endcan` / `@endcannot` / `@endrole` | Otorisasi |
| `@production` / `@env(e)` | `@else` | `@endif` / `@endproduction` / `@endenv` | Environment |
| `@foreach(list as item)` | — | `@endforeach` | Menyediakan `$loop` |
| `@forelse(list as item)` | `@empty` | `@endforelse` | `@empty` wajib berada di dalam `@forelse` |
| `@for(init; cond; step)` | — | `@endfor` | Loop indeks |
| `@switch(expr)` | `@case(val)`, `@break`, `@default` | `@endswitch` | Percabangan nilai |
| `@section(name)` | — | `@endsection` / `@stop` / `@show` | Bentuk inline `@section('k', 'v')` tanpa penutup |
| `@push(name)` / `@prepend(name)` | — | `@endpush` / `@endprepend` | Stack |
| `@once` | — | `@endonce` | Deduplikasi render |
| `@error(field)` | — | `@enderror` | Menyediakan `$message` |
| `<x-name ...>` | `<x-slot:name>...</x-slot>` | `</x-name>` | Self-closing `<x-name ... />` tanpa penutup |

---

## 4. Direktif Inline (Tanpa Blok Penutup)
- Layout & Include: `@extends('...')`, `@yield('...', 'default'?)`, `@hasSection('...')`, `@stack('...')`, `@include('...', data?)`, `@includeIf(...)`, `@includeWhen(...)`, `@includeUnless(...)`.
- Form & Helper: `@csrf`, `@method('PUT'|'DELETE'|'PATCH')`, `@checked(...)`, `@selected(...)`, `@disabled(...)`, `@readonly(...)`, `@required(...)`, `@class([...])`, `@style([...])`, `@vite(...)`, `@json(...)`, `@dump(...)`, `@dd(...)`.
- Ekstensi Pakem: `@wasm('plugin', 'func', arg?)`, `@eval_is('file.is', 'func', args...)`, `@is('script')` / `@script('script')`, `@productionShield`, serta custom directive via `register_global_directive`.

---

## 5. Sintaks Belum Didukung / Ambigu (Unresolved)
- Blok `@verbatim ... @endverbatim` atau escape `@@if` / `@{{ ... }}` belum ada di implementasi saat ini — dicatat sebagai kandidat Phase 6 jika dibutuhkan.
- Aritmatika `*`, `/`, `%` di `eval_val` belum didukung (hanya `+` dan `-`).
- Ekspresi bersarang kurung kurawal di dalam `{{ ... }}` (mis. literal objek JS `{ a: 1 }` di dalam `{{ }}`) tidak didukung.
