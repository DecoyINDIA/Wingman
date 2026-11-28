package io.wingman.app.core

import org.junit.Assert.*
import org.junit.Test
import org.json.JSONObject

class BoundaryContractTest {
    @Test fun deniedEnvelopeCannotBecomeSuccessfulEmptyData() {
        val error = assertThrows(WingmanException::class.java) {
            Envelope.value("""{"ok":false,"error":{"code":"paid_usage_denied","message":"Paid usage is blocked.","retryable":false}}""")
        }
        assertEquals("paid_usage_denied", error.code)
        assertFalse(error.retryable)
    }
    @Test fun missingSuccessDataIsRejected() {
        assertThrows(WingmanException::class.java) { Envelope.value("""{"ok":true}""") }
        assertNull(Envelope.value("""{"ok":true,"data":null}"""))
    }
    @Test fun correctedMemoryPreservesRetentionAndVersionForConflictChecking() {
        val memory = Memory.from(JSONObject("""{
            "id":"m1","kind":"semantic","content":"A confirmed preference","source":"user",
            "sensitive":true,"pinned":true,"confirmed":true,"confidence":1.0,
            "version":7,"updated_at":100,"expires_at":200,"archived":false
        }"""))
        val request = memory.copy(content = "A corrected preference").saveJson()
        assertEquals(7, request.getLong("expected_version"))
        assertEquals(200, request.getLong("expires_at"))
        assertTrue(request.getBoolean("sensitive"))
        assertTrue(request.getBoolean("confirmed"))
    }
    @Test fun forwardIncompatibleSnapshotIsNotSilentlyInterpreted() {
        assertThrows(WingmanException::class.java) { Snapshot.from(JSONObject("""{"schema_version":2}""")) }
    }
}
