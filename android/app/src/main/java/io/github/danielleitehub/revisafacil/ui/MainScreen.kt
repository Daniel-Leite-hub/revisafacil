package io.github.danielleitehub.revisafacil.ui

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import io.github.danielleitehub.revisafacil.core.AppSettings
import io.github.danielleitehub.revisafacil.core.OfflineReviser
import io.github.danielleitehub.revisafacil.core.RevisionResult
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import io.github.danielleitehub.revisafacil.ui.components.StyleChipRow

data class EditorUiState(
    val inputText: String = "",
    val originalText: String = "",
    val selectedStyle: RevisionStyle = RevisionStyle.NEUTRO,
    val showingOriginal: Boolean = false,
    val isLoading: Boolean = false,
    val result: RevisionResult? = null,
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MainScreen(
    editorState: EditorUiState,
    settings: AppSettings,
    snackbarHostState: SnackbarHostState,
    onEditorTextChange: (String) -> Unit,
    onStyleSelect: (RevisionStyle) -> Unit,
    onQuickToggleAutoReplace: (Boolean) -> Unit,
    onPasteAndRevise: () -> Unit,
    onClearEditor: () -> Unit,
    onReviseClick: () -> Unit,
    onToggleOriginal: () -> Unit,
    onCopyResult: () -> Unit,
    onSaveSettings: (AppSettings) -> Unit,
    onTestSettings: (AppSettings) -> Unit,
) {
    var activeTab by rememberSaveable { mutableIntStateOf(0) }
    var showApiTutorial by remember { mutableStateOf(false) }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            text = "RevisaFácil",
                            fontWeight = FontWeight.Bold,
                        )
                        val modeBadge = when {
                            settings.offlineOnly -> "Offline"
                            settings.effectiveApiKey() != null -> "IA + Offline"
                            else -> "Offline PT-BR"
                        }
                        Surface(
                            color = MaterialTheme.colorScheme.primaryContainer,
                            shape = RoundedCornerShape(999.dp),
                        ) {
                            Text(
                                text = modeBadge,
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                            )
                        }
                    }
                },
            )
        },
        snackbarHost = { SnackbarHost(snackbarHostState) },
        bottomBar = {
            NavigationBar {
                NavigationBarItem(
                    selected = activeTab == 0,
                    onClick = { activeTab = 0 },
                    icon = { Text(text = "✓", style = MaterialTheme.typography.titleMedium) },
                    label = { Text("Revisar") },
                )
                NavigationBarItem(
                    selected = activeTab == 1,
                    onClick = { activeTab = 1 },
                    icon = { Text(text = "⚙", style = MaterialTheme.typography.titleMedium) },
                    label = { Text("Ajustes") },
                )
            }
        },
    ) { innerPadding ->
        if (activeTab == 0) {
            EditorTab(
                state = editorState,
                settings = settings,
                onTextChange = onEditorTextChange,
                onStyleSelect = onStyleSelect,
                onQuickToggleAutoReplace = onQuickToggleAutoReplace,
                onPasteAndRevise = onPasteAndRevise,
                onClear = onClearEditor,
                onRevise = onReviseClick,
                onToggleOriginal = onToggleOriginal,
                onCopy = onCopyResult,
                onOpenSettings = { activeTab = 1 },
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
            )
        } else {
            SettingsTab(
                initialSettings = settings,
                onSave = onSaveSettings,
                onTest = onTestSettings,
                onShowTutorial = { showApiTutorial = true },
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
            )
        }
    }

    if (showApiTutorial) {
        ApiKeyTutorialDialog(onDismiss = { showApiTutorial = false })
    }
}

