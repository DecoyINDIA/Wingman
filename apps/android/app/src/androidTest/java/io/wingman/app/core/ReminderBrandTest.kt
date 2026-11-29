package io.wingman.app.core

import android.Manifest
import android.app.NotificationManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.filters.SdkSuppress
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.rule.GrantPermissionRule
import io.wingman.app.R
import io.wingman.app.background.ReminderNotifications
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
@SdkSuppress(minSdkVersion = 33)
class ReminderBrandTest {
    @get:Rule
    val notificationPermission = GrantPermissionRule.grant(Manifest.permission.POST_NOTIFICATIONS)

    @Test fun postedReminderUsesWingmanNotificationGlyph() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val manager = context.getSystemService(NotificationManager::class.java)
        val tag = "wingman-notification-brand-test"
        try {
            val notice = Notice(tag, "Wingman test reminder", "Check the notification icon", true, "")
            assertEquals("posted", ReminderNotifications.show(context, notice))
            val posted = manager.activeNotifications.single { it.tag == tag }
            assertEquals(R.drawable.ic_notification, posted.notification.smallIcon.resId)
        } finally {
            manager.cancel(tag, 0)
        }
    }
}
