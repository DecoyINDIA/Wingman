#![no_main]

use libfuzzer_sys::fuzz_target;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrorCode {
    ResponseTooLarge,
    MalformedResponse,
}

#[derive(Debug)]
struct ProviderError {
    #[allow(dead_code)]
    code: ErrorCode,
}

impl ProviderError {
    fn new(code: ErrorCode) -> Self {
        Self { code }
    }
}

#[path = "../../crates/wingman-providers/src/sse.rs"]
mod sse;

use sse::SseDecoder;

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    let limit = ((data[0] as usize) % 64).saturating_add(16);
    let payload = &data[1..];

    let mut whole = SseDecoder::new(limit);
    if let Ok(frames) = whole.push(payload) {
        for frame in frames {
            let _ = (frame.data.len(), frame.event.as_deref());
        }
    }
    let _ = whole.has_partial_frame();

    let mut chunked = SseDecoder::new(limit);
    let step = ((data[0] as usize) % 7).saturating_add(1);
    for chunk in payload.chunks(step) {
        match chunked.push(chunk) {
            Ok(frames) => {
                for frame in frames {
                    let _ = (frame.data.len(), frame.event.as_deref());
                }
            }
            Err(_) => break,
        }
    }
    let _ = chunked.has_partial_frame();
});
