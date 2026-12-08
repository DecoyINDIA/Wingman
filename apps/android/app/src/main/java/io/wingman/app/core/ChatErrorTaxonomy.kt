package io.wingman.app.core

import android.content.Context
import io.wingman.app.R

/**
 * Normalized 5-category chat error taxonomy. Raw provider error strings never cross this boundary.
 */
enum class ChatErrorCategory(val code: String) {
    RATE_LIMITED("rate_limited"),
    FREE_LIMIT_REACHED("free_limit_reached"),
    ROUTE_UNAVAILABLE("route_unavailable"),
    CONSENT_NEEDED("consent_needed"),
    CANCELLED("cancelled")
}

data class NormalizedChatError(
    val category: ChatErrorCategory,
    val retryAfterSeconds: Long? = null,
    val sourceCode: String = category.code
)

object ChatErrorTaxonomy {
    fun classify(code: String?, retryAfterSeconds: Long? = null): NormalizedChatError {
        val normalizedCode = code.orEmpty().trim().lowercase()
        val boundedRetry = retryAfterSeconds?.takeIf { it > 0 }
        val category = when (normalizedCode) {
            "rate_limited", "rate_limit" -> ChatErrorCategory.RATE_LIMITED
            "free_limit_reached" -> ChatErrorCategory.FREE_LIMIT_REACHED
            "consent_required", "consent_needed", "connection_required" -> ChatErrorCategory.CONSENT_NEEDED
            "cancelled", "consumer_closed" -> ChatErrorCategory.CANCELLED
            else -> ChatErrorCategory.ROUTE_UNAVAILABLE
        }
        return NormalizedChatError(
            category = category,
            retryAfterSeconds = if (category == ChatErrorCategory.RATE_LIMITED) boundedRetry else null,
            sourceCode = normalizedCode.ifEmpty { ChatErrorCategory.ROUTE_UNAVAILABLE.code }
        )
    }

    fun formatMessage(context: Context, error: NormalizedChatError): String = when (error.category) {
        ChatErrorCategory.RATE_LIMITED -> {
            val base = context.getString(R.string.error_chat_rate_limited)
            val retry = error.retryAfterSeconds?.takeIf { it > 0 }
            if (retry != null) "$base " + context.getString(R.string.error_chat_retry_after, retry) else base
        }
        ChatErrorCategory.FREE_LIMIT_REACHED -> context.getString(R.string.error_chat_free_limit_reached)
        ChatErrorCategory.ROUTE_UNAVAILABLE -> context.getString(R.string.error_chat_route_unavailable)
        ChatErrorCategory.CONSENT_NEEDED -> context.getString(R.string.error_chat_consent_needed)
        ChatErrorCategory.CANCELLED -> context.getString(R.string.error_chat_cancelled)
    }

    /** Pure-JVM fallback mirroring values/strings.xml and values-hi/strings.xml for unit tests & non-Context controllers. */
    fun formatMessage(language: String, error: NormalizedChatError): String {
        val hi = normalizeBriefLanguage(language) == "hi"
        return when (error.category) {
            ChatErrorCategory.RATE_LIMITED -> {
                val base = if (hi) {
                    "प्रदाता की दर सीमा पूरी हो गई है। दोबारा कोशिश करने से पहले प्रतीक्षा करें। कोई फ़ॉलबैक प्रदाता उपयोग नहीं हुआ।"
                } else {
                    "The provider rate limit was reached. Wait before trying again. No fallback provider was used."
                }
                val retry = error.retryAfterSeconds?.takeIf { it > 0 }
                if (retry != null) {
                    val suffix = if (hi) "$retry सेकंड में फिर कोशिश करें।" else "Try again in $retry seconds."
                    "$base $suffix"
                } else {
                    base
                }
            }
            ChatErrorCategory.FREE_LIMIT_REACHED -> if (hi) {
                "दैनिक मुफ़्त AI सीमा पूरी हो गई है (50 अनुरोध/दिन)। यह 05:30 IST (00:00 UTC) पर रीसेट होती है। फ़ोन-ओनली मोड (Rung 0) चुनें या उपलब्ध होने पर ऑन-डिवाइस AI उपयोग करें।"
            } else {
                "Daily free AI limit reached (50 requests/day). Resets at 05:30 IST (00:00 UTC). Switch to phone-only mode (Rung 0) or use on-device AI when available."
            }
            ChatErrorCategory.ROUTE_UNAVAILABLE -> if (hi) {
                "यह AI मार्ग अभी उपलब्ध नहीं है या मुफ़्त के रूप में सत्यापित नहीं हो सका। आपका साथी, यादें और रिमाइंडर इस फ़ोन पर काम करते रहेंगे।"
            } else {
                "This AI route is unavailable or could not be verified as free right now. Your companion, memories, and reminders still work on this phone."
            }
            ChatErrorCategory.CONSENT_NEEDED -> if (hi) {
                "AI प्रदाता को संदेश भेजने से पहले सेटिंग्स में क्लाउड AI चालू करें और डेटा साझा करने की सहमति दें।"
            } else {
                "Turn on Cloud AI and confirm data sharing in Settings before sending messages to an AI provider."
            }
            ChatErrorCategory.CANCELLED -> if (hi) {
                "उत्तर रोक दिया गया। पहले से प्राप्त पाठ अधूरे रूप में सहेजा गया है; हो सकता है प्रदाता ने इसे रिमोट पर पूरा कर लिया हो।"
            } else {
                "Response stopped. Any text already received is kept as interrupted; the provider may have finished processing it remotely."
            }
        }
    }
}
