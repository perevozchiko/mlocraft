# Third-Party Software Notices and Licenses

This document contains information on the third-party software components and fonts
used by **MLoCraft**, along with their respective license terms and attribution requirements.
All third-party dependencies use permissive open-source licenses compatible with the
project's proposed dual **`MIT OR Apache-2.0`** licensing structure.

No copyleft licenses (GPL, AGPL, LGPL, SSPL) are enforced or required by MLoCraft.

## Table of Contents
- [1. Summary of Third-Party Dependencies](#1-summary-of-third-party-dependencies)
- [2. Dependency Catalog & License Mapping](#2-dependency-catalog--license-mapping)
- [3. Special Component Notes](#3-special-component-notes)
  - [3.1. Embedded Fonts (epaint_default_fonts)](#31-embedded-fonts-epaint_default_fonts)
  - [3.2. Disjunctive Multi-Licensed Crates (r-efi)](#32-disjunctive-multi-licensed-crates-r-efi)
  - [3.3. Conjunctive Dual-Licensed Crates (dpi, unicode-ident)](#33-conjunctive-dual-licensed-crates-dpi-unicode-ident)
  - [3.4. ICU4X & Unicode Data Files](#34-icu4x--unicode-data-files)
  - [3.5. Platform Dynamic Libraries (Linux/macOS/Windows)](#35-platform-dynamic-libraries-linuxmacoswindows)
- [4. Binary Distribution Compliance Guide](#4-binary-distribution-compliance-guide)
- [5. Full License Texts](#5-full-license-texts)

## 1. Summary of Third-Party Dependencies

A total of **317** direct and transitive external Rust crates are used across the workspace.
Distribution of licenses across all dependencies:

| License Family / SPDX Expression | Package Count | Compatibility with MIT / Apache-2.0 | Attribution Required in Binary |
| :--- | :---: | :--- | :---: |
| `MIT OR Apache-2.0` | 138 | Compatible (Direct Dual Choice) | Yes |
| `MIT` | 70 | Compatible (Permissive Subsumption) | Yes |
| `Apache-2.0 OR MIT` | 18 | Compatible (Direct Dual Choice) | Yes |
| `Unicode-3.0` | 18 | Compatible (Permissive Subsumption) | Yes |
| `MIT/Apache-2.0` | 13 | Compatible (Permissive Multi-License) | Yes |
| `Apache-2.0` | 12 | Compatible (Permissive Subsumption) | Yes |
| `Zlib OR Apache-2.0 OR MIT` | 7 | Compatible (Direct Dual Choice) | Yes |
| `MIT OR Apache-2.0 OR Zlib` | 6 | Compatible (Direct Dual Choice) | Yes |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 6 | Compatible (Direct Dual Choice) | Yes |
| `Unlicense OR MIT` | 4 | Compatible (Permissive Multi-License) | Yes |
| `Zlib` | 3 | Compatible (Permissive Subsumption) | No |
| `BSL-1.0` | 2 | Compatible (Permissive Subsumption) | No |
| `MIT OR Zlib OR Apache-2.0` | 2 | Compatible (Direct Dual Choice) | Yes |
| `BSD-3-Clause OR Apache-2.0` | 2 | Compatible (Permissive Multi-License) | Yes |
| `BSD-3-Clause OR MIT OR Apache-2.0` | 2 | Compatible (Direct Dual Choice) | Yes |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 2 | Compatible (Direct Dual Choice) | Yes |
| `Unlicense/MIT` | 2 | Compatible (Permissive Multi-License) | Yes |
| `BSD-2-Clause OR Apache-2.0 OR MIT` | 2 | Compatible (Direct Dual Choice) | Yes |
| `0BSD OR MIT OR Apache-2.0` | 1 | Compatible (Direct Dual Choice) | Yes |
| `MIT / Apache-2.0` | 1 | Compatible (Permissive Multi-License) | Yes |
| `Apache-2.0 AND MIT` | 1 | Compatible (Permissive Multi-License) | Yes |
| `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | 1 | Compatible (Direct Dual Choice) | Yes |
| `CC0-1.0` | 1 | Compatible (Permissive Multi-License) | No |
| `ISC` | 1 | Compatible (Permissive Subsumption) | Yes |
| `Apache-2.0/MIT` | 1 | Compatible (Permissive Multi-License) | Yes |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 1 | Compatible (Direct Dual Choice) | Yes |

## 2. Dependency Catalog & License Mapping

| Package | Version | SPDX License | Selected Effective Term | Repository / Home |
| :--- | :--- | :--- | :--- | :--- |
| `ab_glyph` | `0.2.32` | `Apache-2.0` | `Apache-2.0` | [ab_glyph](https://github.com/alexheretic/ab-glyph) |
| `ab_glyph_rasterizer` | `0.1.10` | `Apache-2.0` | `Apache-2.0` | [ab_glyph_rasterizer](https://github.com/alexheretic/ab-glyph) |
| `adler2` | `2.0.1` | `0BSD OR MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [adler2](https://github.com/oyvindln/adler2) |
| `ahash` | `0.8.12` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ahash](https://github.com/tkaitchuck/ahash) |
| `android-activity` | `0.6.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [android-activity](https://github.com/rust-mobile/android-activity) |
| `android-properties` | `0.2.2` | `MIT` | `MIT` | [android-properties](https://github.com/miklelappo/android-properties) |
| `android_system_properties` | `0.1.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [android_system_properties](https://github.com/nical/android_system_properties) |
| `arboard` | `3.7.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [arboard](https://github.com/1Password/arboard) |
| `arrayvec` | `0.7.8` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [arrayvec](https://github.com/bluss/arrayvec) |
| `as-raw-xcb-connection` | `1.0.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [as-raw-xcb-connection](https://github.com/psychon/as-raw-xcb-connection) |
| `atomic-waker` | `1.1.2` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [atomic-waker](https://github.com/smol-rs/atomic-waker) |
| `autocfg` | `1.5.1` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [autocfg](https://github.com/cuviper/autocfg) |
| `bit-set` | `0.8.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [bit-set](https://github.com/contain-rs/bit-set) |
| `bit-vec` | `0.8.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [bit-vec](https://github.com/contain-rs/bit-vec) |
| `bitflags` | `1.3.2` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [bitflags](https://github.com/bitflags/bitflags) |
| `bitflags` | `2.13.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [bitflags](https://github.com/bitflags/bitflags) |
| `block2` | `0.5.1` | `MIT` | `MIT` | [block2](https://github.com/madsmtm/objc2) |
| `bumpalo` | `3.20.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [bumpalo](https://github.com/fitzgen/bumpalo) |
| `bytemuck` | `1.25.2` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [bytemuck](https://github.com/Lokathor/bytemuck) |
| `bytemuck_derive` | `1.12.1` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [bytemuck_derive](https://github.com/Lokathor/bytemuck) |
| `byteorder-lite` | `0.1.0` | `Unlicense OR MIT` | `MIT` | [byteorder-lite](https://github.com/image-rs/byteorder-lite) |
| `bytes` | `1.12.1` | `MIT` | `MIT` | [bytes](https://github.com/tokio-rs/bytes) |
| `calloop` | `0.13.0` | `MIT` | `MIT` | [calloop](https://github.com/Smithay/calloop) |
| `calloop` | `0.14.5` | `MIT` | `MIT` | [calloop](https://github.com/Smithay/calloop) |
| `calloop-wayland-source` | `0.3.0` | `MIT` | `MIT` | [calloop-wayland-source](https://github.com/smithay/calloop-wayland-source) |
| `calloop-wayland-source` | `0.4.1` | `MIT` | `MIT` | [calloop-wayland-source](https://github.com/smithay/calloop-wayland-source) |
| `cc` | `1.8.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [cc](https://github.com/rust-lang/cc-rs) |
| `cfg-if` | `1.0.5` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [cfg-if](https://github.com/rust-lang/cfg-if) |
| `cfg_aliases` | `0.2.2` | `MIT` | `MIT` | [cfg_aliases](https://github.com/katharostech/cfg_aliases) |
| `cgl` | `0.3.2` | `MIT / Apache-2.0` | `MIT OR Apache-2.0` | [cgl](https://github.com/servo/cgl-rs) |
| `chrono` | `0.4.45` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [chrono](https://github.com/chronotope/chrono) |
| `clipboard-win` | `5.4.1` | `BSL-1.0` | `BSL-1.0` | [clipboard-win](https://github.com/DoumanAsh/clipboard-win) |
| `codespan-reporting` | `0.12.0` | `Apache-2.0` | `Apache-2.0` | [codespan-reporting](https://github.com/brendanzab/codespan) |
| `combine` | `4.6.8` | `MIT` | `MIT` | [combine](https://github.com/Marwes/combine) |
| `concurrent-queue` | `2.5.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [concurrent-queue](https://github.com/smol-rs/concurrent-queue) |
| `core-foundation` | `0.9.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [core-foundation](https://github.com/servo/core-foundation-rs) |
| `core-foundation-sys` | `0.8.7` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [core-foundation-sys](https://github.com/servo/core-foundation-rs) |
| `core-graphics` | `0.23.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [core-graphics](https://github.com/servo/core-foundation-rs) |
| `core-graphics-types` | `0.1.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [core-graphics-types](https://github.com/servo/core-foundation-rs) |
| `crc32fast` | `1.5.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [crc32fast](https://github.com/srijs/rust-crc32fast) |
| `crossbeam-channel` | `0.5.17` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) |
| `crossbeam-utils` | `0.8.23` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [crossbeam-utils](https://github.com/crossbeam-rs/crossbeam) |
| `crunchy` | `0.2.4` | `MIT` | `MIT` | [crunchy](https://github.com/eira-fransham/crunchy) |
| `cursor-icon` | `1.2.0` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [cursor-icon](https://github.com/rust-windowing/cursor-icon) |
| `dispatch` | `0.2.0` | `MIT` | `MIT` | [dispatch](http://github.com/SSheldon/rust-dispatch) |
| `dispatch2` | `0.3.1` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [dispatch2](https://github.com/madsmtm/objc2) |
| `displaydoc` | `0.2.7` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [displaydoc](https://github.com/yaahc/displaydoc) |
| `dlib` | `0.5.3` | `MIT` | `MIT` | [dlib](https://github.com/elinorbgr/dlib) |
| `document-features` | `0.2.12` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [document-features](https://github.com/slint-ui/document-features) |
| `downcast-rs` | `1.2.1` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [downcast-rs](https://github.com/marcianx/downcast-rs) |
| `dpi` | `0.1.2` | `Apache-2.0 AND MIT` | `MIT OR Apache-2.0` | [dpi](https://github.com/rust-windowing/winit) |
| `ecolor` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ecolor](https://github.com/emilk/egui) |
| `eframe` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) |
| `egui` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [egui](https://github.com/emilk/egui) |
| `egui-wgpu` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [egui-wgpu](https://github.com/emilk/egui/tree/main/crates/egui-wgpu) |
| `egui-winit` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [egui-winit](https://github.com/emilk/egui/tree/main/crates/egui-winit) |
| `egui_glow` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [egui_glow](https://github.com/emilk/egui/tree/main/crates/egui_glow) |
| `emath` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [emath](https://github.com/emilk/egui/tree/main/crates/emath) |
| `epaint` | `0.32.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [epaint](https://github.com/emilk/egui/tree/main/crates/epaint) |
| `epaint_default_fonts` | `0.32.3` | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | `MIT OR Apache-2.0` | [epaint_default_fonts](https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts) |
| `equivalent` | `1.0.3` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [equivalent](https://github.com/indexmap-rs/equivalent) |
| `errno` | `0.3.14` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [errno](https://github.com/lambda-fairy/rust-errno) |
| `error-code` | `3.4.0` | `BSL-1.0` | `BSL-1.0` | [error-code](https://github.com/DoumanAsh/error-code) |
| `fax` | `0.2.7` | `MIT` | `MIT` | [fax](https://github.com/pdf-rs/fax) |
| `fdeflate` | `0.3.7` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [fdeflate](https://github.com/image-rs/fdeflate) |
| `find-msvc-tools` | `0.1.14` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [find-msvc-tools](https://github.com/rust-lang/cc-rs) |
| `flate2` | `1.1.10` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [flate2](https://github.com/rust-lang/flate2-rs) |
| `foldhash` | `0.1.5` | `Zlib` | `Zlib` | [foldhash](https://github.com/orlp/foldhash) |
| `foreign-types` | `0.5.0` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [foreign-types](https://github.com/sfackler/foreign-types) |
| `foreign-types-macros` | `0.2.4` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [foreign-types-macros](https://github.com/sfackler/foreign-types) |
| `foreign-types-shared` | `0.3.1` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [foreign-types-shared](https://github.com/sfackler/foreign-types) |
| `form_urlencoded` | `1.2.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [form_urlencoded](https://github.com/servo/rust-url) |
| `futures-core` | `0.3.34` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [futures-core](https://github.com/rust-lang/futures-rs) |
| `futures-task` | `0.3.34` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [futures-task](https://github.com/rust-lang/futures-rs) |
| `futures-util` | `0.3.34` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [futures-util](https://github.com/rust-lang/futures-rs) |
| `gethostname` | `1.1.0` | `Apache-2.0` | `Apache-2.0` | [gethostname](https://codeberg.org/swsnr/gethostname.rs.git) |
| `getrandom` | `0.3.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [getrandom](https://github.com/rust-random/getrandom) |
| `getrandom` | `0.4.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [getrandom](https://github.com/rust-random/getrandom) |
| `gl_generator` | `0.14.0` | `Apache-2.0` | `Apache-2.0` | [gl_generator](https://github.com/brendanzab/gl-rs/) |
| `glow` | `0.16.0` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [glow](https://github.com/grovesNL/glow) |
| `glutin` | `0.32.3` | `Apache-2.0` | `Apache-2.0` | [glutin](https://github.com/rust-windowing/glutin) |
| `glutin-winit` | `0.5.0` | `MIT` | `MIT` | [glutin-winit](https://github.com/rust-windowing/glutin) |
| `glutin_egl_sys` | `0.7.1` | `Apache-2.0` | `Apache-2.0` | [glutin_egl_sys](https://github.com/rust-windowing/glutin) |
| `glutin_glx_sys` | `0.6.1` | `Apache-2.0` | `Apache-2.0` | [glutin_glx_sys](https://github.com/rust-windowing/glutin) |
| `glutin_wgl_sys` | `0.6.1` | `Apache-2.0` | `Apache-2.0` | [glutin_wgl_sys](https://github.com/rust-windowing/glutin) |
| `half` | `2.7.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [half](https://github.com/VoidStarKat/half-rs) |
| `hashbrown` | `0.15.5` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [hashbrown](https://github.com/rust-lang/hashbrown) |
| `hashbrown` | `0.17.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [hashbrown](https://github.com/rust-lang/hashbrown) |
| `heck` | `0.5.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [heck](https://github.com/withoutboats/heck) |
| `hermit-abi` | `0.5.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [hermit-abi](https://github.com/hermit-os/hermit-rs) |
| `hexf-parse` | `0.2.1` | `CC0-1.0` | `CC0-1.0` | [hexf-parse](https://github.com/lifthrasiir/hexf) |
| `iana-time-zone` | `0.1.65` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [iana-time-zone](https://github.com/strawlab/iana-time-zone) |
| `iana-time-zone-haiku` | `0.1.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [iana-time-zone-haiku](https://github.com/strawlab/iana-time-zone) |
| `icu_collections` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_collections](https://github.com/unicode-org/icu4x) |
| `icu_locale_core` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_locale_core](https://github.com/unicode-org/icu4x) |
| `icu_normalizer` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_normalizer](https://github.com/unicode-org/icu4x) |
| `icu_normalizer_data` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_normalizer_data](https://github.com/unicode-org/icu4x) |
| `icu_properties` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_properties](https://github.com/unicode-org/icu4x) |
| `icu_properties_data` | `2.3.0` | `Unicode-3.0` | `Unicode-3.0` | [icu_properties_data](https://github.com/unicode-org/icu4x) |
| `icu_provider` | `2.3.1` | `Unicode-3.0` | `Unicode-3.0` | [icu_provider](https://github.com/unicode-org/icu4x) |
| `idna` | `1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [idna](https://github.com/servo/rust-url/) |
| `idna_adapter` | `1.2.2` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [idna_adapter](https://github.com/hsivonen/idna_adapter) |
| `image` | `0.25.10` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [image](https://github.com/image-rs/image) |
| `indexmap` | `2.14.2` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [indexmap](https://github.com/indexmap-rs/indexmap) |
| `itoa` | `1.0.18` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [itoa](https://github.com/dtolnay/itoa) |
| `jni` | `0.22.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jni](https://github.com/jni-rs/jni-rs) |
| `jni-macros` | `0.22.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jni-macros](https://github.com/jni-rs/jni-rs) |
| `jni-sys` | `0.3.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jni-sys](https://github.com/jni-rs/jni-sys) |
| `jni-sys` | `0.4.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jni-sys](https://github.com/jni-rs/jni-sys) |
| `jni-sys-macros` | `0.4.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jni-sys-macros](https://github.com/jni-rs/jni-sys) |
| `jobserver` | `0.1.35` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [jobserver](https://github.com/rust-lang/jobserver-rs) |
| `js-sys` | `0.3.106` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [js-sys](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys) |
| `keyboard-types` | `0.8.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [keyboard-types](https://github.com/rust-windowing/keyboard-types) |
| `khronos_api` | `3.1.0` | `Apache-2.0` | `Apache-2.0` | [khronos_api](https://github.com/brendanzab/gl-rs/) |
| `libc` | `0.2.190` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [libc](https://github.com/rust-lang/libc) |
| `libloading` | `0.8.9` | `ISC` | `ISC` | [libloading](https://github.com/nagisa/rust_libloading/) |
| `libm` | `0.2.16` | `MIT` | `MIT` | [libm](https://github.com/rust-lang/compiler-builtins) |
| `libredox` | `0.1.25` | `MIT` | `MIT` | [libredox](https://gitlab.redox-os.org/redox-os/libredox.git) |
| `linux-raw-sys` | `0.12.1` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [linux-raw-sys](https://github.com/sunfishcode/linux-raw-sys) |
| `linux-raw-sys` | `0.4.15` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [linux-raw-sys](https://github.com/sunfishcode/linux-raw-sys) |
| `litemap` | `0.8.3` | `Unicode-3.0` | `Unicode-3.0` | [litemap](https://github.com/unicode-org/icu4x) |
| `litrs` | `1.0.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [litrs](https://github.com/LukasKalbertodt/litrs) |
| `lock_api` | `0.4.14` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [lock_api](https://github.com/Amanieu/parking_lot) |
| `log` | `0.4.34` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [log](https://github.com/rust-lang/log) |
| `memchr` | `2.8.3` | `Unlicense OR MIT` | `MIT` | [memchr](https://github.com/BurntSushi/memchr) |
| `memmap2` | `0.9.11` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [memmap2](https://github.com/RazrFalcon/memmap2-rs) |
| `memoffset` | `0.9.1` | `MIT` | `MIT` | [memoffset](https://github.com/Gilnaa/memoffset) |
| `miniz_oxide` | `0.8.9` | `MIT OR Zlib OR Apache-2.0` | `MIT OR Apache-2.0` | [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) |
| `miniz_oxide` | `0.9.1` | `MIT OR Zlib OR Apache-2.0` | `MIT OR Apache-2.0` | [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) |
| `moxcms` | `0.8.1` | `BSD-3-Clause OR Apache-2.0` | `Apache-2.0` | [moxcms](https://github.com/awxkee/moxcms.git) |
| `muda` | `0.21.2` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [muda](https://github.com/tauri-apps/muda) |
| `naga` | `25.0.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [naga](https://github.com/gfx-rs/wgpu/tree/trunk/naga) |
| `ndk` | `0.9.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ndk](https://github.com/rust-mobile/ndk) |
| `ndk-context` | `0.1.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ndk-context](https://github.com/rust-windowing/android-ndk-rs) |
| `ndk-sys` | `0.6.0+11769913` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ndk-sys](https://github.com/rust-mobile/ndk) |
| `nohash-hasher` | `0.2.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [nohash-hasher](https://github.com/paritytech/nohash-hasher) |
| `num-traits` | `0.2.19` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [num-traits](https://github.com/rust-num/num-traits) |
| `num_enum` | `0.7.6` | `BSD-3-Clause OR MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [num_enum](https://github.com/illicitonion/num_enum) |
| `num_enum_derive` | `0.7.6` | `BSD-3-Clause OR MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [num_enum_derive](https://github.com/illicitonion/num_enum) |
| `objc-sys` | `0.3.5` | `MIT` | `MIT` | [objc-sys](https://github.com/madsmtm/objc2) |
| `objc2` | `0.5.3` | `MIT` | `MIT` | [objc2](https://github.com/madsmtm/objc2) |
| `objc2` | `0.6.5` | `MIT` | `MIT` | [objc2](https://github.com/madsmtm/objc2) |
| `objc2-app-kit` | `0.2.2` | `MIT` | `MIT` | [objc2-app-kit](https://github.com/madsmtm/objc2) |
| `objc2-app-kit` | `0.3.2` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [objc2-app-kit](https://github.com/madsmtm/objc2) |
| `objc2-cloud-kit` | `0.2.2` | `MIT` | `MIT` | [objc2-cloud-kit](https://github.com/madsmtm/objc2) |
| `objc2-contacts` | `0.2.2` | `MIT` | `MIT` | [objc2-contacts](https://github.com/madsmtm/objc2) |
| `objc2-core-data` | `0.2.2` | `MIT` | `MIT` | [objc2-core-data](https://github.com/madsmtm/objc2) |
| `objc2-core-foundation` | `0.3.2` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [objc2-core-foundation](https://github.com/madsmtm/objc2) |
| `objc2-core-graphics` | `0.3.2` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [objc2-core-graphics](https://github.com/madsmtm/objc2) |
| `objc2-core-image` | `0.2.2` | `MIT` | `MIT` | [objc2-core-image](https://github.com/madsmtm/objc2) |
| `objc2-core-location` | `0.2.2` | `MIT` | `MIT` | [objc2-core-location](https://github.com/madsmtm/objc2) |
| `objc2-encode` | `4.1.0` | `MIT` | `MIT` | [objc2-encode](https://github.com/madsmtm/objc2) |
| `objc2-foundation` | `0.2.2` | `MIT` | `MIT` | [objc2-foundation](https://github.com/madsmtm/objc2) |
| `objc2-foundation` | `0.3.2` | `MIT` | `MIT` | [objc2-foundation](https://github.com/madsmtm/objc2) |
| `objc2-io-surface` | `0.3.2` | `Zlib OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [objc2-io-surface](https://github.com/madsmtm/objc2) |
| `objc2-link-presentation` | `0.2.2` | `MIT` | `MIT` | [objc2-link-presentation](https://github.com/madsmtm/objc2) |
| `objc2-metal` | `0.2.2` | `MIT` | `MIT` | [objc2-metal](https://github.com/madsmtm/objc2) |
| `objc2-quartz-core` | `0.2.2` | `MIT` | `MIT` | [objc2-quartz-core](https://github.com/madsmtm/objc2) |
| `objc2-symbols` | `0.2.2` | `MIT` | `MIT` | [objc2-symbols](https://github.com/madsmtm/objc2) |
| `objc2-ui-kit` | `0.2.2` | `MIT` | `MIT` | [objc2-ui-kit](https://github.com/madsmtm/objc2) |
| `objc2-uniform-type-identifiers` | `0.2.2` | `MIT` | `MIT` | [objc2-uniform-type-identifiers](https://github.com/madsmtm/objc2) |
| `objc2-user-notifications` | `0.2.2` | `MIT` | `MIT` | [objc2-user-notifications](https://github.com/madsmtm/objc2) |
| `once_cell` | `1.21.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [once_cell](https://github.com/matklad/once_cell) |
| `orbclient` | `0.3.55` | `MIT` | `MIT` | [orbclient](https://gitlab.redox-os.org/redox-os/orbclient) |
| `owned_ttf_parser` | `0.25.1` | `Apache-2.0` | `Apache-2.0` | [owned_ttf_parser](https://github.com/alexheretic/owned-ttf-parser) |
| `parking_lot` | `0.12.5` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [parking_lot](https://github.com/Amanieu/parking_lot) |
| `parking_lot_core` | `0.9.12` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [parking_lot_core](https://github.com/Amanieu/parking_lot) |
| `percent-encoding` | `2.3.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [percent-encoding](https://github.com/servo/rust-url/) |
| `pin-project` | `1.1.13` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [pin-project](https://github.com/taiki-e/pin-project) |
| `pin-project-internal` | `1.1.13` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [pin-project-internal](https://github.com/taiki-e/pin-project) |
| `pin-project-lite` | `0.2.17` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [pin-project-lite](https://github.com/taiki-e/pin-project-lite) |
| `pkg-config` | `0.3.34` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [pkg-config](https://github.com/rust-lang/pkg-config-rs) |
| `plain` | `0.2.3` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [plain](https://github.com/randomites/plain) |
| `png` | `0.18.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [png](https://github.com/image-rs/image-png) |
| `polling` | `3.11.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [polling](https://github.com/smol-rs/polling) |
| `portable-atomic` | `1.15.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [portable-atomic](https://github.com/taiki-e/portable-atomic) |
| `potential_utf` | `0.1.6` | `Unicode-3.0` | `Unicode-3.0` | [potential_utf](https://github.com/unicode-org/icu4x) |
| `proc-macro-crate` | `3.5.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) |
| `proc-macro2` | `1.0.107` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [proc-macro2](https://github.com/dtolnay/proc-macro2) |
| `profiling` | `1.0.18` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [profiling](https://github.com/aclysma/profiling) |
| `pxfm` | `0.1.30` | `BSD-3-Clause OR Apache-2.0` | `Apache-2.0` | [pxfm](https://github.com/awxkee/pxfm) |
| `quick-error` | `2.0.1` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [quick-error](http://github.com/tailhook/quick-error) |
| `quick-xml` | `0.41.0` | `MIT` | `MIT` | [quick-xml](https://github.com/tafia/quick-xml) |
| `quote` | `1.0.47` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [quote](https://github.com/dtolnay/quote) |
| `r-efi` | `5.3.0` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | `MIT OR Apache-2.0` | [r-efi](https://github.com/r-efi/r-efi) |
| `r-efi` | `6.0.0` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | `MIT OR Apache-2.0` | [r-efi](https://github.com/r-efi/r-efi) |
| `raw-window-handle` | `0.6.2` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) |
| `redox_syscall` | `0.4.1` | `MIT` | `MIT` | [redox_syscall](https://gitlab.redox-os.org/redox-os/syscall) |
| `redox_syscall` | `0.5.18` | `MIT` | `MIT` | [redox_syscall](https://gitlab.redox-os.org/redox-os/syscall) |
| `redox_syscall` | `0.9.4` | `MIT` | `MIT` | [redox_syscall](https://gitlab.redox-os.org/redox-os/kernel) |
| `renderdoc-sys` | `1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [renderdoc-sys](https://github.com/ebkalderon/renderdoc-rs) |
| `rustc-hash` | `1.1.0` | `Apache-2.0/MIT` | `MIT OR Apache-2.0` | [rustc-hash](https://github.com/rust-lang-nursery/rustc-hash) |
| `rustc-hash` | `2.1.3` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [rustc-hash](https://github.com/rust-lang/rustc-hash) |
| `rustc_version` | `0.4.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [rustc_version](https://github.com/djc/rustc-version-rs) |
| `rustix` | `0.38.44` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [rustix](https://github.com/bytecodealliance/rustix) |
| `rustix` | `1.1.5` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [rustix](https://github.com/bytecodealliance/rustix) |
| `rustversion` | `1.0.23` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [rustversion](https://github.com/dtolnay/rustversion) |
| `same-file` | `1.0.6` | `Unlicense/MIT` | `MIT` | [same-file](https://github.com/BurntSushi/same-file) |
| `scoped-tls` | `1.0.1` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [scoped-tls](https://github.com/alexcrichton/scoped-tls) |
| `scopeguard` | `1.2.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [scopeguard](https://github.com/bluss/scopeguard) |
| `semver` | `1.0.28` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [semver](https://github.com/dtolnay/semver) |
| `serde` | `1.0.229` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [serde](https://github.com/serde-rs/serde) |
| `serde_core` | `1.0.229` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [serde_core](https://github.com/serde-rs/serde) |
| `serde_derive` | `1.0.229` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [serde_derive](https://github.com/serde-rs/serde) |
| `serde_json` | `1.0.154` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [serde_json](https://github.com/serde-rs/json) |
| `shlex` | `2.0.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [shlex](https://github.com/comex/rust-shlex) |
| `simd-adler32` | `0.3.10` | `MIT` | `MIT` | [simd-adler32](https://github.com/mcountryman/simd-adler32) |
| `simd_cesu8` | `1.2.0` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [simd_cesu8](https://github.com/seancroach/simd_cesu8) |
| `simdutf8` | `0.1.5` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [simdutf8](https://github.com/rusticstuff/simdutf8) |
| `slab` | `0.4.12` | `MIT` | `MIT` | [slab](https://github.com/tokio-rs/slab) |
| `slotmap` | `1.1.1` | `Zlib` | `Zlib` | [slotmap](https://github.com/orlp/slotmap) |
| `smallvec` | `1.16.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [smallvec](https://github.com/servo/rust-smallvec) |
| `smithay-client-toolkit` | `0.19.2` | `MIT` | `MIT` | [smithay-client-toolkit](https://github.com/smithay/client-toolkit) |
| `smithay-client-toolkit` | `0.20.0` | `MIT` | `MIT` | [smithay-client-toolkit](https://github.com/smithay/client-toolkit) |
| `smithay-clipboard` | `0.7.3` | `MIT` | `MIT` | [smithay-clipboard](https://github.com/smithay/smithay-clipboard) |
| `smol_str` | `0.2.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [smol_str](https://github.com/rust-analyzer/smol_str) |
| `stable_deref_trait` | `1.2.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [stable_deref_trait](https://github.com/storyyeller/stable_deref_trait) |
| `static_assertions` | `1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [static_assertions](https://github.com/nvzqz/static-assertions-rs) |
| `strum` | `0.26.3` | `MIT` | `MIT` | [strum](https://github.com/Peternator7/strum) |
| `strum_macros` | `0.26.4` | `MIT` | `MIT` | [strum_macros](https://github.com/Peternator7/strum) |
| `syn` | `2.0.119` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [syn](https://github.com/dtolnay/syn) |
| `syn` | `3.0.9` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [syn](https://github.com/dtolnay/syn) |
| `synstructure` | `0.14.0` | `MIT` | `MIT` | [synstructure](https://github.com/mystor/synstructure) |
| `termcolor` | `1.4.1` | `Unlicense OR MIT` | `MIT` | [termcolor](https://github.com/BurntSushi/termcolor) |
| `thiserror` | `1.0.69` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [thiserror](https://github.com/dtolnay/thiserror) |
| `thiserror` | `2.0.21` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [thiserror](https://github.com/dtolnay/thiserror) |
| `thiserror-impl` | `1.0.69` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [thiserror-impl](https://github.com/dtolnay/thiserror) |
| `thiserror-impl` | `2.0.21` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [thiserror-impl](https://github.com/dtolnay/thiserror) |
| `tiff` | `0.11.3` | `MIT` | `MIT` | [tiff](https://github.com/image-rs/image-tiff) |
| `tinystr` | `0.8.4` | `Unicode-3.0` | `Unicode-3.0` | [tinystr](https://github.com/unicode-org/icu4x) |
| `tokio` | `1.53.3` | `MIT` | `MIT` | [tokio](https://github.com/tokio-rs/tokio) |
| `toml_datetime` | `1.1.2+spec-1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [toml_datetime](https://github.com/toml-rs/toml) |
| `toml_edit` | `0.25.17+spec-1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [toml_edit](https://github.com/toml-rs/toml) |
| `toml_parser` | `1.1.5+spec-1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [toml_parser](https://github.com/toml-rs/toml) |
| `tracing` | `0.1.44` | `MIT` | `MIT` | [tracing](https://github.com/tokio-rs/tracing) |
| `tracing-core` | `0.1.36` | `MIT` | `MIT` | [tracing-core](https://github.com/tokio-rs/tracing) |
| `ttf-parser` | `0.25.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [ttf-parser](https://github.com/harfbuzz/ttf-parser) |
| `type-map` | `0.5.1` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [type-map](https://github.com/kardeiz/type-map) |
| `unicode-ident` | `1.0.27` | `(MIT OR Apache-2.0) AND Unicode-3.0` | `MIT OR Apache-2.0` | [unicode-ident](https://github.com/dtolnay/unicode-ident) |
| `unicode-segmentation` | `1.13.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) |
| `unicode-width` | `0.2.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [unicode-width](https://github.com/unicode-rs/unicode-width) |
| `url` | `2.5.8` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [url](https://github.com/servo/rust-url) |
| `utf8_iter` | `1.0.4` | `Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [utf8_iter](https://github.com/hsivonen/utf8_iter) |
| `version_check` | `0.9.5` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [version_check](https://github.com/SergioBenitez/version_check) |
| `walkdir` | `2.5.0` | `Unlicense/MIT` | `MIT` | [walkdir](https://github.com/BurntSushi/walkdir) |
| `wasip2` | `1.0.4+wasi-0.2.12` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [wasip2](https://github.com/bytecodealliance/wasi-rs) |
| `wasm-bindgen` | `0.2.129` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) |
| `wasm-bindgen-futures` | `0.4.79` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wasm-bindgen-futures](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures) |
| `wasm-bindgen-macro` | `0.2.129` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wasm-bindgen-macro](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro) |
| `wasm-bindgen-macro-support` | `0.2.129` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wasm-bindgen-macro-support](https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support) |
| `wasm-bindgen-shared` | `0.2.129` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wasm-bindgen-shared](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared) |
| `wayland-backend` | `0.3.17` | `MIT` | `MIT` | [wayland-backend](https://github.com/smithay/wayland-rs) |
| `wayland-client` | `0.31.15` | `MIT` | `MIT` | [wayland-client](https://github.com/smithay/wayland-rs) |
| `wayland-csd-frame` | `0.3.0` | `MIT` | `MIT` | [wayland-csd-frame](https://github.com/rust-windowing/wayland-csd-frame) |
| `wayland-cursor` | `0.31.14` | `MIT` | `MIT` | [wayland-cursor](https://github.com/smithay/wayland-rs) |
| `wayland-protocols` | `0.32.13` | `MIT` | `MIT` | [wayland-protocols](https://github.com/smithay/wayland-rs) |
| `wayland-protocols-experimental` | `20250721.0.1` | `MIT` | `MIT` | [wayland-protocols-experimental](https://github.com/smithay/wayland-rs) |
| `wayland-protocols-misc` | `0.3.12` | `MIT` | `MIT` | [wayland-protocols-misc](https://github.com/smithay/wayland-rs) |
| `wayland-protocols-plasma` | `0.3.12` | `MIT` | `MIT` | [wayland-protocols-plasma](https://github.com/smithay/wayland-rs) |
| `wayland-protocols-wlr` | `0.3.12` | `MIT` | `MIT` | [wayland-protocols-wlr](https://github.com/smithay/wayland-rs) |
| `wayland-scanner` | `0.31.11` | `MIT` | `MIT` | [wayland-scanner](https://github.com/smithay/wayland-rs) |
| `wayland-sys` | `0.31.11` | `MIT` | `MIT` | [wayland-sys](https://github.com/smithay/wayland-rs) |
| `web-sys` | `0.3.106` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [web-sys](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys) |
| `web-time` | `1.1.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [web-time](https://github.com/daxpedda/web-time) |
| `webbrowser` | `1.2.4` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [webbrowser](https://github.com/amodm/webbrowser-rs) |
| `weezl` | `0.1.12` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [weezl](https://github.com/image-rs/weezl) |
| `wgpu` | `25.0.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wgpu](https://github.com/gfx-rs/wgpu) |
| `wgpu-core` | `25.0.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wgpu-core](https://github.com/gfx-rs/wgpu) |
| `wgpu-core-deps-windows-linux-android` | `25.0.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wgpu-core-deps-windows-linux-android](https://github.com/gfx-rs/wgpu) |
| `wgpu-hal` | `25.0.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wgpu-hal](https://github.com/gfx-rs/wgpu) |
| `wgpu-types` | `25.0.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [wgpu-types](https://github.com/gfx-rs/wgpu) |
| `winapi` | `0.3.9` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [winapi](https://github.com/retep998/winapi-rs) |
| `winapi-i686-pc-windows-gnu` | `0.4.0` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [winapi-i686-pc-windows-gnu](https://github.com/retep998/winapi-rs) |
| `winapi-util` | `0.1.11` | `Unlicense OR MIT` | `MIT` | [winapi-util](https://github.com/BurntSushi/winapi-util) |
| `winapi-x86_64-pc-windows-gnu` | `0.4.0` | `MIT/Apache-2.0` | `MIT OR Apache-2.0` | [winapi-x86_64-pc-windows-gnu](https://github.com/retep998/winapi-rs) |
| `windows-core` | `0.62.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-core](https://github.com/microsoft/windows-rs) |
| `windows-implement` | `0.60.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-implement](https://github.com/microsoft/windows-rs) |
| `windows-interface` | `0.59.3` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-interface](https://github.com/microsoft/windows-rs) |
| `windows-link` | `0.2.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-link](https://github.com/microsoft/windows-rs) |
| `windows-result` | `0.4.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-result](https://github.com/microsoft/windows-rs) |
| `windows-strings` | `0.5.1` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-strings](https://github.com/microsoft/windows-rs) |
| `windows-sys` | `0.52.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-sys](https://github.com/microsoft/windows-rs) |
| `windows-sys` | `0.59.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-sys](https://github.com/microsoft/windows-rs) |
| `windows-sys` | `0.61.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-sys](https://github.com/microsoft/windows-rs) |
| `windows-targets` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows-targets](https://github.com/microsoft/windows-rs) |
| `windows_aarch64_gnullvm` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_aarch64_gnullvm](https://github.com/microsoft/windows-rs) |
| `windows_aarch64_msvc` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_aarch64_msvc](https://github.com/microsoft/windows-rs) |
| `windows_i686_gnu` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_i686_gnu](https://github.com/microsoft/windows-rs) |
| `windows_i686_gnullvm` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_i686_gnullvm](https://github.com/microsoft/windows-rs) |
| `windows_i686_msvc` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_i686_msvc](https://github.com/microsoft/windows-rs) |
| `windows_x86_64_gnu` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_x86_64_gnu](https://github.com/microsoft/windows-rs) |
| `windows_x86_64_gnullvm` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_x86_64_gnullvm](https://github.com/microsoft/windows-rs) |
| `windows_x86_64_msvc` | `0.52.6` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) |
| `winit` | `0.30.13` | `Apache-2.0` | `Apache-2.0` | [winit](https://github.com/rust-windowing/winit) |
| `winnow` | `1.0.4` | `MIT` | `MIT` | [winnow](https://github.com/winnow-rs/winnow) |
| `wit-bindgen` | `0.57.1` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [wit-bindgen](https://github.com/bytecodealliance/wit-bindgen) |
| `writeable` | `0.6.4` | `Unicode-3.0` | `Unicode-3.0` | [writeable](https://github.com/unicode-org/icu4x) |
| `x11-dl` | `2.21.0` | `MIT` | `MIT` | [x11-dl](https://github.com/AltF02/x11-rs.git) |
| `x11rb` | `0.13.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [x11rb](https://github.com/psychon/x11rb) |
| `x11rb-protocol` | `0.13.2` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | [x11rb-protocol](https://github.com/psychon/x11rb) |
| `xcursor` | `0.3.11` | `MIT` | `MIT` | [xcursor](https://github.com/esposm03/xcursor-rs) |
| `xkbcommon-dl` | `0.4.2` | `MIT` | `MIT` | [xkbcommon-dl](https://github.com/rust-windowing/xkbcommon-dl) |
| `xkeysym` | `0.2.1` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [xkeysym](https://github.com/notgull/xkeysym) |
| `xml-rs` | `0.8.29` | `MIT` | `MIT` | [xml-rs](https://github.com/kornelski/xml-rs) |
| `yoke` | `0.8.3` | `Unicode-3.0` | `Unicode-3.0` | [yoke](https://github.com/unicode-org/icu4x) |
| `yoke-derive` | `0.8.4` | `Unicode-3.0` | `Unicode-3.0` | [yoke-derive](https://github.com/unicode-org/icu4x) |
| `zerocopy` | `0.8.63` | `BSD-2-Clause OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [zerocopy](https://github.com/google/zerocopy) |
| `zerocopy-derive` | `0.8.63` | `BSD-2-Clause OR Apache-2.0 OR MIT` | `MIT OR Apache-2.0` | [zerocopy-derive](https://github.com/google/zerocopy) |
| `zerofrom` | `0.1.8` | `Unicode-3.0` | `Unicode-3.0` | [zerofrom](https://github.com/unicode-org/icu4x) |
| `zerofrom-derive` | `0.1.8` | `Unicode-3.0` | `Unicode-3.0` | [zerofrom-derive](https://github.com/unicode-org/icu4x) |
| `zerotrie` | `0.2.5` | `Unicode-3.0` | `Unicode-3.0` | [zerotrie](https://github.com/unicode-org/icu4x) |
| `zerovec` | `0.11.8` | `Unicode-3.0` | `Unicode-3.0` | [zerovec](https://github.com/unicode-org/icu4x) |
| `zerovec-derive` | `0.11.6` | `Unicode-3.0` | `Unicode-3.0` | [zerovec-derive](https://github.com/unicode-org/icu4x) |
| `zlib-rs` | `0.6.8` | `Zlib` | `Zlib` | [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) |
| `zmij` | `1.0.23` | `MIT` | `MIT` | [zmij](https://github.com/dtolnay/zmij) |
| `zune-core` | `0.5.3` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [zune-core](https://github.com/etemesi254/zune-image) |
| `zune-jpeg` | `0.5.15` | `MIT OR Apache-2.0 OR Zlib` | `MIT OR Apache-2.0` | [zune-jpeg](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) |

## 3. Special Component Notes

### 3.1. Embedded Fonts (`epaint_default_fonts`)

The desktop UI framework (`egui` / `epaint`) embeds default font glyphs to provide reliable cross-platform rendering:
- **Hack Font**: Copyright (c) 2018 Source Foundry Authors. Licensed under the MIT License and SIL Open Font License v1.1.
- **Ubuntu Font**: Copyright (c) 2011 Canonical Ltd. Licensed under the Ubuntu Font License v1.0.
- **Noto Sans / Roboto**: Licensed under the Apache License, Version 2.0.

Both the SIL Open Font License (OFL-1.1) and Ubuntu Font License (UFL-1.0) explicitly grant permission to bundle,
redistribute, and sell the fonts with any software package, provided the font copyright notices are preserved.
The fonts are not sold separately.

### 3.2. Disjunctive Multi-Licensed Crates (`r-efi`)

The crates `r-efi 5.3.0` and `r-efi 6.0.0` declare their license as `MIT OR Apache-2.0 OR LGPL-2.1-or-later`.
MLoCraft explicitly exercises the disjunctive option to use `r-efi` under the terms of the **`MIT OR Apache-2.0`** license.
None of the copyleft or reverse-engineering terms of `LGPL-2.1-or-later` apply to MLoCraft or its binaries.

### 3.3. Conjunctive Dual-Licensed Crates (`dpi`, `unicode-ident`)

- `dpi 0.1.2` is licensed under `Apache-2.0 AND MIT`. Both notices are preserved.
- `unicode-ident 1.0.27` is licensed under `(MIT OR Apache-2.0) AND Unicode-3.0`.
  MLoCraft selects Apache-2.0 (or MIT) and complies with the Unicode-3.0 attribution terms.

### 3.4. ICU4X & Unicode Data Files

The `icu4x` suite of crates (`icu_collections`, `icu_locale_core`, `icu_normalizer`, `icu_properties`, `icu_provider`, `zerovec`, `tinystr`, `writeable`, etc.)
are licensed under `Unicode-3.0` (Unicode License Agreement - Data Files and Software).
This is a permissive, attribution-only license requiring the retention of the Unicode copyright and permission notice in copies.

### 3.5. Platform Dynamic Libraries (Linux/macOS/Windows)

MLoCraft dynamically interfaces with standard OS graphics and windowing system libraries at runtime:
- **macOS**: System Cocoa / AppKit frameworks via `objc2` and `objc-sys`.
- **Linux**: Standard system `libwayland-client.so`, `libX11.so`, `libGL.so` dynamically located via `libloading` / `dlsym`.
- **Windows**: Standard Win32 system APIs via `windows-sys`.
No proprietary platform shared libraries or non-permissive SDKs are statically linked or redistributed with the application.

## 4. Binary Distribution Compliance Guide

When distributing pre-compiled binary packages of MLoCraft (e.g. `.zip`, `.tar.gz`, `.dmg`, `.exe`, or Flatpak/AppImage):
1. **Include this document**: Ensure `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE` are bundled in the distribution package.
2. **Preserve Font Notices**: Retain the OFL-1.1 and Ubuntu Font License attributions contained in Section 5.
3. **Retain Apache-2.0 Notices**: For all Apache-2.0 dependencies, the disclaimers and NOTICE file must be provided.
4. **No Modification of Reserved Names**: The embedded fonts must not be modified or renamed in violation of the font licenses.

## 5. Full License Texts

### 5.1. MIT License
```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### 5.2. Apache License, Version 2.0
```text
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.
   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.
   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.
   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity.
   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.
   "Source" form shall mean the preferred form for making modifications.
   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form.
   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License.
   "Derivative Works" shall mean any work based on the Work.
   "Contribution" shall mean any work of authorship intentionally submitted
   to Licensor for inclusion in the Work.
   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received.

2. Grant of Copyright License.
   Subject to the terms and conditions of this License, each Contributor
   hereby grants to You a perpetual, worldwide, non-exclusive, no-charge,
   royalty-free, irrevocable copyright license to reproduce, prepare
   Derivative Works of, publicly display, publicly perform, sublicense,
   and distribute the Work and such Derivative Works in Source or Object form.

3. Grant of Patent License.
   Subject to the terms and conditions of this License, each Contributor
   hereby grants to You a perpetual, worldwide, non-exclusive, no-charge,
   royalty-free, irrevocable (except as stated in this section) patent
   license to make, have made, use, offer to sell, sell, import, and
   otherwise transfer the Work.

4. Redistribution.
   You may reproduce and distribute copies of the Work or Derivative Works
   thereof in any medium, with or without modifications, provided that You
   meet the following conditions:
   (a) You must give any other recipients of the Work a copy of this License;
   (b) You must cause any modified files to carry prominent notices stating
       that You changed the files;
   (c) You must retain, in Source form, all copyright, patent, trademark, and
       attribution notices;
   (d) If the Work includes a "NOTICE" text file, You must include a readable
       copy of the attribution notices.

5. Submission of Contributions.
   All Contributions submitted intentionally are under the terms and conditions
   of this License.

6. Trademarks.
   This License does not grant permission to use the trade names, trademarks,
   service marks, or product names of the Licensor, except as required for
   describing the origin of the Work.

7. Disclaimer of Warranty.
   The Work is provided on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS
   OF ANY KIND, either express or implied.

8. Limitation of Liability.
   In no event shall any Contributor be liable to You for damages.

9. Accepting Warranty or Additional Liability.
   You may offer warranty or support obligations only on Your own behalf.
```

### 5.3. BSD 2-Clause License
```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### 5.4. BSD 3-Clause License
```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### 5.5. ISC License
```text
Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

### 5.6. Unicode License Agreement - Data Files and Software (Unicode-3.0)
```text
UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE

See Terms of Use <https://www.unicode.org/copyright.html>
for definitions of Unicode Inc.'s Data Files and Software.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S DATA
FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"), YOU UNEQUIVOCALLY
ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE TERMS AND CONDITIONS OF
THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY,
DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2024 Unicode, Inc. All rights reserved.
Distributed under the Terms of Use in https://www.unicode.org/copyright.html.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the Unicode data files and any associated documentation
(the "Data Files") or Unicode software and any associated documentation
(the "Software") to deal in the Data Files or Software
without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, and/or sell copies of
the Data Files or Software, and to permit persons to whom the Data Files
or Software are furnished to do so, provided that either
(a) this copyright and permission notice appear with all copies
of the Data Files or Software, or
(b) this copyright and permission notice appear in associated
Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT OF THIRD PARTY RIGHTS.
IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THE DATA FILES OR SOFTWARE.
```

### 5.7. Boost Software License 1.0 (BSL-1.0)
```text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### 5.8. Zlib License
```text
This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.

2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.
```

### 5.9. SIL Open Font License 1.1 (OFL-1.1)
```text
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Source or Object varieties, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

### 5.10. Ubuntu Font License 1.0
```text
UBUNTU FONT LICENCE Version 1.0

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed with any software, and/or sold,
subject to the conditions of this licence.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font Software,
subject to the following conditions:

1. Original or Modified Versions of the Font Software may be bundled,
   redistributed and/or sold with any software, provided that each copy
   contains the copyright notice and this licence.
2. The Font Software may not be distributed under any other licence.
3. No Modified Version of the Font Software may use the Reserved Font Name(s).
4. The name(s) of the Copyright Holder(s) shall not be used to promote.
5. The Font Software, modified or unmodified, in part or in whole, must
   be distributed entirely under this licence.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL,
OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT
SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.
```
