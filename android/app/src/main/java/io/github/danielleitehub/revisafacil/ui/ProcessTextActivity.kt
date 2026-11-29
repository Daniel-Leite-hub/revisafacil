package io.github.danielleitehub.revisafacil.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.lifecycleScope
import io.github.danielleitehub.revisafacil.core.AppSettings
import io.github.danielleitehub.revisafacil.core.PtBrDictionary
import io.github.danielleitehub.revisafacil.core.ReviserEngine
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import io.github.danielleitehub.revisafacil.core.SettingsRepository
import io.github.danielleitehub.revisafacil.ui.theme.RevisaFacilTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Activity translúcida exibida como Bottom Sheet sobre o app atual.
 * Suporta:
 * 1) `ACTION_PROCESS_TEXT`: acionado direto no menu de seleção de qualquer app (substitui texto se editável).
 * 2) `EXTRA_FROM_TILE`: acionado pelo Bloco de Configurações Rápidas (lê área de transferência ao ganhar foco).
 */
class ProcessTextActivity : ComponentActivity() {

    private lateinit var settingsRepo: SettingsRepository
    private var settings: AppSettings = AppSettings()
    private var uiState by mutableStateOf(OverlayUiState())
    private var revisionJob: Job? = null
    private var waitingClipboardOnFocus = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        settingsRepo = SettingsRepository(this)
        settings = settingsRepo.load()

        handleIncomingIntent(intent)

        setContent {
            RevisaFacilTheme {
                RevisionSheetOverlay(
                    state = uiState,
                    onStyleSelect = { style ->
                        val source = uiState.originalText.ifBlank { uiState.editedText }
                        if (source.isNotBlank()) {
                            runRevision(source, style, autoApply = false)
                        } else {
                            uiState = uiState.copy(selectedStyle = style)
                        }
                    },
                    onTextChange = { newText ->
                        uiState = uiState.copy(
                            editedText = newText,
                            originalText = if (uiState.result == null) newText else uiState.originalText,
                            emptyClipboardHint = false,
                        )
                    },
                    onToggleOriginal = {
                        uiState = uiState.copy(showingOriginal = !uiState.showingOriginal)
                    },
                    onReviseNow = {
                        val source = uiState.editedText.trim()
                        if (source.isNotEmpty()) {
                            runRevision(source, uiState.selectedStyle, autoApply = false)
                        }
                    },
                    onReplace = { returnReplacedText(uiState.editedText) },
                    onCopy = { copyAndClose(uiState.editedText) },
                    onDismiss = { cancelAndClose() },
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        settings = settingsRepo.load()
        handleIncomingIntent(intent)
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus && waitingClipboardOnFocus) {
            waitingClipboardOnFocus = false
            val clipText = readClipboardText()
            if (clipText.isNotBlank()) {
                val direct = settings.autoReplace
                uiState = uiState.copy(
                    originalText = clipText,
                    editedText = clipText,
                    directReplaceMode = direct,
                    emptyClipboardHint = false,
                )
                runRevision(clipText, settings.defaultStyle, autoApply = direct)
            } else {
                uiState = uiState.copy(
                    directReplaceMode = false,
                    emptyClipboardHint = true,
                    isLoading = false,
                )
            }
        }
    }

    private fun handleIncomingIntent(incoming: Intent?) {
        revisionJob?.cancel()
        val fromTile = incoming?.getBooleanExtra(EXTRA_FROM_TILE, false) == true

        if (fromTile) {
            waitingClipboardOnFocus = true
            uiState = OverlayUiState(
                selectedStyle = settings.defaultStyle,
                canReplace = false,
                directReplaceMode = settings.autoReplace,
                isLoading = true,
            )
            return
        }

        val selected = incoming?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
        val isReadOnly = incoming?.getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false) ?: true
        val canReplace = !isReadOnly

        if (selected.isBlank()) {
            Toast.makeText(this, "Nenhum texto selecionado.", Toast.LENGTH_SHORT).show()
            cancelAndClose()
            return
        }

        val direct = settings.autoReplace
        uiState = OverlayUiState(
            originalText = selected,
            editedText = selected,
            selectedStyle = settings.defaultStyle,
            canReplace = canReplace,
            directReplaceMode = direct,
            isLoading = true,
        )
        runRevision(selected, settings.defaultStyle, autoApply = direct)
    }

    private fun runRevision(text: String, style: RevisionStyle, autoApply: Boolean) {
        revisionJob?.cancel()
        uiState = uiState.copy(
            originalText = text,
            selectedStyle = style,
            isLoading = true,
            showingOriginal = false,
        )

        revisionJob = lifecycleScope.launch {
            val result = withContext(Dispatchers.IO) {
                val dict = PtBrDictionary.getOrLoad(applicationContext)
                ReviserEngine.revise(
                    text = text,
                    style = style,
                    settings = settings,
                    forceOffline = false,
                    dictionary = dict,
                )
            }

            if (autoApply) {
                if (uiState.canReplace) {
                    val feedback = if (result.engine.isOffline && result.fallbackNotice != null) {
                        "Revisado offline (${style.label})"
                    } else {
                        "Revisado (${style.label})"
                    }
                    Toast.makeText(this@ProcessTextActivity, feedback, Toast.LENGTH_SHORT).show()
                    returnReplacedText(result.revised)
                } else {
                    copyAndClose(result.revised, styleLabel = style.label)
                }
                return@launch
            }

            uiState = uiState.copy(
                editedText = result.revised,
                result = result,
                isLoading = false,
                directReplaceMode = false,
            )
        }
    }

    private fun readClipboardText(): String {
        val cm = getSystemService(CLIPBOARD_SERVICE) as? ClipboardManager ?: return ""
        val clip = cm.primaryClip ?: return ""
        if (clip.itemCount <= 0) return ""
        return clip.getItemAt(0).coerceToText(this)?.toString().orEmpty().trim()
    }

    private fun returnReplacedText(text: String) {
        val out = Intent().apply {
            putExtra(Intent.EXTRA_PROCESS_TEXT, text)
        }
        setResult(RESULT_OK, out)
        finish()
    }

    private fun copyAndClose(text: String, styleLabel: String? = null) {
        val cm = getSystemService(CLIPBOARD_SERVICE) as? ClipboardManager
        cm?.setPrimaryClip(ClipData.newPlainText("RevisaFácil", text))
        if (styleLabel != null) {
            Toast.makeText(this, "Revisado ($styleLabel) e copiado!", Toast.LENGTH_SHORT).show()
        } else if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.S_V2) {
            Toast.makeText(this, "Texto revisado copiado!", Toast.LENGTH_SHORT).show()
        }
        setResult(RESULT_CANCELED)
        finish()
    }

    private fun cancelAndClose() {
        revisionJob?.cancel()
        setResult(RESULT_CANCELED)
        finish()
    }

    companion object {
        const val EXTRA_FROM_TILE = "io.github.danielleitehub.revisafacil.EXTRA_FROM_TILE"
    }
}
