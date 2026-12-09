#![no_main]

use libfuzzer_sys::fuzz_target;
use wingman_core::Engine;
use wingman_core::restore::RestoreOptions;

fuzz_target!(|data: &[u8]| {
    let Ok(engine) = Engine::open(":memory:") else {
        return;
    };
    let replace_profile = data.first().is_some_and(|b| b & 1 == 1);
    let _ = engine.restore_preview(data, &RestoreOptions { replace_profile });
});
