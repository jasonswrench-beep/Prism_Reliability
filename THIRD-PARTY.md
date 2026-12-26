# Third-party components

Everything built into Prism Reliability that others wrote, each with its license as its authors publish it. Where a component offers a choice, Prism Reliability uses it under the MIT or Apache 2.0 terms. Test-only and build-tool components that do not ship are not listed. This file is written by `python tools/third_party.py`, which also checks that every license is permissive.

One exception to the permissive rule, by name: five crates the window needs (cssparser, cssparser-macros, dtoa-short, selectors and option-ext) are under MPL-2.0, which asks only that changes to those files be shared. Prism Reliability uses them unchanged; their source is at crates.io.

The window is drawn by the web view built into the system: on Windows the installer fetches it only if the computer lacks it, and on a Mac it is part of macOS. The lists below cover both Windows and Apple silicon Macs; a few crates are used on only one of them.

PDF reports use Typst and the fonts it carries. The terms of those fonts are in Typst-NOTICE.txt. The interface uses the Inter typeface, whose license is in Inter-OFL.txt.

## Rust crates in the calculations and reports

| Crate | Version | License |
|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| aho-corasick | 1.1.5 | Unlicense OR MIT |
| approx | 0.5.1 | Apache-2.0 |
| ar_archive_writer | 0.5.5 | Apache-2.0 WITH LLVM-exception |
| arrayref | 0.3.9 | BSD-2-Clause |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 |
| atoi_simd | 0.18.1 | MIT OR Apache-2.0 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT |
| az | 1.3.0 | MIT/Apache-2.0 |
| base64 | 0.22.1 | MIT OR Apache-2.0 |
| base64 | 0.23.1 | MIT OR Apache-2.0 |
| biblatex | 0.12.0 | MIT OR Apache-2.0 |
| bincode | 1.3.3 | MIT |
| bit-set | 0.8.0 | Apache-2.0 OR MIT |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| by_address | 1.2.1 | MIT OR Apache-2.0 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| byteorder | 1.5.1 | Unlicense OR MIT |
| byteorder-lite | 0.1.0 | Unlicense OR MIT |
| calamine | 0.41.0 | MIT |
| cc | 1.16.0 | MIT OR Apache-2.0 |
| cfb | 0.17.0 | MIT |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| cfg_aliases | 0.2.2 | MIT |
| chinese-number | 0.7.8 | MIT |
| chinese-variant | 1.1.6 | MIT |
| ciborium | 0.2.2 | Apache-2.0 |
| ciborium-io | 0.2.2 | Apache-2.0 |
| ciborium-ll | 0.2.2 | Apache-2.0 |
| citationberg | 0.7.0 | MIT OR Apache-2.0 |
| cobs | 0.3.0 | MIT OR Apache-2.0 |
| codepage | 0.1.3 | Apache-2.0 OR MIT |
| codex | 0.3.0 | Apache-2.0 |
| color | 0.3.3 | Apache-2.0 OR MIT |
| color_quant | 1.1.0 | MIT |
| comemo | 0.5.1 | MIT OR Apache-2.0 |
| comemo-macros | 0.5.1 | MIT OR Apache-2.0 |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| core_detect | 1.0.0 | MIT/Apache-2.0 |
| core_maths | 0.1.1 | MIT |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 |
| csv | 1.4.0 | Unlicense/MIT |
| csv-core | 0.1.13 | Unlicense/MIT |
| data-url | 0.3.2 | MIT OR Apache-2.0 |
| debug_unsafe | 0.1.4 | MIT OR Apache-2.0 |
| deranged | 0.5.9 | MIT OR Apache-2.0 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 |
| ecow | 0.2.6 | MIT OR Apache-2.0 |
| either | 1.19.0 | MIT OR Apache-2.0 |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| enum-ordinalize | 4.4.2 | MIT |
| enum-ordinalize-derive | 4.4.2 | MIT |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| euclid | 0.22.14 | MIT OR Apache-2.0 |
| fancy-regex | 0.16.2 | MIT |
| fast-float2 | 0.2.4 | MIT OR Apache-2.0 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| fearless_simd | 0.4.1 | Apache-2.0 OR MIT |
| fearless_simd | 1.4.0 | Apache-2.0 OR MIT |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| float-cmp | 0.9.0 | MIT |
| fnv | 1.0.7 | Apache-2.0 / MIT |
| foldhash | 0.2.0 | Zlib |
| font-types | 0.11.3 | MIT OR Apache-2.0 |
| fontdb | 0.23.0 | MIT |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| gif | 0.14.2 | MIT OR Apache-2.0 |
| glidesort | 0.1.2 | MIT OR Apache-2.0 |
| guillotiere | 0.7.0 | MIT/Apache-2.0 |
| half | 2.7.1 | MIT OR Apache-2.0 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| hayagriva | 0.10.1 | MIT OR Apache-2.0 |
| hayro | 0.7.1 | Apache-2.0 OR MIT |
| hayro-ccitt | 0.3.0 | Apache-2.0 OR MIT |
| hayro-ccitt | 0.4.0 | Apache-2.0 OR MIT |
| hayro-cmap | 0.1.2 | Apache-2.0 OR MIT |
| hayro-interpret | 0.7.0 | Apache-2.0 OR MIT |
| hayro-jbig2 | 0.3.1 | Apache-2.0 OR MIT |
| hayro-jpeg2000 | 0.3.5 | Apache-2.0 OR MIT |
| hayro-postscript | 0.2.0 | Apache-2.0 OR MIT |
| hayro-svg | 0.7.0 | Apache-2.0 OR MIT |
| hayro-syntax | 0.7.2 | Apache-2.0 OR MIT |
| hayro-write | 0.7.0 | Apache-2.0 OR MIT |
| heck | 0.5.0 | MIT OR Apache-2.0 |
| hypher | 0.1.8 | MIT OR Apache-2.0 |
| icu_collator | 2.4.1 | Unicode-3.0 |
| icu_collator_data | 2.4.0 | Unicode-3.0 |
| icu_collections | 2.4.0 | Unicode-3.0 |
| icu_locale | 2.4.1 | Unicode-3.0 |
| icu_locale_core | 2.4.0 | Unicode-3.0 |
| icu_locale_data | 2.4.1 | Unicode-3.0 |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 |
| icu_normalizer | 2.4.0 | Unicode-3.0 |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 |
| icu_properties | 2.4.0 | Unicode-3.0 |
| icu_properties_data | 2.4.0 | Unicode-3.0 |
| icu_provider | 2.4.0 | Unicode-3.0 |
| icu_provider_blob | 2.4.0 | Unicode-3.0 |
| icu_segmenter | 2.4.0 | Unicode-3.0 |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 |
| idna | 1.1.0 | MIT OR Apache-2.0 |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT |
| image | 0.25.10 | MIT OR Apache-2.0 |
| image-webp | 0.2.5 | MIT OR Apache-2.0 |
| imagesize | 0.14.0 | MIT |
| indexmap | 2.15.0 | Apache-2.0 OR MIT |
| infer | 0.19.0 | MIT |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| kamadak-exif | 0.6.2 | BSD-2-Clause |
| krilla | 0.8.2 | MIT OR Apache-2.0 |
| krilla-svg | 0.8.1 | MIT OR Apache-2.0 |
| kurbo | 0.13.2 | Apache-2.0 OR MIT |
| libc | 0.2.192 | MIT OR Apache-2.0 |
| libm | 0.2.16 | MIT |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT |
| linked-hash-map | 0.5.6 | MIT/Apache-2.0 |
| lipsum | 0.9.1 | MIT |
| litemap | 0.8.3 | Unicode-3.0 |
| lock_api | 0.4.14 | MIT OR Apache-2.0 |
| log | 0.4.35 | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT |
| mutate_once | 0.1.2 | BSD-2-Clause |
| nix | 0.32.0 | MIT |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 |
| num-conv | 0.2.2 | MIT OR Apache-2.0 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| object | 0.39.1 | Apache-2.0 OR MIT |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| palette | 0.7.7 | MIT OR Apache-2.0 |
| palette_derive | 0.7.7 | MIT OR Apache-2.0 |
| palette_math | 0.7.7 | MIT OR Apache-2.0 |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 |
| paste | 1.0.15 | MIT OR Apache-2.0 |
| pdf-writer | 0.15.0 | MIT OR Apache-2.0 |
| peniko | 0.6.1 | Apache-2.0 OR MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| phf | 0.13.1 | MIT |
| phf_generator | 0.13.1 | MIT |
| phf_macros | 0.13.1 | MIT |
| phf_shared | 0.13.1 | MIT |
| pic-scale | 0.7.18 | BSD-3-Clause OR Apache-2.0 |
| pico-args | 0.5.0 | MIT |
| plist | 1.11.0 | MIT |
| png | 0.18.1 | MIT OR Apache-2.0 |
| polycool | 0.4.0 | MIT OR Apache-2.0 |
| portable-atomic | 1.15.0 | Apache-2.0 OR MIT |
| postcard | 1.2.0 | MIT OR Apache-2.0 |
| potential_utf | 0.1.6 | Unicode-3.0 |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 |
| prismqda-stats | 1.1.0 | Apache-2.0 |
| proc-macro-hack | 0.5.20+deprecated | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.109 | MIT OR Apache-2.0 |
| psm | 0.1.32 | MIT OR Apache-2.0 |
| pxfm | 0.2.4 | BSD-3-Clause OR Apache-2.0 |
| quick-error | 2.0.1 | MIT/Apache-2.0 |
| quick-xml | 0.38.4 | MIT |
| quick-xml | 0.42.0 | MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| rand | 0.8.8 | MIT OR Apache-2.0 |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 |
| rand_core | 0.6.4 | MIT OR Apache-2.0 |
| rayon | 1.12.0 | MIT OR Apache-2.0 |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 |
| read-fonts | 0.39.2 | MIT OR Apache-2.0 |
| regex | 1.13.2 | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| resvg | 0.47.0 | Apache-2.0 OR MIT |
| rgb | 0.8.53 | MIT |
| roman-numerals-rs | 3.1.0 | 0BSD OR CC0-1.0 |
| roxmltree | 0.21.3 | MIT OR Apache-2.0 |
| rust_decimal | 1.43.0 | MIT |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT |
| rustversion | 1.0.23 | MIT OR Apache-2.0 |
| rustybuzz | 0.20.1 | MIT |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| same-file | 1.0.6 | Unlicense/MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| semver | 1.0.28 | MIT OR Apache-2.0 |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 |
| serde_yaml | 0.9.34+deprecated | MIT OR Apache-2.0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | MIT |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 |
| simplecss | 0.2.2 | Apache-2.0 OR MIT |
| siphasher | 1.0.6 | MIT OR Apache-2.0 |
| skrifa | 0.42.1 | MIT OR Apache-2.0 |
| slab | 0.4.12 | MIT |
| slotmap | 1.1.1 | Zlib |
| smallvec | 1.16.7 | MIT OR Apache-2.0 |
| spin | 0.9.9 | MIT |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 |
| stacker | 0.1.25 | MIT OR Apache-2.0 |
| strict-num | 0.1.1 | MIT |
| strum | 0.27.2 | MIT |
| strum_macros | 0.27.2 | MIT |
| subsetter | 0.2.6 | MIT OR Apache-2.0 |
| svgtypes | 0.16.2 | Apache-2.0 OR MIT |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| synstructure | 0.14.0 | MIT |
| syntect | 5.3.0 | MIT |
| thin-vec | 0.2.21 | MIT OR Apache-2.0 |
| thiserror | 2.0.24 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 |
| time | 0.3.55 | MIT OR Apache-2.0 |
| time-core | 0.1.9 | MIT OR Apache-2.0 |
| time-macros | 0.2.32 | MIT OR Apache-2.0 |
| tiny-skia | 0.12.0 | BSD-3-Clause |
| tiny-skia-path | 0.12.0 | BSD-3-Clause |
| tinystr | 0.8.5 | Unicode-3.0 |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| toml | 0.8.23 | MIT OR Apache-2.0 |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 |
| toml_write | 0.1.2 | MIT OR Apache-2.0 |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 |
| two-face | 0.4.5 | MIT OR Apache-2.0 |
| typed-arena | 2.0.2 | MIT |
| typed-path | 0.13.0 | MIT OR Apache-2.0 |
| typst | 0.15.1 | Apache-2.0 |
| typst-assets | 0.15.1 | Apache-2.0 |
| typst-eval | 0.15.1 | Apache-2.0 |
| typst-html | 0.15.1 | Apache-2.0 |
| typst-layout | 0.15.1 | Apache-2.0 |
| typst-library | 0.15.1 | Apache-2.0 |
| typst-macros | 0.15.1 | Apache-2.0 |
| typst-pdf | 0.15.1 | Apache-2.0 |
| typst-realize | 0.15.1 | Apache-2.0 |
| typst-svg | 0.15.1 | Apache-2.0 |
| typst-syntax | 0.15.1 | Apache-2.0 |
| typst-timing | 0.15.1 | Apache-2.0 |
| typst-utils | 0.15.1 | Apache-2.0 |
| unic-langid | 0.9.6 | MIT OR Apache-2.0 |
| unic-langid-impl | 0.9.6 | MIT OR Apache-2.0 |
| unic-langid-macros | 0.9.6 | MIT OR Apache-2.0 |
| unic-langid-macros-impl | 0.9.6 | MIT OR Apache-2.0 |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 |
| unicode-bidi-mirroring | 0.4.0 | MIT/Apache-2.0 |
| unicode-ccc | 0.4.0 | MIT/Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-math-class | 0.1.0 | MIT OR Apache-2.0 |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-properties | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 |
| unicode-vo | 0.1.0 | MIT/Apache-2.0 |
| unsafe-libyaml | 0.2.11 | MIT |
| unscanny | 0.1.0 | MIT OR Apache-2.0 |
| url | 2.5.9 | MIT OR Apache-2.0 |
| usvg | 0.47.0 | Apache-2.0 OR MIT |
| utf16_iter | 1.1.0 | Apache-2.0 OR MIT |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT |
| utf_types | 1.0.0 | Apache-2.0 OR MIT |
| uuid | 1.30.0 | Apache-2.0 OR MIT |
| vello_common | 0.0.8 | Apache-2.0 OR MIT |
| vello_cpu | 0.0.8 | Apache-2.0 OR MIT |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| walkdir | 2.5.1 | Unlicense/MIT |
| wasmi | 1.1.0 | MIT/Apache-2.0 |
| wasmi_collections | 1.1.0 | MIT/Apache-2.0 |
| wasmi_core | 1.1.0 | MIT/Apache-2.0 |
| wasmi_ir | 1.1.0 | MIT/Apache-2.0 |
| wasmparser | 0.239.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| web-time | 1.1.0 | MIT OR Apache-2.0 |
| weezl | 0.1.12 | MIT OR Apache-2.0 |
| winapi-util | 0.1.11 | Unlicense OR MIT |
| windows-link | 0.101.0 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| winnow | 0.7.15 | MIT |
| write-fonts | 0.48.1 | MIT OR Apache-2.0 |
| write16 | 1.0.0 | Apache-2.0 OR MIT |
| writeable | 0.6.4 | Unicode-3.0 |
| xmlwriter | 0.1.0 | MIT |
| xmp-writer | 0.3.4 | MIT OR Apache-2.0 |
| yaml-rust | 0.4.5 | MIT/Apache-2.0 |
| yoke | 0.8.4 | Unicode-3.0 |
| yoke-derive | 0.8.4 | Unicode-3.0 |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom | 0.1.8 | Unicode-3.0 |
| zerofrom-derive | 0.1.8 | Unicode-3.0 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT |
| zerotrie | 0.2.5 | Unicode-3.0 |
| zerovec | 0.11.9 | Unicode-3.0 |
| zerovec-derive | 0.11.7 | Unicode-3.0 |
| zip | 9.10.1 | MIT |
| zlib-rs | 0.6.10 | Zlib |
| zmij | 1.0.23 | MIT |
| zopfli | 0.8.4 | Apache-2.0 |
| zune-core | 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg | 0.5.19 | MIT OR Apache-2.0 OR Zlib |

