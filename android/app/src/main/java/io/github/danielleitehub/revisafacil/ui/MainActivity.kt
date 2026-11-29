package io.github.danielleitehub.revisafacil.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Intent
import android.os.Bundle
import android.service.quicksettings.TileService
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.lifecycleScope
import io.github.danielleitehub.revisafacil.core.AppSettings
import io.github.danielleitehub.revisafacil.core.PtBrDictionary
import io.github.danielleitehub.revisafacil.core.ReviserEngine
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import io.github.danielleitehub.revisafacil.core.SettingsRepository
import io.github.danielleitehub.revisafacil.tile.RevisaTileService
import io.github.danielleitehub.revisafacil.ui.theme.RevisaFacilTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainActivity : ComponentActivity() {

    private lateinit var settingsRepo: SettingsRepository
    private val snackbarHostState = SnackbarHostState()
    private var settings by mutableStateOf(AppSettings())
    private var editorState by mutableStateOf(EditorUiState())
    private var revisionJob: Job? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        settingsRepo = SettingsRepository(this)
        settings = settingsRepo.load()
        editorState = editorState.copy(selectedStyle = settings.defaultStyle)

        handleShareIntent(intent)

        setContent {
            RevisaFacilTheme {
                MainScreen(
                    editorState = editorState,
                    settings = settings,
                    snackbarHostState = snackbarHostState,
                    onEditorTextChange = { text ->
                        editorState = editorState.copy(
                            inputText = text,
                            originalText = if (editorState.result == null) text else editorState.originalText,
                        )
                    },
                    onStyleSelect = { style ->
                        editorState = editorState.copy(selectedStyle = style)
                        if (settings.defaultStyle != style) {
                            val updated = settings.copy(defaultStyle = style)
                            settingsRepo.save(updated)
                            settings = updated
                            refreshQuickSettingsTile()
                        }
                        val source = editorState.originalText.ifBlank { editorState.inputText }
                        if (editorState.result != null && source.isNotBlank()) {
                            runEditorRevision(source, style)
                        }
                    },
                    onQuickToggleAutoReplace = { enabled ->
                        val updated = settings.copy(autoReplace = enabled)
                        settingsRepo.save(updated)
                        settings = updated
                        refreshQuickSettingsTile()
                        showSnack(
                            if (enabled) {
                                "Aplicação direta ativada (${settings.defaultStyle.label})."
                            } else {
                                "Prévia interativa reativada."
                            },
                        )
                    },
                    onPasteAndRevise = { pasteAndRevise() },
                    onClearEditor = {
                        revisionJob?.cancel()
                        editorState = EditorUiState(selectedStyle = editorState.selectedStyle)
                    },
                    onReviseClick = {
                        val source = editorState.inputText
                        if (source.isNotBlank()) {
                            runEditorRevision(source, editorState.selectedStyle)
                        }
                    },
                    onToggleOriginal = {
                        editorState = editorState.copy(showingOriginal = !editorState.showingOriginal)
                    },
                    onCopyResult = { copyToClipboard(editorState.inputText) },
                    onSaveSettings = { updated ->
                        settingsRepo.save(updated)
                        settings = settingsRepo.load()
                        editorState = editorState.copy(selectedStyle = settings.defaultStyle)
                        refreshQuickSettingsTile()
                        showSnack("Ajustes salvos com segurança!")
                    },
                    onTestSettings = { candidate -> testSettings(candidate) },
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleShareIntent(intent)
    }

    private fun handleShareIntent(incoming: Intent?) {
        if (incoming?.action != Intent.ACTION_SEND) return
        val shared = incoming.getStringExtra(Intent.EXTRA_TEXT)?.trim().orEmpty()
        if (shared.isNotEmpty()) {
            editorState = EditorUiState(
                inputText = shared,
                originalText = shared,
                selectedStyle = settings.defaultStyle,
            )
            runEditorRevision(shared, settings.defaultStyle)
        }
    }

    private fun pasteAndRevise() {
        val cm = getSystemService(CLIPBOARD_SERVICE) as? ClipboardManager
        val clip = cm?.primaryClip
        val text = if (clip != null && clip.itemCount > 0) {
            clip.getItemAt(0).coerceToText(this)?.toString().orEmpty().trim()
        } else {
            ""
        }
        if (text.isEmpty()) {
            showSnack("Área de transferência vazia.")
            return
        }
        editorState = editorState.copy(
            inputText = text,
            originalText = text,
            showingOriginal = false,
            result = null,
        )
        runEditorRevision(text, editorState.selectedStyle)
    }

    private fun runEditorRevision(text: String, style: RevisionStyle) {
        revisionJob?.cancel()
        editorState = editorState.copy(
            originalText = text,
            selectedStyle = style,
            isLoading = true,
            showingOriginal = false,
        )
        revisionJob = lifecycleScope.launch {
            val res = withContext(Dispatchers.IO) {
                val dict = PtBrDictionary.getOrLoad(applicationContext)
                ReviserEngine.revise(
                    text = text,
                    style = style,
                    settings = settings,
                    forceOffline = false,
                    dictionary = dict,
                )
            }
            editorState = editorState.copy(
                inputText = res.revised,
                result = res,
                isLoading = false,
            )
        }
    }

    private fun testSettings(candidate: AppSettings) {
        val sample = "a gente vamos enviar a informacao no classrom pra mim ver ,porfavor"
        lifecycleScope.launch {
            val res = withContext(Dispatchers.IO) {
                val dict = PtBrDictionary.getOrLoad(applicationContext)
                ReviserEngine.revise(
                    text = sample,
                    style = candidate.defaultStyle,
                    settings = candidate,
                    forceOffline = false,
                    dictionary = dict,
                )
            }
            showSnack("Teste (${res.engine.displayLabel()}): ${res.revised}")
        }
    }

    private fun copyToClipboard(text: String) {
        val cm = getSystemService(CLIPBOARD_SERVICE) as? ClipboardManager
        cm?.setPrimaryClip(ClipData.newPlainText("RevisaFácil", text))
        showSnack("Texto copiado para a área de transferência!")
    }

    private fun refreshQuickSettingsTile() {
        runCatching {
            TileService.requestListeningState(
                this,
                ComponentName(this, RevisaTileService::class.java),
            )
        }
    }

    private fun showSnack(message: String) {
        lifecycleScope.launch {
            snackbarHostState.showSnackbar(message)
        }
    }
}
