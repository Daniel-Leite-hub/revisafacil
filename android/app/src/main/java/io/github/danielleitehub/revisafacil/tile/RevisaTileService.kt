package io.github.danielleitehub.revisafacil.tile

import android.app.PendingIntent
import android.content.Intent
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import io.github.danielleitehub.revisafacil.core.SettingsRepository
import io.github.danielleitehub.revisafacil.ui.ProcessTextActivity

/**
 * Bloco nas Configurações Rápidas do Android (Quick Settings Tile).
 * Ao tocar, abre o Bottom Sheet translúcido do RevisaFácil para revisar o texto copiado,
 * sem rodar nenhum serviço em segundo plano.
 */
class RevisaTileService : TileService() {

    override fun onStartListening() {
        super.onStartListening()
        val settings = runCatching { SettingsRepository(this).load() }.getOrNull()
        qsTile?.let { tile ->
            tile.state = Tile.STATE_INACTIVE
            tile.label = "RevisaFácil"
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                tile.subtitle = if (settings != null) {
                    val mode = if (settings.autoReplace) "Direto" else "Prévia"
                    "$mode • ${settings.defaultStyle.label}"
                } else {
                    "Revisar texto"
                }
            }
            tile.updateTile()
        }
    }

    override fun onClick() {
        super.onClick()
        val intent = Intent(this, ProcessTextActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            putExtra(ProcessTextActivity.EXTRA_FROM_TILE, true)
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            val pi = PendingIntent.getActivity(
                this,
                0,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            startActivityAndCollapse(pi)
        } else {
            @Suppress("DEPRECATION")
            startActivityAndCollapse(intent)
        }
    }
}
