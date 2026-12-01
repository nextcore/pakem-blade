# Pakem Blade — Inventaris Kompatibilitas Sintaks (Phase 0)

Semua daftar di bawah diverifikasi langsung dari `pakem-blade/src/lib.rs` dan 23 unit test baseline (`cargo test --offline`: 23 passed).

| Kategori | Sintaks / Direktif | Status Implementasi | Bukti Unit Test |
|---|---|---|---|
| **Komentar** | `{{-- ... --}}` | Didukung (`RE_COMMENT`) | — |
| **Output Escaped** | `{{ $var }}`, `{{ $user.name }}`, `{{ $a ?? 'default' }}` | Didukung (`RE_VAR` + `encode_safe`) | `test_blade_dot_notation`, `test_blade_null_coalescing` |
| **Output Raw** | `{!! $html !!}` | Didukung (`RE_RAW`) | `test_blade_native_and_chained_filters` |
| **Pipeline Filter** | `{{ $n \| rupiah }}`, `\| slug`, `\| uppercase`, `\| limit: 100`, filter WASM | Didukung (`eval_expr_with_filters`) | `test_blade_native_and_chained_filters`, `test_blade_wasm_filter_pipeline` |
| **Layout & Inheritance** | `@extends('...')`, `@section('...', '...')`, `@section ... @endsection/@stop/@show`, `@yield('...', 'default')`, `@hasSection('...')` | Didukung (`process_inheritance`) | `test_blade_extends_and_yield` |
| **Stacks & Once** | `@push('...') ... @endpush`, `@prepend('...') ... @endprepend`, `@stack('...')`, `@once ... @endonce` | Didukung (`RE_PUSH`, `RE_PREPEND`, `RE_STACK`, `RE_ONCE`) | `test_blade_stack_and_push` |
| **Includes** | `@include`, `@includeIf`, `@includeWhen`, `@includeUnless` (+ parameter array) | Didukung (`process_includes`) | `test_blade_include_with_parameters` |
| **Components** | `<x-nama attr="val" :prop="$var" />`, `<x-nama>...</x-nama>`, `<x-slot:name>` / `<x-slot name="...">` | Didukung (`process_components`) | `test_blade_components` |
| **Kondisional** | `@if`, `@elseif`, `@else`, `@endif`, `@unless`, `@isset`, `@empty`, `@auth`, `@guest`, `@can`, `@cannot`, `@role`, `@production`, `@env` | Didukung (`normalize_conditionals` + `process_if_blocks`) | `test_blade_conditionals_nested`, `test_blade_auth_guest` |
| **Loops** | `@foreach ... @endforeach`, `@forelse ... @empty ... @endforelse`, `@for ... @endfor`, variabel `$loop` | Didukung (`process_loops`) | `test_blade_foreach_and_loop_variable`, `test_blade_forelse_empty`, `test_blade_for_loop` |
| **Switch** | `@switch ... @case ... @break ... @default ... @endswitch` | Didukung (`process_switch`) | `test_blade_switch_case` |
| **Form & Validasi** | `@csrf`, `@method('PUT')`, `@error('field') ... @enderror`, `old()` | Didukung | `test_blade_form_validation_and_helpers` |
| **Attribute Helpers** | `@checked`, `@selected`, `@disabled`, `@readonly`, `@required`, `@class([...])`, `@style([...])` | Didukung (`process_attributes`) | `test_blade_attribute_helpers` |
| **Asset & Debug** | `@vite(...)`, `mix()`, `@json(...)`, `@dump(...)`, `@dd(...)` | Didukung | `test_blade_vite_and_mix`, `test_blade_new_helpers` |
| **Sandbox & Script** | `@wasm('plugin', 'func', $arg)`, `@eval_is('file.is', 'func', ...)`, `@is('...')` / `@script('...')` | Didukung | `test_blade_wasm_directive`, `test_blade_eval_is_directive` |
| **Custom Directives** | `register_global_directive(name, handler)` | Didukung (`GLOBAL_DIRECTIVES`) | — |
| **Shield & Minify** | `@productionShield`, `minify_html` | Didukung | `test_blade_production_shield_and_minify` |
