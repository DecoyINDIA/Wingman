package io.wingman.app.security

import android.annotation.SuppressLint
import android.content.Context
import android.content.SharedPreferences
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.nio.CharBuffer
import java.security.KeyStore
import java.util.Arrays
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Explicitly redacted; never put a connection in SavedStateHandle, logs or an export.
 * Holds credential bytes in a clearable ByteArray rather than retaining long-lived copies.
 */
class ProviderConnection private constructor(
    val protocol: String,
    val endpoint: String,
    val model: String,
    private val apiKeyBytes: ByteArray
) {
    constructor(protocol: String, endpoint: String, model: String, apiKey: String) : this(
        protocol = protocol,
        endpoint = endpoint,
        model = model,
        apiKeyBytes = apiKey.toByteArray(Charsets.UTF_8)
    )

    fun withModel(newModel: String): ProviderConnection =
        ProviderConnection(protocol, endpoint, newModel, apiKeyBytes.copyOf())

    fun requestJson(): String {
        val keyString = String(apiKeyBytes, Charsets.UTF_8)
        return JSONObject()
            .put("protocol", protocol)
            .put("endpoint", endpoint)
            .put("model", model)
            .put("api_key", keyString)
            .put("free_only", true)
            .put("allow_personal_data", true)
            .toString()
    }

    internal fun encryptedPayloadBytes(): ByteArray = requestJson().toByteArray(Charsets.UTF_8)

    fun clear() {
        Arrays.fill(apiKeyBytes, 0.toByte())
    }

    fun isCleared(): Boolean = apiKeyBytes.all { it == 0.toByte() }

    override fun toString(): String = "ProviderConnection([redacted])"

    companion object {
        fun fromChars(
            protocol: String,
            endpoint: String,
            model: String,
            keyChars: CharArray
        ): ProviderConnection {
            val encoded = Charsets.UTF_8.encode(CharBuffer.wrap(keyChars))
            val bytes = ByteArray(encoded.remaining())
            encoded.get(bytes)
            if (encoded.hasArray()) {
                Arrays.fill(encoded.array(), 0.toByte())
            }
            return ProviderConnection(protocol, endpoint, model, bytes)
        }

        fun fromBytes(
            protocol: String,
            endpoint: String,
            model: String,
            keyBytes: ByteArray
        ): ProviderConnection = ProviderConnection(protocol, endpoint, model, keyBytes.copyOf())

        internal fun fromEncrypted(j: JSONObject): ProviderConnection = ProviderConnection(
            j.getString("protocol"),
            j.getString("endpoint"),
            j.getString("model"),
            j.getString("api_key")
        )
    }
}

interface VaultCipher {
    fun encrypt(aad: ByteArray, plaintext: ByteArray): Pair<ByteArray, ByteArray>
    fun decrypt(aad: ByteArray, iv: ByteArray, ciphertext: ByteArray): ByteArray
    fun deleteKey()
}

interface VaultStorage {
    fun read(): String?
    fun write(payload: String): Boolean
    fun clear(): Boolean
}

private class AndroidKeystoreVaultCipher(private val alias: String) : VaultCipher {
    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(alias, null) as? SecretKey)?.let { return it }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(
                KeyGenParameterSpec.Builder(
                    alias,
                    KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
                )
                    .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                    .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .setKeySize(256)
                    .setRandomizedEncryptionRequired(true)
                    .build()
            )
            generateKey()
        }
    }

    override fun encrypt(aad: ByteArray, plaintext: ByteArray): Pair<ByteArray, ByteArray> {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        cipher.updateAAD(aad)
        val encrypted = cipher.doFinal(plaintext)
        return cipher.iv to encrypted
    }

    override fun decrypt(aad: ByteArray, iv: ByteArray, ciphertext: ByteArray): ByteArray {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, iv))
        cipher.updateAAD(aad)
        return cipher.doFinal(ciphertext)
    }

    override fun deleteKey() {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        if (store.containsAlias(alias)) store.deleteEntry(alias)
    }
}

private class SharedPrefsVaultStorage(private val prefs: SharedPreferences) : VaultStorage {
    override fun read(): String? = prefs.getString("connection", null)

    // KTX edit() discards commit's failure result; credential changes must acknowledge persistence.
    @SuppressLint("UseKtx")
    override fun write(payload: String): Boolean =
        prefs.edit().putString("connection", payload).commit()

    @SuppressLint("UseKtx")
    override fun clear(): Boolean = prefs.edit().clear().commit()
}

/**
 * Credential + endpoint metadata authenticated together. Keystore material never leaves Android.
 * Corrupted payloads, AAD mismatches, or Keystore loss fail closed on load without touching
 * companion or memory state; calling disconnect() resets the vault cleanly.
 */
class CredentialVault internal constructor(
    private val aad: ByteArray,
    private val cipher: VaultCipher,
    private val storage: VaultStorage,
    private val encodeBase64: (ByteArray) -> String = { Base64.encodeToString(it, Base64.NO_WRAP) },
    private val decodeBase64: (String) -> ByteArray = { Base64.decode(it, Base64.NO_WRAP) }
) {
    constructor(context: Context, namespace: String = "wingman") : this(
        aad = (namespace + ".credentials.v1:" + context.packageName).toByteArray(Charsets.UTF_8),
        cipher = AndroidKeystoreVaultCipher(namespace + ".provider.v1"),
        storage = SharedPrefsVaultStorage(
            context.getSharedPreferences(namespace + "_credentials_v1", Context.MODE_PRIVATE)
        )
    )

    @Synchronized
    fun save(connection: ProviderConnection) {
        val plaintext = connection.encryptedPayloadBytes()
        val (iv, encrypted) = try {
            cipher.encrypt(aad, plaintext)
        } finally {
            Arrays.fill(plaintext, 0.toByte())
        }
        val payload = JSONObject().put("version", 1)
            .put("iv", encodeBase64(iv))
            .put("ciphertext", encodeBase64(encrypted))
            .toString()
        check(storage.write(payload)) { "Could not save the encrypted connection." }
    }

    @Synchronized
    fun load(): ProviderConnection? {
        val payload = storage.read() ?: return null
        val j = JSONObject(payload)
        require(j.getInt("version") == 1) { "Unsupported credential storage version." }
        val iv = decodeBase64(j.getString("iv"))
        require(iv.size == 12) { "Invalid encrypted credential record." }
        val ciphertext = decodeBase64(j.getString("ciphertext"))
        val plaintext = cipher.decrypt(aad, iv, ciphertext)
        return try {
            ProviderConnection.fromEncrypted(JSONObject(String(plaintext, Charsets.UTF_8)))
        } finally {
            Arrays.fill(plaintext, 0.toByte())
        }
    }

    @Synchronized
    fun disconnect() {
        check(storage.clear()) { "Could not remove the connection." }
        cipher.deleteKey()
    }
}
