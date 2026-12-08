#![no_main]

use libfuzzer_sys::fuzz_target;
use wingman_core::schedule::{
    Trigger, day_key, local_day_bounds, propose, propose_daily_brief, propose_with_clarification,
};

fuzz_target!(|data: &[u8]| {
    if data.len() < 8 {
        return;
    }
    let now = i64::from_le_bytes(data[..8].try_into().unwrap());
    let rest = &data[8..];
    let split = rest.len() / 2;
    let text = String::from_utf8_lossy(&rest[..split]);
    let tz_raw = String::from_utf8_lossy(&rest[split..]);
    let tz = if data[0] & 1 == 0 {
        "Asia/Kolkata"
    } else {
        tz_raw.as_ref()
    };

    let _ = propose(&text, tz, now);
    let _ = propose_with_clarification(&text, tz, now);
    let _ = day_key(now, tz);
    let _ = local_day_bounds(now, tz);
    let _ = propose_daily_brief(tz, u16::from(data[0]) * 6, now);

    if let Ok(trigger) = serde_json::from_slice::<Trigger>(rest) {
        let _ = trigger.next_after(now, tz);
    }
});