@Composable
private fun EditorTab(
    state: EditorUiState,
    settings: AppSettings,
    onTextChange: (String) -> Unit,
    onStyleSelect: (RevisionStyle) -> Unit,
    onQuickToggleAutoReplace: (Boolean) -> Unit,
    onPasteAndRevise: () -> Unit,
    onClear: () -> Unit,
    onRevise: () -> Unit,
    onToggleOriginal: () -> Unit,
    onCopy: () -> Unit,
    onOpenSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (!settings.offlineOnly && settings.effectiveApiKey() == null) {
            Card(
                colors = CardDefaults.cardColors(
                    containerColor = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.7f),
                ),
                shape = RoundedCornerShape(14.dp),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Sem chave Gemini: revisão gramatical offline ativa. Configure sua chave para liberar os 4 estilos com IA.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSecondaryContainer,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = onOpenSettings) {
                        Text("Configurar")
                    }
                }
            }
        }

        // Ações rápidas de entrada
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedButton(
                onClick = onPasteAndRevise,
                enabled = !state.isLoading,
            ) {
                Text("Colar e revisar")
            }
            if (state.inputText.isNotEmpty() || state.originalText.isNotEmpty()) {
                TextButton(
                    onClick = onClear,
                    enabled = !state.isLoading,
                ) {
                    Text("Limpar")
                }
            }
        }

        StyleChipRow(
            selected = state.selectedStyle,
            enabled = !state.isLoading,
            onSelect = onStyleSelect,
        )

        // Controle rápido de aplicação direta usando o estilo pré-selecionado acima
        Card(
            colors = CardDefaults.cardColors(
                containerColor = if (settings.autoReplace) {
                    MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.55f)
                } else {
                    MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f)
                },
            ),
            shape = RoundedCornerShape(14.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(end = 10.dp),
                ) {
                    Text(
                        text = "Aplicar revisão diretamente ao chamar",
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Text(
                        text = if (settings.autoReplace) {
                            "Ativo: aplica \"${settings.defaultStyle.label}\" direto sem abrir prévia."
                        } else {
                            "Desativado: abre prévia no estilo \"${settings.defaultStyle.label}\"."
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Switch(
                    checked = settings.autoReplace,
                    onCheckedChange = onQuickToggleAutoReplace,
                )
            }
        }

        val shownText = if (state.showingOriginal) state.originalText else state.inputText
        OutlinedTextField(
            value = shownText,
            onValueChange = { if (!state.showingOriginal) onTextChange(it) },
            readOnly = state.showingOriginal,
            label = {
                Text(
                    when {
                        state.showingOriginal -> "Texto original"
                        state.result != null -> "Texto revisado"
                        else -> "Digite ou cole seu texto aqui"
                    },
                )
            },
            placeholder = { Text("Ex.: a gente vamos enviar a informacao no classrom amanha") },
            minLines = 5,
            maxLines = 11,
            shape = RoundedCornerShape(16.dp),
            modifier = Modifier.fillMaxWidth(),
        )

        // Linha de status da revisão
        state.result?.let { res ->
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = "${res.engine.displayLabel()} • ${res.elapsedMs} ms",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
                res.fallbackNotice?.let { notice ->
                    Text(
                        text = notice,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Button(
                onClick = onRevise,
                enabled = !state.isLoading && state.inputText.isNotBlank(),
                modifier = Modifier.weight(1f),
            ) {
                if (state.isLoading) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(18.dp),
                        strokeWidth = 2.dp,
                        color = MaterialTheme.colorScheme.onPrimary,
                    )
                } else {
                    Text("Revisar (${state.selectedStyle.label})")
                }
            }
            OutlinedButton(
                onClick = onCopy,
                enabled = !state.isLoading && state.inputText.isNotBlank(),
            ) {
                Text("Copiar")
            }
        }

        if (state.result != null) {
            TextButton(
                onClick = onToggleOriginal,
                modifier = Modifier.align(Alignment.End),
            ) {
                Text(if (state.showingOriginal) "Ver revisado" else "Ver original")
            }
        }

        Spacer(modifier = Modifier.height(4.dp))

        // Guia compacto de uso em outros apps
        Card(
            colors = CardDefaults.cardColors(
                containerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
            ),
            shape = RoundedCornerShape(16.dp),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(
                    text = "Como usar em qualquer aplicativo",
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                )
                Text(
                    text = "1. No WhatsApp, Gmail ou Classroom, selecione o texto que escreveu e toque em RevisaFácil no menu ao lado de Copiar/Colar.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    text = "2. Se algum app ocultar o menu, adicione o bloco RevisaFácil nas Configurações Rápidas do Android para revisar qualquer texto copiado.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    text = "Privacidade: nenhum histórico de mensagens é salvo no aparelho.",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }
    }
}

@Composable
private fun SettingsTab(
    initialSettings: AppSettings,
    onSave: (AppSettings) -> Unit,
    onTest: (AppSettings) -> Unit,
    onShowTutorial: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var apiKey by remember(initialSettings.geminiApiKey) { mutableStateOf(initialSettings.geminiApiKey) }
    var showKey by remember { mutableStateOf(false) }
    var model by remember(initialSettings.geminiModel) { mutableStateOf(initialSettings.effectiveModel()) }
    var defaultStyle by remember(initialSettings.defaultStyle) { mutableStateOf(initialSettings.defaultStyle) }
    var autoReplace by remember(initialSettings.autoReplace) { mutableStateOf(initialSettings.autoReplace) }
    var offlineOnly by remember(initialSettings.offlineOnly) { mutableStateOf(initialSettings.offlineOnly) }
    var ltUrl by remember(initialSettings.languageToolUrl) { mutableStateOf(initialSettings.languageToolUrl) }

    val ltUrlValid = ltUrl.isBlank() || OfflineReviser.isSafeLanguageToolUrl(ltUrl)

    fun buildCurrent(): AppSettings = AppSettings(
        geminiApiKey = apiKey.trim(),
        geminiModel = model,
        defaultStyle = defaultStyle,
        autoReplace = autoReplace,
        offlineOnly = offlineOnly,
        languageToolUrl = ltUrl.trim(),
    )

    Column(
        modifier = modifier
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        // Seção IA Gemini
        Text(
            text = "IA Online (Google Gemini)",
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.primary,
        )

        OutlinedTextField(
            value = apiKey,
            onValueChange = { apiKey = it },
            label = { Text("Chave API Gemini (cifrada no Keystore)") },
            placeholder = { Text("AIza...") },
            singleLine = true,
            visualTransformation = if (showKey) VisualTransformation.None else PasswordVisualTransformation(),
            trailingIcon = {
                TextButton(onClick = { showKey = !showKey }) {
                    Text(if (showKey) "Ocultar" else "Mostrar")
                }
            },
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier.fillMaxWidth(),
        )

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "Protegida via Android Keystore (AES-256-GCM)",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            TextButton(onClick = onShowTutorial) {
                Text("Como obter?")
            }
        }

        Text(
            text = "Modelo Gemini",
            style = MaterialTheme.typography.labelLarge,
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            AppSettings.AVAILABLE_GEMINI_MODELS.forEach { m ->
                val label = if (m == AppSettings.DEFAULT_GEMINI_MODEL) {
                    "3.5 Flash-Lite (Rápido)"
                } else {
                    "4 Hydrogen (Preciso)"
                }
                FilterChip(
                    selected = model == m,
                    onClick = { model = m },
                    label = { Text(label) },
                )
            }
        }

        HorizontalDivider()

        // Seção Estilo e Comportamento
        Text(
            text = "Estilo e Comportamento",
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.primary,
        )

        Text(
            text = "Estilo pré-selecionado (padrão)",
            style = MaterialTheme.typography.labelLarge,
        )
        StyleChipRow(
            selected = defaultStyle,
            onSelect = { defaultStyle = it },
        )

        SettingSwitchRow(
            title = "Aplicar revisão diretamente ao chamar",
            subtitle = "Ao acionar pelo menu de seleção ou bloco rápido, aplica o estilo pré-selecionado automaticamente sem abrir a prévia",
            checked = autoReplace,
            onCheckedChange = { autoReplace = it },
        )

        SettingSwitchRow(
            title = "Modo somente offline",
            subtitle = "Usa apenas regras PT-BR e o dicionário local embutido, sem acessar a internet",
            checked = offlineOnly,
            onCheckedChange = { offlineOnly = it },
        )

        HorizontalDivider()

        // Avançado (LanguageTool)
        Text(
            text = "Avançado (Opcional)",
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.primary,
        )

        OutlinedTextField(
            value = ltUrl,
            onValueChange = { ltUrl = it },
            label = { Text("URL do LanguageTool (opcional)") },
            placeholder = { Text("http://127.0.0.1:8081/v2/check ou https://...") },
            singleLine = true,
            isError = !ltUrlValid,
            supportingText = {
                Text(
                    if (ltUrlValid) {
                        "Aceita http:// apenas em localhost/127.0.0.1 ou servidores https://."
                    } else {
                        "URL bloqueada por segurança: use https:// ou http://127.0.0.1."
                    },
                )
            },
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier.fillMaxWidth(),
        )

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Button(
                onClick = { onSave(buildCurrent()) },
                enabled = ltUrlValid,
                modifier = Modifier.weight(1f),
            ) {
                Text("Salvar ajustes")
            }
            OutlinedButton(
                onClick = { onTest(buildCurrent()) },
                enabled = ltUrlValid,
            ) {
                Text("Testar")
            }
        }

        Spacer(modifier = Modifier.height(12.dp))
    }
}

@Composable
private fun SettingSwitchRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(end = 12.dp),
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyLarge,
                fontWeight = FontWeight.Medium,
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun ApiKeyTutorialDialog(onDismiss: () -> Unit) {
    val context = LocalContext.current
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Como obter sua chave Gemini") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("1. Acesse o Google AI Studio com sua conta Google.")
                Text("2. Toque em \"Create API key\" (Criar chave de API).")
                Text("3. Copie a chave (começa com \"AIza...\") e cole no campo de chave do RevisaFácil.")
                Text(
                    text = "Sua chave fica cifrada localmente no Android Keystore e nunca é enviada para servidores de terceiros.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        confirmButton = {
            Button(
                onClick = {
                    val intent = Intent(Intent.ACTION_VIEW, Uri.parse(AppSettings.AI_STUDIO_KEY_URL))
                    runCatching { context.startActivity(intent) }
                    onDismiss()
                },
            ) {
                Text("Abrir AI Studio")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Fechar")
            }
        },
    )
}
