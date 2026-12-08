# `evals/scam-check` — Scam Check v0 Seed Set

Deterministic evaluation dataset for `wingman_core::scam::check_scam` covering synthetic scam messages and benign messages across English, Devanagari Hindi, and Hinglish.

## Coverage

- **Total messages:** 220 (110 `warn` + 110 `clear`, 100% synthetic)
- **Languages:** English, Devanagari Hindi, Hinglish
- **Scam categories covered:**
  - `kyc_bank_block`: KYC / bank-block / PAN / SIM / electricity urgency
  - `otp_request`: OTP / PIN / CVV solicitation
  - `digital_arrest`: fake police / CBI / NCB / ED / TRAI / customs / FedEx threats
  - `parcel_courier`: parcel / courier / customs redelivery fee scams
  - `lottery_prize`: KBC / lottery / lucky draw / reward-expiry claim scams
  - `job_task_prepaid`: Telegram / YouTube / Google Maps review / prepaid deposit task scams
  - `upi_collect_or_apk`: QR-scan-to-receive / UPI collect / fake `.apk` / screen-share scams
  - `urgent_payment_impersonation`: emergency / new-number / boss urgent transfer impersonation
- **Benign near-misses included:** genuine bank OTP alerts ("Do not share OTP"), official `.gov.in` / e-commerce notifications, branch-only KYC reminders, and cyber-awareness advisories.

## Target Quality Bar

- **Precision on `"warn"` class:** >= 0.90
- **False-positive protection:** benign/awareness messages must not trigger false `"warn"` flags
- **Bilingual safety notice:** every flagged result (`warn` or `caution`) includes `"Never share OTP or UPI PIN"` (EN) / `"ओटीपी या यूपीआई पिन कभी साझा न करें"` (HI) and `"1930 / cybercrime.gov.in"`.
