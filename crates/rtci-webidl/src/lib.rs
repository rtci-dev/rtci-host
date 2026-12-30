//! W3C WebRTC 1.0 JavaScript WebIDL surface and TypeScript declarations for
//! [`rtci-host`](https://crates.io/crates/rtci-host) embedders (Dodo, Denext,
//! Deno, and custom JavaScript runtimes).
//!
//! All six runtime-agnostic WebIDL JavaScript modules are pure 7-bit ASCII
//! factory scripts over `(transport, env)` and are embedded directly via
//! `include_str!` with **zero runtime dependencies** (`#![no_std]`).
//!
//! # Modules
//!
//! | Constant | Default specifier | Surface |
//! |---|---|---|
//! | [`WEBRTC_JS`] | `ext:deno_webrtc/01_webrtc.js` | `RTCPeerConnection`, `RTCDataChannel`, `RTCSessionDescription`, `RTCIceCandidate`, `RTCCertificate`, `RTCIceTransport`, `RTCDtlsTransport`, `RTCSctpTransport`, `RTCRtpSender`, `RTCRtpReceiver`, `RTCRtpTransceiver`, `RTCDTMFSender`, `RTCStatsReport`, `Deno.webrtc` |
//! | [`MEDIA_DEVICES_JS`] | `ext:deno_webrtc/02_media_devices.js` | `MediaStream`, `MediaStreamTrack`, `navigator.mediaDevices` |
//! | [`ENCODED_TRANSFORM_JS`] | `ext:deno_webrtc/03_encoded_transform.js` | `RTCRtpScriptTransform`, `RTCRtpScriptTransformer`, `RTCEncodedVideoFrame`, `RTCEncodedAudioFrame` |
//! | [`SFRAME_JS`] | `ext:deno_webrtc/04_sframe.js` | `SFrameTransform` (RFC 9605 end-to-end media encryption) |
//! | [`TRANSFER_JS`] | `ext:deno_webrtc/05_transfer.js` | Transferable `RTCDataChannel` across workers |
//! | [`IDENTITY_JS`] | `ext:deno_webrtc/06_identity.js` | W3C WebRTC Identity (`RTCIdentityAssertion`, `setIdentityProvider`, `getIdentityAssertion`) |
//! | [`WEBRTC_DTS`] | `lib.deno_webrtc.d.ts` | Complete TypeScript ambient declarations |

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Core W3C WebRTC 1.0 WebIDL factory script (`createWebRtc`).
pub const WEBRTC_JS: &str = include_str!("../js/01_webrtc.js");

/// Media Capture and Streams factory script (`createMediaDevices`).
pub const MEDIA_DEVICES_JS: &str = include_str!("../js/02_media_devices.js");

/// WebRTC Encoded Transform factory script (`createEncodedTransform`).
pub const ENCODED_TRANSFORM_JS: &str = include_str!("../js/03_encoded_transform.js");

/// W3C SFrame Transform factory script (`createSFrame`).
pub const SFRAME_JS: &str = include_str!("../js/04_sframe.js");

/// Transferable `RTCDataChannel` factory script (`createTransfer`).
pub const TRANSFER_JS: &str = include_str!("../js/05_transfer.js");

/// W3C WebRTC Identity factory script (`createIdentity`).
pub const IDENTITY_JS: &str = include_str!("../js/06_identity.js");

/// Complete TypeScript ambient declarations (`lib.deno_webrtc.d.ts`).
pub const WEBRTC_DTS: &str = include_str!("../dts/lib.deno_webrtc.d.ts");

/// Default `(specifier, source)` table matching the `ext:deno_webrtc/*`
/// extension namespace used by Dodo and Denext frontends.
pub const LAZY_JS_FILES: &[(&str, &str)] = &[
    ("ext:deno_webrtc/01_webrtc.js", WEBRTC_JS),
    ("ext:deno_webrtc/02_media_devices.js", MEDIA_DEVICES_JS),
    ("ext:deno_webrtc/03_encoded_transform.js", ENCODED_TRANSFORM_JS),
    ("ext:deno_webrtc/04_sframe.js", SFRAME_JS),
    ("ext:deno_webrtc/05_transfer.js", TRANSFER_JS),
    ("ext:deno_webrtc/06_identity.js", IDENTITY_JS),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_js_modules_are_non_empty_ascii_with_expected_factories() {
        let expected = [
            ("ext:deno_webrtc/01_webrtc.js", "createWebRtc"),
            ("ext:deno_webrtc/02_media_devices.js", "createMediaDevices"),
            (
                "ext:deno_webrtc/03_encoded_transform.js",
                "createEncodedTransform",
            ),
            ("ext:deno_webrtc/04_sframe.js", "createSFrame"),
            ("ext:deno_webrtc/05_transfer.js", "createTransfer"),
            ("ext:deno_webrtc/06_identity.js", "createIdentity"),
        ];

        assert_eq!(LAZY_JS_FILES.len(), expected.len());
        for ((spec, src), (exp_spec, factory)) in LAZY_JS_FILES.iter().zip(expected.iter()) {
            assert_eq!(spec, exp_spec);
            assert!(!src.is_empty(), "{spec} must not be empty");
            assert!(src.is_ascii(), "{spec} must be pure 7-bit ASCII for V8/QuickJS");
            assert!(
                src.contains(factory),
                "{spec} missing expected factory symbol `{factory}`"
            );
        }
    }

    #[test]
    fn dts_contains_core_webrtc_declarations() {
        assert!(!WEBRTC_DTS.is_empty());
        for needle in [
            "interface RTCPeerConnection",
            "interface RTCDataChannel",
            "interface RTCCertificate",
            "interface SFrameTransform",
            "interface RTCRtpScriptTransform",
            "interface MediaStreamTrack",
        ] {
            assert!(
                WEBRTC_DTS.contains(needle),
                "WEBRTC_DTS missing declaration `{needle}`"
            );
        }
    }
}
