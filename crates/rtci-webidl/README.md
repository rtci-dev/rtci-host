# rtci-webidl

Zero-dependency (`#![no_std]`, `#![forbid(unsafe_code)]`) crate packaging the W3C WebRTC 1.0 JavaScript WebIDL layer (`01_webrtc.js`–`06_identity.js`) and TypeScript declarations (`lib.deno_webrtc.d.ts`) for [`rtci-host`](https://crates.io/crates/rtci-host) embedders such as [Dodo](https://github.com/are-we-dodo-yet/dodo) and [Denext](https://denext.dev).

## Usage

### In a `deno_core` extension (`ext/webrtc`)

```rust,ignore
deno_core::extension!(
  deno_webrtc,
  deps = [deno_web, deno_net],
  ops = [ /* ... */ ],
  lazy_loaded_js = ["00_frontend.js"],
  customizer = |ext: &mut deno_core::Extension| {
    let files = ext.lazy_loaded_js_files.to_mut();
    for &(specifier, source) in rtci_webidl::LAZY_JS_FILES {
      files.push(deno_core::ExtensionFileSource::new_computed(
        specifier,
        std::sync::Arc::from(source),
      ));
    }
  },
);
```

### In a TypeScript compiler (`cli/build.rs` + `cli/tsc/mod.rs`)

Embed or zstd-compress `rtci_webidl::WEBRTC_DTS` directly without vendoring a 2,200-line `.d.ts` file into the host repository.

## W3C Conformance Suite

The full 5,400-line W3C WebRTC conformance test suite lives in `crates/rtci-webidl/tests/w3c/` in the [`rtci-dev/rtci-host`](https://github.com/rtci-dev/rtci-host) repository so embedders only need to maintain a concise integration test suite for their own runtime boundary.

## License

Dual-licensed under `MIT OR Apache-2.0`.
