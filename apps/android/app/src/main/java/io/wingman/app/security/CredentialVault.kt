package io.wingman.app.security

import android.content.Context
import android.annotation.SuppressLint
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Explicitly redacted; never put a connection in SavedStateHandle, logs or an export. */
class ProviderConnection(
    val protocol: String,
    val endpoint: String,
    val model: String,
    private val apiKey: String
) {
    fun requestJson(): String = JSONObject()
        .put("protocol", protocol).put("endpoint", endpoint).put("model", model)
        .put("api_key", apiKey).put("free_only", true).put("allow_personal_data", true).toString()
    internal fun encryptedPayload(): String = requestJson()
    override fun toString(): String = "ProviderConnection([redacted])"
    companion object {
        internal fun fromEncrypted(j: JSONObject) = ProviderConnection(
            j.getString("protocol"), j.getString("endpoint"), j.getString("model"), j.getString("api_key"))
    }
}

/** Credential + endpoint metadata authenticated together. Keystore material never leaves Android. */
class CredentialVault(private val context: Context, private val namespace: String = "wingman") {
    private val prefs = context.getSharedPreferences(namespace + "_credentials_v1", Context.MODE_PRIVATE)
    private val alias = namespace + ".provider.v1"
    private val aad = (namespace + ".credentials.v1:" + context.packageName).toByteArray(Charsets.UTF_8)
    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(alias, null) as? SecretKey)?.let { return it }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256).setRandomizedEncryptionRequired(true).build())
            generateKey()
        }
    }
    // KTX edit() discards commit's failure result; credential changes must acknowledge persistence.
    @SuppressLint("UseKtx")
    @Synchronized fun save(connection: ProviderConnection) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        cipher.updateAAD(aad)
        val plaintext = connection.encryptedPayload().toByteArray(Charsets.UTF_8)
        val encrypted = try { cipher.doFinal(plaintext) } finally { plaintext.fill(0) }
        val payload = JSONObject().put("version", 1)
            .put("iv", Base64.encodeToString(cipher.iv, Base64.NO_WRAP))
            .put("ciphertext", Base64.encodeToString(encrypted, Base64.NO_WRAP)).toString()
        check(prefs.edit().putString("connection", payload).commit()) { "Could not save the encrypted connection." }
    }
    @Synchronized fun load(): ProviderConnection? {
        val payload = prefs.getString("connection", null) ?: return null
        val j = JSONObject(payload)
        require(j.getInt("version") == 1) { "Unsupported credential storage version." }
        val iv = Base64.decode(j.getString("iv"), Base64.NO_WRAP)
        require(iv.size == 12) { "Invalid encrypted credential record." }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, iv))
        cipher.updateAAD(aad)
        val plaintext = cipher.doFinal(Base64.decode(j.getString("ciphertext"), Base64.NO_WRAP))
        return try { ProviderConnection.fromEncrypted(JSONObject(String(plaintext, Charsets.UTF_8))) }
        finally { plaintext.fill(0) }
    }
    @SuppressLint("UseKtx")
    @Synchronized fun disconnect() {
        check(prefs.edit().clear().commit()) { "Could not remove the connection." }
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        if (store.containsAlias(alias)) store.deleteEntry(alias)
    }
}
