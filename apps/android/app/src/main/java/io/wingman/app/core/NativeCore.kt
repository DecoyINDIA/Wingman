package io.wingman.app.core

/** Explicit, versioned bridge. Calls run through CompanionRepository's IO dispatcher. */
object NativeCore {
    init { System.loadLibrary("wingman_ffi") }
    @JvmStatic external fun nativeVersion(): String
    @JvmStatic external fun nativeSnapshot(path: String): String
    @JvmStatic external fun nativeSaveCompanion(path: String, json: String): String
    @JvmStatic external fun nativeMemories(path: String, query: String, limit: Int, offset: Int): String
    @JvmStatic external fun nativeSaveMemory(path: String, json: String): String
    @JvmStatic external fun nativeDeleteMemory(path: String, id: String, expectedVersion: Long): String
    @JvmStatic external fun nativeExport(path: String): String
    @JvmStatic external fun nativeRestorePreview(path: String, importPath: String, replaceProfile: Boolean): String
    @JvmStatic external fun nativeRestore(path: String, importPath: String, replaceProfile: Boolean, digest: String): String
    @JvmStatic external fun nativeCreateConversation(path: String, title: String): String
    @JvmStatic external fun nativeMessages(path: String, conversationId: String, before: Long, limit: Int): String
    @JvmStatic external fun nativeTasks(path: String): String
    @JvmStatic external fun nativeProposeTask(path: String, text: String, timezone: String): String
    @JvmStatic external fun nativeSaveTask(path: String, json: String): String
    @JvmStatic external fun nativeSetTaskState(path: String, id: String, state: String): String
    @JvmStatic external fun nativeRunDue(path: String, now: Long): String
    @JvmStatic external fun nativeAcknowledgeNotification(path: String, id: String, outcome: String): String
    @JvmStatic external fun nativeRecordNotificationOutcome(
        path: String,
        id: String,
        outcome: String,
        blockedReason: String,
        deliveredAt: Long
    ): String
    @JvmStatic external fun nativeReminderHealth(path: String): String
    @JvmStatic external fun nativeRedactedDiagnostics(path: String): String
    @JvmStatic external fun nativeSyncBriefTask(path: String, now: Long): String
    @JvmStatic external fun nativeLatestBrief(path: String): String
    @JvmStatic external fun nativeActivity(path: String, limit: Int): String
    @JvmStatic external fun nativeSaveSettings(path: String, json: String): String
    @JvmStatic external fun nativeDiscover(configJson: String): String
    @JvmStatic external fun nativeSend(path: String, configJson: String, conversationId: String, prompt: String, routeStateJson: String): String
    @JvmStatic external fun nativePoll(handle: String): String
    @JvmStatic external fun nativeCancel(handle: String): String
    @JvmStatic external fun nativeScamCheck(text: String, language: String): String
    @JvmStatic external fun nativeNeedsYouQueue(path: String): String
    @JvmStatic external fun nativeAcceptTask(path: String, id: String): String
    @JvmStatic external fun nativeReopenTask(path: String, id: String, note: String): String
    @JvmStatic external fun nativeCheckActionPolicy(requestJson: String): String
}
