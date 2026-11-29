package io.github.danielleitehub.revisafacil.core

import android.content.Context
import android.content.SharedPreferences

class SettingsRepository(context: Context) {
    private val prefs: SharedPreferences =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun load(): AppSettings {
        val encryptedKey = prefs.getString(KEY_API_KEY_ENC, "")
        val apiKey = SecureKeyStore.decrypt(encryptedKey)
        val rawModel = prefs.getString(KEY_MODEL, AppSettings.DEFAULT_GEMINI_MODEL)
            ?: AppSettings.DEFAULT_GEMINI_MODEL
        val settings = AppSettings(
            geminiApiKey = apiKey,
            geminiModel = rawModel,
            defaultStyle = RevisionStyle.fromId(prefs.getString(KEY_DEFAULT_STYLE, null)),
            autoReplace = prefs.getBoolean(KEY_AUTO_REPLACE, false),
            offlineOnly = prefs.getBoolean(KEY_OFFLINE_ONLY, false),
            languageToolUrl = prefs.getString(KEY_LT_URL, "") ?: "",
            apiTimeoutSeconds = prefs.getInt(KEY_TIMEOUT_SECS, 15).coerceIn(3, 60),
        )
        // Migra automaticamente modelos removidos (ex.: gemini-4-argon)
        val effective = settings.effectiveModel()
        if (effective != rawModel) {
            prefs.edit().putString(KEY_MODEL, effective).apply()
            return settings.copy(geminiModel = effective)
        }
        return settings
    }

    fun save(settings: AppSettings) {
        val encryptedKey = if (settings.geminiApiKey.isBlank()) {
            ""
        } else {
            SecureKeyStore.encrypt(settings.geminiApiKey)
        }
        val cleanLtUrl = settings.languageToolUrl.trim()
        val safeLtUrl = if (cleanLtUrl.isEmpty() || OfflineReviser.isSafeLanguageToolUrl(cleanLtUrl)) {
            cleanLtUrl
        } else {
            ""
        }
        prefs.edit()
            .putString(KEY_API_KEY_ENC, encryptedKey)
            .putString(KEY_MODEL, settings.effectiveModel())
            .putString(KEY_DEFAULT_STYLE, settings.defaultStyle.id)
            .putBoolean(KEY_AUTO_REPLACE, settings.autoReplace)
            .putBoolean(KEY_OFFLINE_ONLY, settings.offlineOnly)
            .putString(KEY_LT_URL, safeLtUrl)
            .putInt(KEY_TIMEOUT_SECS, settings.apiTimeoutSeconds.coerceIn(3, 60))
            .apply()
    }

    companion object {
        private const val PREFS_NAME = "revisafacil_settings"
        private const val KEY_API_KEY_ENC = "gemini_api_key_enc"
        private const val KEY_MODEL = "gemini_model"
        private const val KEY_DEFAULT_STYLE = "default_style"
        private const val KEY_AUTO_REPLACE = "auto_replace"
        private const val KEY_OFFLINE_ONLY = "offline_only"
        private const val KEY_LT_URL = "languagetool_url"
        private const val KEY_TIMEOUT_SECS = "api_timeout_secs"
    }
}
