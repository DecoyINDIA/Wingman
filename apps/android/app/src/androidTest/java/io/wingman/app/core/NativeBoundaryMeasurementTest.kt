package io.wingman.app.core

import android.os.Build
import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.UUID

/** Diagnostic ABI evidence, not a replacement for physical-device Macrobenchmark gates. */
@RunWith(AndroidJUnit4::class)
class NativeBoundaryMeasurementTest {
    @Test fun recordWarmedBoundaryAndSnapshotLatency() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val path = context.noBackupFilesDir.resolve("benchmark-" + UUID.randomUUID() + ".sqlite3").absolutePath
        Envelope.obj(NativeCore.nativeSnapshot(path))
        repeat(100) { NativeCore.nativeVersion() }
        val boundary = LongArray(1000) {
            val start = System.nanoTime()
            NativeCore.nativeVersion()
            System.nanoTime() - start
        }.sorted()
        repeat(10) { NativeCore.nativeSnapshot(path) }
        val snapshot = LongArray(100) {
            val start = System.nanoTime()
            NativeCore.nativeSnapshot(path)
            System.nanoTime() - start
        }.sorted()
        assertTrue(boundary.all { it > 0 })
        val report = JSONObject().put("scope","diagnostic_native_boundary_only")
            .put("production_performance_gate",false)
            .put("device_model",Build.MODEL).put("sdk",Build.VERSION.SDK_INT)
            .put("fingerprint",Build.FINGERPRINT)
            .put("boundary_calls",boundary.size)
            .put("boundary_p50_us",boundary[499] / 1000.0)
            .put("boundary_p95_us",boundary[949] / 1000.0)
            .put("snapshot_calls",snapshot.size)
            .put("snapshot_p50_ms",snapshot[49] / 1_000_000.0)
            .put("snapshot_p95_ms",snapshot[94] / 1_000_000.0)
        context.filesDir.resolve("native-boundary-measurement.json").writeText(report.toString(2))
        Log.i("WingmanBenchmark",report.toString())
    }
}
