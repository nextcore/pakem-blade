//! Pakem Blade Compiler V2 — Benchmark (Phase 7)
//!
//! Membandingkan:
//!   - `v1_regex`  : `BladeEngine::render` / `render_string` (56 regex pass)
//!   - `v2_cold`   : `BladeEngine::render_v2` / `render_string_v2` (Lexer + Parser + AST tanpa cache)
//!   - `v2_warm`   : `BladeEngine::render_cached_v2` dengan `TemplateCache(CacheMode::Production)` (warm hit)

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pakem_blade::cache::{CacheMode, TemplateCache, compile_source};
use pakem_blade::{BladeContext, BladeEngine};
use serde_json::json;
use std::time::Duration;

fn bench_interpolation(c: &mut Criterion) {
    let mut group = c.benchmark_group("01_interpolation");
    group
        .sample_size(60)
        .measurement_time(Duration::from_secs(6));

    let tmpl = "<header><h1>{{ $title }}</h1><p>{{ $subtitle | uppercase }}</p><div>{!! $badge !!}</div></header>";
    let mut engine = BladeEngine::empty();
    engine
        .templates
        .insert("interp.blade.rs".to_string(), tmpl.to_string());

    let mut ctx = BladeContext::new();
    ctx.insert("title", "Selamat Datang di Pakem <2026>");
    ctx.insert("subtitle", "framework rust rasa laravel");
    ctx.insert("badge", "<span class=\"ok\">Live</span>");

    let cache = TemplateCache::new(CacheMode::Production);
    let _ = engine.render_cached_v2("interp", &cache, &ctx).unwrap();

    group.bench_function("v1_regex", |b| {
        b.iter(|| engine.render(black_box("interp"), black_box(&ctx)))
    });
    group.bench_function("v2_cold_compile_render", |b| {
        b.iter(|| {
            engine
                .render_v2(black_box("interp"), black_box(&ctx))
                .unwrap()
        })
    });
    group.bench_function("v2_warm_cached", |b| {
        b.iter(|| {
            engine
                .render_cached_v2(black_box("interp"), &cache, black_box(&ctx))
                .unwrap()
        })
    });
    group.bench_function("v2_compile_only", |b| {
        b.iter(|| compile_source(black_box(tmpl)).unwrap())
    });

    group.finish();
}

fn bench_conditionals_nested(c: &mut Criterion) {
    let mut group = c.benchmark_group("02_conditionals_nested");
    group
        .sample_size(60)
        .measurement_time(Duration::from_secs(6));

    let tmpl = r#"
@auth
    @if($user.is_admin)
        @if($feature_enabled)
            <span>Admin Panel: {{ $user.name }}</span>
        @else
            <span>Disabled</span>
        @endif
    @elseif($user.is_staff)
        <span>Staff</span>
    @else
        <span>Member</span>
    @endif
@endauth
@guest
    <a href="/login">Login</a>
@endguest
"#;
    let mut engine = BladeEngine::empty();
    engine
        .templates
        .insert("cond.blade.rs".to_string(), tmpl.to_string());

    let mut ctx = BladeContext::new();
    ctx.insert(
        "user",
        json!({"name": "Pekalongan", "is_admin": true, "is_staff": false}),
    );
    ctx.insert("feature_enabled", true);

    let cache = TemplateCache::new(CacheMode::Production);
    let _ = engine.render_cached_v2("cond", &cache, &ctx).unwrap();

    group.bench_function("v1_regex", |b| {
        b.iter(|| engine.render(black_box("cond"), black_box(&ctx)))
    });
    group.bench_function("v2_cold_compile_render", |b| {
        b.iter(|| {
            engine
                .render_v2(black_box("cond"), black_box(&ctx))
                .unwrap()
        })
    });
    group.bench_function("v2_warm_cached", |b| {
        b.iter(|| {
            engine
                .render_cached_v2(black_box("cond"), &cache, black_box(&ctx))
                .unwrap()
        })
    });

    group.finish();
}

fn bench_loop_50_items(c: &mut Criterion) {
    let mut group = c.benchmark_group("03_loop_50_items");
    group
        .sample_size(40)
        .measurement_time(Duration::from_secs(8));

    let tmpl = "<ul>@foreach($items as $item)@if($item.active)<li>{{ $loop.iteration }}. {{ $item.name }} ({{ $item.price | rupiah }})</li>@endif@endforeach</ul>";
    let mut engine = BladeEngine::empty();
    engine
        .templates
        .insert("list.blade.rs".to_string(), tmpl.to_string());

    let items: Vec<_> = (1..=50)
        .map(|i| {
            json!({
                "name": format!("Batik #{}", i),
                "price": i * 25000,
                "active": i % 2 == 0
            })
        })
        .collect();
    let mut ctx = BladeContext::new();
    ctx.insert("items", items);

    let cache = TemplateCache::new(CacheMode::Production);
    let _ = engine.render_cached_v2("list", &cache, &ctx).unwrap();

    group.bench_function("v1_regex", |b| {
        b.iter(|| engine.render(black_box("list"), black_box(&ctx)))
    });
    group.bench_function("v2_cold_compile_render", |b| {
        b.iter(|| {
            engine
                .render_v2(black_box("list"), black_box(&ctx))
                .unwrap()
        })
    });
    group.bench_function("v2_warm_cached", |b| {
        b.iter(|| {
            engine
                .render_cached_v2(black_box("list"), &cache, black_box(&ctx))
                .unwrap()
        })
    });

    group.finish();
}

fn bench_layout_component_include(c: &mut Criterion) {
    let mut group = c.benchmark_group("04_layout_component_include");
    group
        .sample_size(40)
        .measurement_time(Duration::from_secs(8));

    let mut engine = BladeEngine::empty();
    engine.templates.insert(
        "layouts/app.blade.rs".to_string(),
        "<html><head><title>@yield('title', 'App')</title></head><body>@yield('content')</body></html>".to_string(),
    );
    engine.templates.insert(
        "partials/chip.blade.rs".to_string(),
        "<span class=\"chip\">{{ $label }}</span>".to_string(),
    );
    engine.templates.insert(
        "components/card.blade.rs".to_string(),
        "<article><header>{{ $header }}</header><div>{{ $slot }}</div></article>".to_string(),
    );
    engine.templates.insert(
        "page.blade.rs".to_string(),
        "@extends('layouts.app')@section('title', 'Dashboard')@section('content')@include('partials.chip', ['label' => 'Pro'])<x-card><x-slot:header>Ringkasan</x-slot>Total: {{ $total | rupiah }}</x-card>@endsection".to_string(),
    );

    let mut ctx = BladeContext::new();
    ctx.insert("total", 500000);

    let cache = TemplateCache::new(CacheMode::Production);
    let _ = engine.render_cached_v2("page", &cache, &ctx).unwrap();

    group.bench_function("v1_regex", |b| {
        b.iter(|| engine.render(black_box("page"), black_box(&ctx)))
    });
    group.bench_function("v2_cold_compile_render", |b| {
        b.iter(|| {
            engine
                .render_v2(black_box("page"), black_box(&ctx))
                .unwrap()
        })
    });
    group.bench_function("v2_warm_cached", |b| {
        b.iter(|| {
            engine
                .render_cached_v2(black_box("page"), &cache, black_box(&ctx))
                .unwrap()
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_interpolation,
    bench_conditionals_nested,
    bench_loop_50_items,
    bench_layout_component_include
);
criterion_main!(benches);
