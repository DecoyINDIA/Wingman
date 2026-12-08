package io.wingman.app

import android.app.Application
import io.wingman.app.core.CompanionRepository
import io.wingman.app.core.SharedPrefsBriefDismissalStore
import io.wingman.app.core.SharedPrefsOpenRouterQuotaStore
import io.wingman.app.security.CredentialVault

class WingmanApplication : Application() {
    val repository by lazy { CompanionRepository(this) }
    val vault by lazy { CredentialVault(this) }
    val briefDismissals by lazy { SharedPrefsBriefDismissalStore(this) }
    val openRouterQuota by lazy { SharedPrefsOpenRouterQuotaStore(this) }
}
