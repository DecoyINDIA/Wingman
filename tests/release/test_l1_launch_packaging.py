"""Tests for L1 launch packaging drafts, D29/B05 guardrails, and fail-closed release dry run."""
import json
from pathlib import Path
import re
import subprocess
import sys
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
LAUNCH_DIR = ROOT / "docs/launch"
DEVANAGARI_RE = re.compile(r"[\u0900-\u097F]")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def extract_code_blocks(markdown: str) -> list[str]:
    return [match.group(1).strip() for match in re.finditer(r"```text\r?\n(.*?)\r?\n```", markdown, re.S)]


class L1LaunchPackagingTests(unittest.TestCase):
    def test_launch_drafts_exist_with_english_and_hindi_content(self):
        required = [
            "PRIVACY_POLICY_L1.md",
            "PLAY_STORE_LISTING.md",
            "DATA_SAFETY_FORM.md",
            "L1_CHECKLIST.md",
        ]
        for filename in required:
            path = LAUNCH_DIR / filename
            self.assertTrue(path.is_file(), f"Missing launch doc: {path}")
            content = read_text(path)
            self.assertGreater(len(content.strip()), 500, f"Launch doc unexpectedly short: {filename}")

        for bilingual in ("PRIVACY_POLICY_L1.md", "PLAY_STORE_LISTING.md", "DATA_SAFETY_FORM.md"):
            content = read_text(LAUNCH_DIR / bilingual)
            self.assertIn("English", content, f"Missing English section in {bilingual}")
            self.assertTrue(DEVANAGARI_RE.search(content), f"Missing Hindi (Devanagari) section in {bilingual}")

    def test_owner_placeholders_present_and_no_invented_identity_or_license(self):
        for filename in ("PRIVACY_POLICY_L1.md", "PLAY_STORE_LISTING.md"):
            content = read_text(LAUNCH_DIR / filename)
            self.assertIn("[OWNER_TODO:", content, f"Missing [OWNER_TODO: ...] placeholder in {filename}")
            # Must not invent an email address (only cybercrime.gov.in URL is expected, never an @ email).
            self.assertNotRegex(content, r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")

        for license_name in ("LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING"):
            self.assertFalse((ROOT / license_name).exists(), f"Unexpected license file created: {license_name}")

        tracked = subprocess.check_output(
            ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"], cwd=ROOT
        ).decode("utf-8", errors="replace").split("\0")
        for rel in tracked:
            if not rel:
                continue
            p = Path(rel)
            self.assertNotIn(p.suffix.lower(), {".jks", ".keystore", ".p12", ".pfx"}, f"Keystore artifact found: {rel}")

    def test_store_listing_character_limits_and_d29_no_on_time_claim(self):
        listing = read_text(LAUNCH_DIR / "PLAY_STORE_LISTING.md")
        blocks = extract_code_blocks(listing)
        self.assertEqual(len(blocks), 6, "Expected 6 code blocks (EN + HI title, short, full descriptions)")

        en_title, en_short, en_full, hi_title, hi_short, hi_full = blocks
        self.assertLessEqual(len(en_title), 30, f"EN title exceeds 30 chars: {len(en_title)}")
        self.assertLessEqual(len(en_short), 80, f"EN short description exceeds 80 chars: {len(en_short)}")
        self.assertLessEqual(len(en_full), 4000, f"EN full description exceeds 4000 chars: {len(en_full)}")
        self.assertLessEqual(len(hi_title), 30, f"HI title exceeds 30 chars: {len(hi_title)}")
        self.assertLessEqual(len(hi_short), 80, f"HI short description exceeds 80 chars: {len(hi_short)}")
        self.assertLessEqual(len(hi_full), 4000, f"HI full description exceeds 4000 chars: {len(hi_full)}")

        # D29: never claim reminders are always on time.
        forbidden_phrases = [
            "always on time",
            "never miss a reminder",
            "never misses a reminder",
            "100% on time",
            "guaranteed on-time",
            "guaranteed on time",
            "हमेशा समय पर",
        ]
        strings_en = read_text(ROOT / "apps/android/app/src/main/res/values/strings.xml")
        strings_hi = read_text(ROOT / "apps/android/app/src/main/res/values-hi/strings.xml")
        store_copy = "\n".join(blocks)
        for surface_name, text in (
            ("PLAY_STORE_LISTING.md (store copy blocks)", store_copy),
            ("strings.xml", strings_en),
            ("values-hi/strings.xml", strings_hi),
        ):
            lowered = text.lower()
            for phrase in forbidden_phrases:
                self.assertNotIn(phrase, lowered, f"D29 violation ({phrase!r}) in {surface_name}")

        # Must state 18+, reminder caveat, and pre-U3 local-only storage caveat.
        self.assertIn("18+", en_full)
        self.assertIn("18+", hi_full)
        self.assertIn("switched off", en_full.lower())
        self.assertIn("फ़ोन बंद होने पर", hi_full)
        self.assertIn("U3", en_full)
        self.assertIn("U3", hi_full)

    def test_in_app_known_limitations_strings_present_in_en_and_hi(self):
        required_keys = {
            "settings_known_limitations_summary",
            "known_limitations_title",
            "known_limitations_item_ondevice",
            "known_limitations_item_voice",
            "known_limitations_item_spaces",
            "known_limitations_item_encryption",
            "known_limitations_item_tools_proactivity",
            "known_limitations_item_cloud",
            "known_limitations_item_device_testing",
            "known_limitations_item_reminders",
        }
        for rel in (
            "apps/android/app/src/main/res/values/strings.xml",
            "apps/android/app/src/main/res/values-hi/strings.xml",
        ):
            root = ET.fromstring(read_text(ROOT / rel))
            keys = {el.attrib["name"]: (el.text or "") for el in root.findall("string")}
            missing = required_keys - set(keys)
            self.assertEqual(missing, set(), f"Missing known_limitations keys in {rel}: {missing}")
            for key in required_keys:
                self.assertTrue(keys[key].strip(), f"Blank string for {key} in {rel}")

    def test_known_limitations_dialog_shows_every_l1_deferral_and_listing_discloses_them(self):
        dialog_keys = [
            "known_limitations_intro",
            "known_limitations_item_ondevice",
            "known_limitations_item_voice",
            "known_limitations_item_spaces",
            "known_limitations_item_encryption",
            "known_limitations_item_tools_proactivity",
            "known_limitations_item_cloud",
            "known_limitations_item_device_testing",
            "known_limitations_item_reminders",
        ]
        source = read_text(ROOT / "apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt")
        start = source.index("fun KnownLimitationsDialog")
        nxt = re.search(r"\n(?:@Composable|(?:private |internal )?fun )", source[start + 1:])
        body = source[start:start + 1 + nxt.start()] if nxt else source[start:]
        for key in dialog_keys:
            self.assertIn(f"R.string.{key}", body, f"Dialog does not show {key}")
        # Each L1 deferral target must be named in the matching EN and HI string.
        expected_labels = {
            "known_limitations_item_ondevice": ["U1"],
            "known_limitations_item_voice": ["U1"],
            "known_limitations_item_spaces": ["U2"],
            "known_limitations_item_encryption": ["U3"],
            "known_limitations_item_tools_proactivity": ["U4", "U5"],
            "known_limitations_item_cloud": ["R3"],
            "known_limitations_item_device_testing": ["U5"],
            "known_limitations_intro": ["U1", "U5", "R3"],
        }
        for rel in (
            "apps/android/app/src/main/res/values/strings.xml",
            "apps/android/app/src/main/res/values-hi/strings.xml",
        ):
            root = ET.fromstring(read_text(ROOT / rel))
            strings = {el.attrib["name"]: (el.text or "") for el in root.findall("string")}
            for key, labels in expected_labels.items():
                for label in labels:
                    self.assertIn(label, strings[key], f"{key} in {rel} must name {label}")
        en_text = {el.attrib["name"]: (el.text or "") for el in ET.fromstring(
            read_text(ROOT / "apps/android/app/src/main/res/values/strings.xml")).findall("string")}
        self.assertNotIn("restoring from an export file", en_text["known_limitations_item_encryption"])
        self.assertIn("SQLCipher", en_text["known_limitations_item_encryption"])
        self.assertIn("emulators", en_text["known_limitations_item_device_testing"])

        # Store listing must disclose the same deferrals (D35 hand-off; docs own the wording).
        blocks = extract_code_blocks(read_text(LAUNCH_DIR / "PLAY_STORE_LISTING.md"))
        en_full, hi_full = blocks[2], blocks[5]
        for lang, text, terms in (
            ("EN", en_full, ["SQLCipher", "emulator", "U5"]),
            ("HI", hi_full, ["एमुलेटर", "SQLCipher", "U5"]),
        ):
            for term in terms:
                self.assertIn(term, text, f"Store listing ({lang}) must disclose L1 deferral: {term!r}")

    def test_gates_json_remains_blocked_and_verify_release_gate_fails_closed(self):
        gates_path = ROOT / "releases/gates.json"
        gates = json.loads(read_text(gates_path))
        self.assertIs(gates["production_ready"], False)
        self.assertEqual(gates["source_commit"], "e70fc79e1f9601578f6c17a4fa45c9700c3455a7")
        self.assertEqual(gates["gates"]["G11"], "blocked")
        self.assertTrue(gates["blockers"], "Expected non-empty blockers while production_ready is false")

        # Dry run of verify-release-gate.py against checked-in gates.json must fail closed.
        proc = subprocess.run(
            [
                sys.executable,
                str(ROOT / "scripts/verify-release-gate.py"),
                "--commit",
                gates["source_commit"],
                "--tag",
                "v1.0.0",
                "--gate",
                str(gates_path),
                "--root",
                str(ROOT),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(proc.returncode, 0, "verify-release-gate.py must fail closed on blocked gates.json")

    def test_release_workflow_retains_readonly_signing_atomic_tag_and_fail_closed_checks(self):
        workflow = read_text(ROOT / ".github/workflows/release.yml")
        self.assertIn("build-release:", workflow)
        self.assertIn("publish:", workflow)
        self.assertIn("needs: build-release", workflow)
        self.assertIn("contents: read", workflow)
        self.assertIn("contents: write", workflow)
        self.assertIn("WINGMAN_RELEASE_APPROVAL_JSON", workflow)
        self.assertIn("validate_gate", workflow)
        self.assertIn("verify_evidence_files", workflow)
        self.assertIn("repos/{repository}/git/refs", workflow)
        self.assertIn("verify_tag()", workflow)
        self.assertIn("wingman-owner-signing.jks", workflow)
        self.assertIn("if: always()", workflow)


if __name__ == "__main__":
    unittest.main()
