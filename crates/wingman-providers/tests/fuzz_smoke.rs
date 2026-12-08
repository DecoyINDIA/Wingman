use wingman_providers::{Gateway, GatewayConfig, GenerationRequest};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrorCode {
    ResponseTooLarge,
    MalformedResponse,
}

#[derive(Debug)]
struct ProviderError {
    code: ErrorCode,
}

impl ProviderError {
    fn new(code: ErrorCode) -> Self {
        Self { code }
    }
}

#[path = "../src/sse.rs"]
mod sse;

use sse::SseDecoder;

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_bytes(&mut self, max_len: usize) -> Vec<u8> {
        let len = (self.next_u64() as usize) % (max_len + 1);
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            out.extend_from_slice(&self.next_u64().to_le_bytes());
        }
        out.truncate(len);
        out
    }
}

#[test]
fn fuzz_smoke_sse_decoder_handles_arbitrary_chunks_bom_and_bounds() {
    let curated: &[&[u8]] = &[
        b"",
        b"\r\r\n\n",
        b"\xef\xbb\xbf: comment\r\nevent: delta\rdata: hello\rdata: world\r\r",
        b"data: \xff\xfe\n\n",
        b"data: {\"partial\":true",
        b"event: error\ndata: {\"error\":{\"code\":429}}\n\n",
        b"id: 999\nretry: 1\ndata: [DONE]\n\n",
        &[b'x'; 512],
    ];

    for &payload in curated {
        for limit in [16usize, 64, 1024] {
            let mut whole = SseDecoder::new(limit);
            let _ = whole.push(payload);
            let _ = whole.has_partial_frame();

            let mut by_one = SseDecoder::new(limit);
            for byte in payload {
                match by_one.push(&[*byte]) {
                    Ok(frames) => {
                        for frame in frames {
                            let _ = (frame.data.len(), frame.event.as_deref());
                        }
                    }
                    Err(_) => break,
                }
            }
            let _ = by_one.has_partial_frame();
        }
    }

    let mut rng = SplitMix64(0x55e_f00d_u64);
    for _ in 0..500 {
        let payload = rng.next_bytes(256);
        let limit = ((rng.next_u64() as usize) % 96) + 16;
        let step = ((rng.next_u64() as usize) % 9) + 1;
        let mut decoder = SseDecoder::new(limit);
        for chunk in payload.chunks(step) {
            match decoder.push(chunk) {
                Ok(frames) => {
                    for frame in frames {
                        let _ = (frame.data.len(), frame.event.as_deref());
                    }
                }
                Err(_) => break,
            }
        }
        let _ = decoder.has_partial_frame();
    }
}

#[test]
fn fuzz_smoke_provider_config_and_request_deserialization_fail_closed() {
    let mut rng = SplitMix64(0x9988_7766_u64);
    for _ in 0..400 {
        let raw = rng.next_bytes(256);
        let _ = serde_json::from_slice::<GenerationRequest>(&raw);
        if let Ok(cfg) = serde_json::from_slice::<GatewayConfig>(&raw) {
            let _ = Gateway::new(cfg);
        }
    }
}
