package io.wingman.app.core;

/** Host JVM verification of the Android bridge's JNI symbols and durable records. */
public final class NativeCore {
    static {
        System.loadLibrary("wingman_ffi");
    }

    private static native String nativeVersion();
    private static native String nativeSnapshot(String path);
    private static native String nativeSaveCompanion(String path, String record);

    private static void requireContains(String envelope, String expected) {
        if (!envelope.contains(expected)) {
            throw new AssertionError("Expected fixture field missing from native response: " + expected);
        }
    }

    public static void main(String[] args) {
        if (args.length != 2) {
            throw new IllegalArgumentException("Supply write/read and the temporary database path");
        }
        requireContains(nativeVersion(), "\"ok\":true");
        switch (args[0]) {
            case "write" -> {
                requireContains(nativeSnapshot(args[1]), "\"companion\":null");
                String saved = nativeSaveCompanion(args[1], "{\"name\":\"Mira 🪽\",\"personality\":\"Clear\"}");
                requireContains(saved, "\"name\":\"Mira 🪽\"");
                requireContains(saved, "\"ok\":true");

                String invalid = nativeSaveCompanion(args[1], "{fixture-invalid-record");
                requireContains(invalid, "\"code\":\"invalid_input\"");
                if (invalid.contains("fixture-invalid-record")) {
                    throw new AssertionError("Invalid request body was reflected in an error");
                }
            }
            case "read" -> {
                String snapshot = nativeSnapshot(args[1]);
                requireContains(snapshot, "\"ok\":true");
                requireContains(snapshot, "\"name\":\"Mira 🪽\"");
                requireContains(snapshot, "\"personality\":\"Clear\"");
            }
            default -> throw new IllegalArgumentException("Unknown smoke test mode");
        }
        System.out.println("Host JNI " + args[0] + " passed");
    }
}