## Rust crates the desktop window adds

| Crate | Version | License |
|---|---|---|
| alloc-no-stdlib | 3.0.0 | BSD-3-Clause |
| alloc-stdlib | 0.3.0 | BSD-3-Clause |
| anyhow | 1.0.105 | MIT OR Apache-2.0 |
| bit-set | 0.11.1 | Apache-2.0 OR MIT |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 |
| block2 | 0.6.2 | MIT |
| brotli | 9.1.6 | BSD-3-Clause AND MIT |
| brotli-decompressor | 6.4.2 | BSD-3-Clause/MIT |
| bytes | 1.12.2 | MIT |
| camino | 1.2.6 | MIT OR Apache-2.0 |
| cargo-platform | 0.3.5 | MIT OR Apache-2.0 |
| cargo_metadata | 0.23.1 | MIT |
| cargo_toml | 1.0.1 | Apache-2.0 OR MIT |
| cfb | 0.14.0 | MIT |
| const-oid | 0.10.3 | Apache-2.0 OR MIT |
| cookie | 0.18.4 | MIT OR Apache-2.0 |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 |
| core-graphics | 0.25.0 | MIT OR Apache-2.0 |
| core-graphics-types | 0.2.0 | MIT OR Apache-2.0 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| cssparser | 0.38.0 | MPL-2.0 |
| cssparser-macros | 0.7.1 | MPL-2.0 |
| ctor | 1.0.15 | Apache-2.0 OR MIT |
| darling | 0.24.1 | MIT |
| darling_core | 0.24.1 | MIT |
| darling_macro | 0.24.1 | MIT |
| derive_more | 2.1.1 | MIT |
| derive_more-impl | 2.1.1 | MIT |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| dirs | 7.0.0 | MIT OR Apache-2.0 |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| dom_query | 0.30.1 | MIT |
| dpi | 0.1.2 | Apache-2.0 AND MIT |
| dtoa | 1.0.11 | MIT OR Apache-2.0 |
| dtoa-short | 0.3.5 | MPL-2.0 |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 |
| embed-resource | 3.0.12 | MIT |
| embed_plist | 1.2.2 | MIT OR Apache-2.0 |
| erased-serde | 0.4.12 | MIT OR Apache-2.0 |
| foreign-types | 0.5.0 | MIT/Apache-2.0 |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 |
| getrandom | 0.3.4 | MIT OR Apache-2.0 |
| glob | 0.3.4 | MIT OR Apache-2.0 |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 |
| html5ever | 0.40.1 | MIT OR Apache-2.0 |
| http | 1.6.0 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| ico | 0.6.0 | MIT |
| ident_case | 1.0.1 | MIT/Apache-2.0 |
| indexmap | 1.9.3 | Apache-2.0 OR MIT |
| infer | 0.22.0 | MIT |
| json-patch | 5.0.0 | MIT/Apache-2.0 |
| jsonptr | 0.8.2 | MIT OR Apache-2.0 |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 |
| mime | 0.3.18 | MIT OR Apache-2.0 |
| muda | 0.22.3 | Apache-2.0 OR MIT |
| new_debug_unreachable | 1.0.6 | MIT |
| objc2 | 0.6.5 | MIT |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-encode | 4.1.0 | MIT |
| objc2-exception-helper | 0.1.1 | Zlib OR Apache-2.0 OR MIT |
| objc2-foundation | 0.3.2 | MIT |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-uniform-type-identifiers | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-web-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| option-ext | 0.2.0 | MPL-2.0 |
| phf | 0.14.0 | MIT |
| phf_codegen | 0.14.0 | MIT |
| phf_generator | 0.14.0 | MIT |
| phf_macros | 0.14.0 | MIT |
| phf_shared | 0.14.0 | MIT |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT |
| precomputed-hash | 0.1.1 | MIT |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| rfd | 0.18.0 | MIT |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 |
| schemars | 0.8.22 | MIT |
| schemars_derive | 0.8.22 | MIT |
| selectors | 0.41.0 | MPL-2.0 |
| serde-untagged | 0.1.9 | MIT OR Apache-2.0 |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 |
| serde_with | 3.25.0 | MIT OR Apache-2.0 |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 |
| serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 |
| serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 |
| servo_arc | 0.5.0 | MIT OR Apache-2.0 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 |
| static_vcruntime | 3.0.0 | MIT OR Apache-2.0 OR Zlib |
| string_cache | 0.11.0 | MIT OR Apache-2.0 |
| string_cache_codegen | 0.11.2 | MIT OR Apache-2.0 |
| strsim | 0.11.1 | MIT |
| tao | 0.38.0 | Apache-2.0 |
| tauri | 2.13.1 | Apache-2.0 OR MIT |
| tauri-build | 2.8.1 | Apache-2.0 OR MIT |
| tauri-codegen | 2.8.1 | Apache-2.0 OR MIT |
| tauri-macros | 2.8.1 | Apache-2.0 OR MIT |
| tauri-plugin | 2.8.1 | Apache-2.0 OR MIT |
| tauri-plugin-dialog | 2.9.0 | Apache-2.0 OR MIT |
| tauri-plugin-fs | 2.8.0 | Apache-2.0 OR MIT |
| tauri-runtime | 2.13.1 | Apache-2.0 OR MIT |
| tauri-runtime-wry | 2.14.0 | Apache-2.0 OR MIT |
| tauri-utils | 2.11.1 | Apache-2.0 OR MIT |
| tauri-winres | 0.3.7 | MIT |
| tendril | 0.5.1 | MIT OR Apache-2.0 |
| tokio | 1.55.0 | MIT |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| typeid | 1.0.3 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| urlpattern | 0.6.0 | MIT |
| vswhom | 0.1.0 | MIT |
| vswhom-sys | 0.1.3 | MIT |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 |
| webview2-com | 0.39.1 | MIT |
| webview2-com-macros | 0.8.1 | MIT |
| webview2-com-sys | 0.39.1 | MIT |
| window-vibrancy | 0.8.1 | Apache-2.0 OR MIT |
| windows | 0.62.2 | MIT OR Apache-2.0 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 |
| windows-version | 0.1.7 | MIT OR Apache-2.0 |
| winnow | 1.0.5 | MIT |
| winreg | 0.56.0 | MIT |
| wry | 0.58.2 | Apache-2.0 OR MIT |

## npm packages in the interface

| Package | Version | License |
|---|---|---|
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT |
| @tauri-apps/plugin-dialog | 2.9.0 | MIT OR Apache-2.0 |
| react | 19.3.1 | MIT |
| react-dom | 19.3.1 | MIT |
| scheduler | 0.28.0 | MIT |
