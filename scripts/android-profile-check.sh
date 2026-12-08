#!/bin/sh
# Profile-specific emulator checks. Run as one command: android-emulator-runner
# executes each `script:` line in its own shell, so multi-line blocks break there.
set -eu
profile="$1"
serial="${2:-emulator-5554}"
out=artifacts/android-runtime
[ "$profile" = "low-ram-320dp-hi" ] || exit 0

adb -s "$serial" shell wm size 480x800
adb -s "$serial" shell wm density 240
adb -s "$serial" shell settings put system font_scale 2.0
adb -s "$serial" shell settings put system system_locales hi-IN || true
adb -s "$serial" shell pm clear io.wingman.app.dev
adb -s "$serial" shell am instrument -w -r \
  -e class "io.wingman.app.core.ReminderDeliverySuiteTest#exactAlarmFallbackAndWorkManagerReconcileWithoutDuplicates,io.wingman.app.core.ReminderDeliverySuiteTest#bootAndTimeChangeActionsAreHandledAndDeliverDueWithoutDuplicates,io.wingman.app.core.ReminderDeliverySuiteTest#reminderDeliveryRunnerCanReconcileEmptyStoreCleanly,io.wingman.app.core.NativePersistenceTest" \
  -e wingmanLocale hi-IN \
  -e wingmanFontScale 2.0 \
  -e wingmanLowRamMb 2048 \
  -e wingmanSmallestWidthDp 320 \
  io.wingman.app.dev.test/androidx.test.runner.AndroidJUnitRunner \
  > "$out/low-ram-320dp-hi-instrumentation.txt"
cat "$out/low-ram-320dp-hi-instrumentation.txt"
grep -qE '^OK \([1-9][0-9]* tests?\)' "$out/low-ram-320dp-hi-instrumentation.txt"
# `! grep` does not trip `set -e`, so fail explicitly.
if grep -qE 'FAILURES|INSTRUMENTATION_FAILED|Process crashed|INSTRUMENTATION_STATUS_CODE: -[34]' "$out/low-ram-320dp-hi-instrumentation.txt"; then
  echo "low-ram-320dp-hi instrumentation reported a failure" >&2
  exit 1
fi
adb -s "$serial" shell pm clear io.wingman.app.dev
adb -s "$serial" shell am start -W -n io.wingman.app.dev/io.wingman.app.MainActivity > "$out/low-ram-320dp-hi-launch.txt"
cat "$out/low-ram-320dp-hi-launch.txt"
grep -qE '^Status: ok' "$out/low-ram-320dp-hi-launch.txt"
sleep 3
adb -s "$serial" shell uiautomator dump /sdcard/wingman-low-ram-320dp-hi.xml || true
adb -s "$serial" pull /sdcard/wingman-low-ram-320dp-hi.xml "$out/low-ram-320dp-hi-launch.xml" || true
adb -s "$serial" exec-out screencap -p > "$out/low-ram-320dp-hi-launch.png" || true
adb -s "$serial" shell wm size reset
adb -s "$serial" shell wm density reset
adb -s "$serial" shell settings put system font_scale 1.0
