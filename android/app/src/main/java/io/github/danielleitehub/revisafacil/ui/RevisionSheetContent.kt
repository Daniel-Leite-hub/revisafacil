package io.github.danielleitehub.revisafacil.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.danielleitehub.revisafacil.core.RevisionResult
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import io.github.danielleitehub.revisafacil.ui.components.StyleChipRow

data class OverlayUiState(
    val originalText: String = "",
    val editedText: String = "",
    val selectedStyle: RevisionStyle = RevisionStyle.NEUTRO,
    val isLoading: Boolean = false,
    val showingOriginal: Boolean = false,
    val result: RevisionResult? = null,
    val canReplace: Boolean = false,
    val directReplaceMode: Boolean = false,
    val emptyClipboardHint: Boolean = false,
)

@Composable
fun RevisionSheetOverlay(
    state: OverlayUiState,
    onStyleSelect: (RevisionStyle) -> Unit,
    onTextChange: (String) -> Unit,
    onToggleOriginal: () -> Unit,
    onReviseNow: () -> Unit,
    onReplace: () -> Unit,
    onCopy: () -> Unit,
    onDismiss: () -> Unit,
) {
    val bgClickSource = remember { MutableInteractionSource() }
    val sheetClickSource = remember { MutableInteractionSource() }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .clickable(
                interactionSource = bgClickSource,
                indication = null,
                onClick = onDismiss,
            ),
        contentAlignment = Alignment.BottomCenter,
    ) {
        if (state.directReplaceMode && state.isLoading) {
            // Modo Substituição Direta: pílula discreta enquanto processa
            Surface(
                modifier = Modifier
                    .padding(horizontal = 24.dp, vertical = 32.dp)
                    .navigationBarsPadding()
                    .clickable(interactionSource = sheetClickSource, indication = null) {},
                shape = RoundedCornerShape(24.dp),
                tonalElevation = 6.dp,
                shadowElevation = 8.dp,
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.4.dp)
                    Text(
                        text = "Revisando (${state.selectedStyle.label})…",
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.Medium,
                    )
                    TextButton(onClick = onDismiss) {
                        Text("Cancelar")
                    }
                }
            }
            return@Box
        }

        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .imePadding()
                .clickable(interactionSource = sheetClickSource, indication = null) {},
            shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
            color = MaterialTheme.colorScheme.surface,
            tonalElevation = 4.dp,
            shadowElevation = 16.dp,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .padding(horizontal = 18.dp, vertical = 12.dp),
            ) {
                // Drag handle visual
                Box(
                    modifier = Modifier
                        .align(Alignment.CenterHorizontally)
                        .width(38.dp)
                        .height(4.dp)
                        .clip(CircleShape)
                        .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.6f)),
                )

                Spacer(modifier = Modifier.height(10.dp))

                // Cabeçalho enxuto
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "RevisaFácil",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        val subtitle = when {
                            state.isLoading -> "Revisando em ${state.selectedStyle.label}…"
                            state.emptyClipboardHint -> "Área de transferência vazia — cole ou digite abaixo"
                            state.result != null ->
                                "${state.result.engine.displayLabel()} • ${state.result.elapsedMs} ms"
                            else -> state.selectedStyle.shortHint
                        }
                        Text(
                            text = subtitle,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    TextButton(onClick = onDismiss) {
                        Text("Fechar")
                    }
                }

                Spacer(modifier = Modifier.height(6.dp))

                StyleChipRow(
                    selected = state.selectedStyle,
                    enabled = !state.isLoading,
                    onSelect = onStyleSelect,
                )

                if (state.isLoading) {
                    Spacer(modifier = Modifier.height(6.dp))
                    LinearProgressIndicator(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(3.dp)
                            .clip(CircleShape),
                    )
                }

                state.result?.fallbackNotice?.let { notice ->
                    Spacer(modifier = Modifier.height(8.dp))
                    Surface(
                        color = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.65f),
                        shape = RoundedCornerShape(10.dp),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(
                            text = notice,
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                        )
                    }
                }

                Spacer(modifier = Modifier.height(10.dp))

                val displayedText = if (state.showingOriginal) state.originalText else state.editedText
                OutlinedTextField(
                    value = displayedText,
                    onValueChange = { if (!state.showingOriginal) onTextChange(it) },
                    readOnly = state.showingOriginal,
                    label = {
                        Text(
                            when {
                                state.showingOriginal -> "Texto original (somente leitura)"
                                state.result != null -> "Texto revisado (editável)"
                                else -> "Texto para revisar"
                            },
                        )
                    },
                    minLines = 3,
                    maxLines = 7,
                    shape = RoundedCornerShape(14.dp),
                    modifier = Modifier.fillMaxWidth(),
                )

                Spacer(modifier = Modifier.height(12.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (state.result != null) {
                        TextButton(
                            onClick = onToggleOriginal,
                            enabled = !state.isLoading,
                        ) {
                            Text(if (state.showingOriginal) "Ver revisado" else "Ver original")
                        }
                    } else if (state.editedText.isNotBlank()) {
                        OutlinedButton(
                            onClick = onReviseNow,
                            enabled = !state.isLoading,
                        ) {
                            Text("Revisar")
                        }
                    }

                    Spacer(modifier = Modifier.weight(1f))

                    if (state.canReplace) {
                        OutlinedButton(
                            onClick = onCopy,
                            enabled = !state.isLoading && state.editedText.isNotBlank(),
                        ) {
                            Text("Copiar")
                        }
                        Button(
                            onClick = onReplace,
                            enabled = !state.isLoading && state.editedText.isNotBlank(),
                        ) {
                            Text("Substituir")
                        }
                    } else {
                        Button(
                            onClick = onCopy,
                            enabled = !state.isLoading && state.editedText.isNotBlank(),
                        ) {
                            Text("Copiar")
                        }
                    }
                }
            }
        }
    }
}
