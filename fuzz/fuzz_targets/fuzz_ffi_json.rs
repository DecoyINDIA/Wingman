#![no_main]

use libfuzzer_sys::fuzz_target;
use serde_json::Value;
use wingman_core::{CompanionInput, MemoryInput, Settings, schedule::TaskProposal};
use wingman_providers::{Gateway, GatewayConfig, GenerationRequest};

fuzz_target!(|data: &[u8]| {
    let _ = serde_json::from_slice::<Value>(data);
    let _ = serde_json::from_slice::<CompanionInput>(data);
    let _ = serde_json::from_slice::<MemoryInput>(data);
    let _ = serde_json::from_slice::<Settings>(data);
    let _ = serde_json::from_slice::<TaskProposal>(data);
    let _ = serde_json::from_slice::<GenerationRequest>(data);
    if let Ok(cfg) = serde_json::from_slice::<GatewayConfig>(data) {
        let _ = Gateway::new(cfg);
    }
});
