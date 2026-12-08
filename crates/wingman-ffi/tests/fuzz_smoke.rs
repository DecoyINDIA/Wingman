use serde_json::Value;
use wingman_core::{CompanionInput, MemoryInput, Settings, schedule::TaskProposal};
use wingman_providers::{Gateway, GatewayConfig, GenerationRequest};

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
fn fuzz_smoke_ffi_json_payloads_never_panic_or_leak_secrets() {
    let secret_sentinel = "SECRET_CANARY_FFI_PAYLOAD";
    let adversarial_json: &[String] = &[
        "".into(),
        "{".into(),
        format!("{{\"bad\":\"{secret_sentinel}\""),
        format!("{{\"name\":\"{secret_sentinel}\",\"expected_version\":\"not_an_int\"}}"),
        "{\"protocol\":\"openrouter\",\"endpoint\":\"http://127.0.0.1/api/v1\",\"api_key\":\"k\",\"model\":\"m\"}".into(),
        "{\"brief_time_minutes\":9999,\"daily_notification_limit\":999999}".into(),
        "{\"kind\":\"monthly_on_day\",\"day\":0,\"hour\":99,\"minute\":99}".into(),
    ];

    for body in adversarial_json {
        let bytes = body.as_bytes();
        let _ = serde_json::from_slice::<Value>(bytes);
        let _ = serde_json::from_slice::<CompanionInput>(bytes);
        let _ = serde_json::from_slice::<MemoryInput>(bytes);
        let _ = serde_json::from_slice::<Settings>(bytes);
        let _ = serde_json::from_slice::<TaskProposal>(bytes);
        let _ = serde_json::from_slice::<GenerationRequest>(bytes);
        if let Ok(cfg) = serde_json::from_slice::<GatewayConfig>(bytes) {
            let err = Gateway::new(cfg).err();
            if let Some(e) = err {
                assert!(!e.to_string().contains(secret_sentinel));
            }
        }
    }

    let mut rng = SplitMix64(0x4141_5252_u64);
    for _ in 0..400 {
        let raw = rng.next_bytes(256);
        let _ = serde_json::from_slice::<Value>(&raw);
        let _ = serde_json::from_slice::<CompanionInput>(&raw);
        let _ = serde_json::from_slice::<MemoryInput>(&raw);
        let _ = serde_json::from_slice::<Settings>(&raw);
        let _ = serde_json::from_slice::<TaskProposal>(&raw);
        let _ = serde_json::from_slice::<GenerationRequest>(&raw);
        if let Ok(cfg) = serde_json::from_slice::<GatewayConfig>(&raw) {
            let _ = Gateway::new(cfg);
        }
    }
}
