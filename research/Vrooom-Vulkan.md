# VROOOM software Vulkan driver

Researched 2026-12-23 from [google/vrooom](https://github.com/google/vrooom) at `04406b3`. It was read, not built or run.

**Verdict:** nothing to bring into HATOS yet. Follow-up: [#650](https://github.com/OpenHATOS/hatos/issues/650) (build and measure) and [#651](https://github.com/OpenHATOS/hatos/issues/651) (what to borrow).

## What it is

VROOOM ("Vulkan Rust Out-of-Order Machine") is Google's CPU driver for Vulkan 1.4, under Apache-2.0. It does not use Mesa.

- Shaders are compiled at run time with Cranelift 0.136.
- Linux (Cargo) builds a Vulkan loader driver, `libvulkan_vrooom.so`. Android builds with Soong.
- Window system support: Wayland (`linux-dmabuf`, falling back to `wl_shm`), XCB and headless. The Wayland and XCB layer is C, built by `build.rs` with `clang` and linked to `libwayland-client` and `libxcb`.
- CPU baseline per the design document: ARMv8.0 with NEON; x86-64 with SSE2, using AVX2 and FMA when present. No Cortex-A53 test was found.
- Certification: not certified; it reports conformance version 0.0.0.0. No published benchmark results were found, although the source tree has `tests/bench_suite.c`.

## What blocks adoption

| Need | HATOS today |
|---|---|
| Loaded as a shared library | AArch64 runs static executables only ([#95](https://github.com/OpenHATOS/hatos/issues/95)) |
| `memfd` and shared mappings | x86-64 has them, AArch64 does not ([#141](https://github.com/OpenHATOS/hatos/issues/141)) |
| `membarrier` for the JIT on AArch64 | Found only in the x86-64 kernel |
| C window system code | Conflicts with the C-free guest rule |
| An application that uses Vulkan | The native UI draws with `tiny-skia`; `wgpu` is excluded |

On x86-64, shared libraries already load and VROOOM can use `wl_shm`. The benefit is unclear: COSMIC and Firefox are understood to draw through OpenGL, which a Vulkan driver does not provide by itself. This was not checked.

## Parts that might be borrowed

| Part | Notes |
|---|---|
| `vrooom-sched` | Multi-core tile scheduler on `std` threads, about 3,500 lines, no external dependencies |
| `vrooom-jit/src/jit_arena.rs` | Write-or-execute JIT memory with AArch64 cache maintenance |
| `vrooom-rast`, `vrooom-spirv` | Depend only on `vrooom-sched`, or nothing; no HATOS use identified |

Copied code must follow the vendored-code rules in `AGENTS.md`.

## Sources

- [Repository](https://github.com/google/vrooom) and [design document](https://github.com/google/vrooom/blob/main/docs/DESIGN.md)
- [Phoronix, 2026-12-22](https://www.phoronix.com/news/Google-VROOOM-Vulkan)
