package vn.kotojp.app.ui.screens

import android.Manifest
import android.content.ActivityNotFoundException
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import vn.kotojp.app.BuildConfig
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.Heatmap30Days
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.update.UpdateUiState
import java.util.Locale

private val STATS_GOAL_OPTIONS = listOf(10, 20, 30)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun StatsScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onPracticeLeeches: () -> Unit,
    onOpenWordInDict: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    var pendingInstallResume by remember { mutableStateOf(false) }
    var showInstallPermDialog by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val appContext = remember(context) { context.applicationContext }
    val scope = rememberCoroutineScope()
    val kotoColors = LocalKotoColors.current

    val startApkDownloadAndInstall: () -> Unit = {
        vm.downloadAndVerifyUpdate { apkFile ->
            try {
                appContext.startActivity(ApkInstaller.buildInstallApkIntent(appContext, apkFile))
            } catch (_: ActivityNotFoundException) {
                vm.setBackupStatus("Không tìm thấy trình cài đặt APK trên thiết bị.", isError = true)
            }
        }
    }

    val installPermLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.StartActivityForResult()
    ) {
        if (pendingInstallResume && ApkInstaller.canInstallPackages(appContext)) {
            startApkDownloadAndInstall()
        }
        pendingInstallResume = false
    }

    val notifPermLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        vm.setRemindersEnabled(granted)
    }

    val exportBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/octet-stream")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val json = vm.exportBackupJson() ?: return@launch
                appContext.contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(json.toByteArray(Charsets.UTF_8))
                }
                vm.setBackupStatus("Đã lưu bản sao lưu .kotojp thành công!", isError = false)
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi xuất sao lưu: ${e.message}", isError = true)
            }
        }
    }

    val importBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val text = appContext.contentResolver.openInputStream(uri)
                    ?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }
                    ?: return@launch
                vm.importBackupJson(text)
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi đọc tệp sao lưu: ${e.message}", isError = true)
            }
        }
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        // 1. Sole 30-day Heatmap location (matches PC!)
        state.stats?.let { st ->
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Biểu đồ chuyên cần 30 ngày", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    Heatmap30Days(st.heatmap30d)
                }
            }
        }

        // 2. Study Settings (Daily Goal + Romaji + Daily Reminder toggle)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Cài đặt học tập", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text("Mục tiêu mỗi ngày", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    STATS_GOAL_OPTIONS.forEach { g ->
                        FilterChip(
                            selected = state.dailyGoal == g,
                            onClick = { vm.setDailyGoal(g) },
                            label = { Text("$g thẻ/ngày", maxLines = 1, softWrap = false) }
                        )
                    }
                }
                HorizontalDivider()
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Hiển thị Romaji phiên âm", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                    Switch(checked = state.showRomaji, onCheckedChange = { vm.toggleShowRomaji() })
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                        Text("Nhắc ôn hàng ngày", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                        Text("Gửi thông báo khi có thẻ đến hạn", fontSize = 11.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Switch(
                        checked = state.remindersEnabled,
                        onCheckedChange = { enable ->
                            if (enable && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                                notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                            } else {
                                vm.setRemindersEnabled(enable)
                            }
                        }
                    )
                }
            }
        }

        // 3. Leech Words (tappable to jump into Dictionary + speak button)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Từ hay quên", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    if (state.leechWords.isNotEmpty()) {
                        TextButton(onClick = onPracticeLeeches) {
                            Text("Ôn ngay", fontSize = 12.5.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
                if (state.leechWords.isEmpty()) {
                    Text(
                        "Tuyệt vời! Bạn chưa bị vấp từ nào quá 3 lần.",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 13.sp
                    )
                } else {
                    state.leechWords.forEachIndexed { i, w ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onOpenWordInDict(w.kanji) }
                                .padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                                Text(
                                    "${w.kanji} (${w.hiragana})",
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 14.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    w.meaning,
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                            Text(
                                "${w.lapses} lần",
                                color = MaterialTheme.colorScheme.secondary,
                                fontWeight = FontWeight.Bold,
                                fontSize = 12.sp,
                                maxLines = 1,
                                softWrap = false
                            )
                            IconButton(onClick = { vm.speak(w.hiragana.ifBlank { w.kanji }) }) {
                                Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(18.dp))
                            }
                        }
                        if (i < state.leechWords.lastIndex) HorizontalDivider()
                    }
                }
            }
        }

        // 4. Backup & Restore (.kotojp)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Sao lưu & Khôi phục", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text(
                    "Lưu toàn bộ tiến độ FSRS, từ yêu thích và lịch sử ôn tập ra tệp .kotojp.",
                    fontSize = 12.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { exportBackupLauncher.launch("kotojp_backup.kotojp") },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Xuất sao lưu", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                    OutlinedButton(
                        onClick = { importBackupLauncher.launch(arrayOf("*/*")) },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_upload), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Khôi phục", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                }
                if (state.backupStatus.isNotBlank()) {
                    Text(
                        state.backupStatus,
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (state.backupIsError) MaterialTheme.colorScheme.error else kotoColors.goodColor
                    )
                }
            }
        }

        // 5. 1-Click Ed25519 Signed Auto-Update
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Cập nhật ứng dụng", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    Surface(
                        shape = RoundedCornerShape(999.dp),
                        color = MaterialTheme.colorScheme.primaryContainer
                    ) {
                        Text(
                            text = "v${BuildConfig.VERSION_NAME}",
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp)
                        )
                    }
                }

                when (val upd = state.updateState) {
                    is UpdateUiState.Idle -> {
                        Button(
                            onClick = { vm.checkForUpdate() },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Kiểm tra cập nhật")
                        }
                    }
                    is UpdateUiState.Checking -> {
                        Button(
                            onClick = {},
                            enabled = false,
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Đang kiểm tra...")
                        }
                    }
                    is UpdateUiState.UpToDate -> {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                Icon(
                                    painterResource(R.drawable.ic_ui_check),
                                    contentDescription = null,
                                    tint = kotoColors.goodColor,
                                    modifier = Modifier.size(16.dp)
                                )
                                Spacer(Modifier.width(6.dp))
                                Text(
                                    "Đang ở bản mới nhất (v${upd.currentVersion})",
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = kotoColors.goodColor
                                )
                            }
                            TextButton(onClick = { vm.checkForUpdate() }) {
                                Text("Kiểm tra lại", fontSize = 12.5.sp)
                            }
                        }
                    }
                    is UpdateUiState.Available -> {
                        val rel = upd.update
                        val sizeMb = String.format(Locale.US, "%.1f MB", rel.sizeBytes.toDouble() / (1024.0 * 1024.0))
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Text(
                                "Có bản mới v${rel.versionName} • $sizeMb",
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = kotoColors.accentText,
                                modifier = Modifier.align(Alignment.CenterVertically)
                            )
                            Surface(
                                shape = RoundedCornerShape(999.dp),
                                color = kotoColors.goodBg,
                                modifier = Modifier.align(Alignment.CenterVertically)
                            ) {
                                Text(
                                    "Đã xác thực Ed25519",
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = kotoColors.goodFg,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                )
                            }
                        }
                        if (rel.releaseNotes.isNotBlank()) {
                            Text(
                                rel.releaseNotes,
                                fontSize = 12.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 4,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        Button(
                            onClick = {
                                if (ApkInstaller.canInstallPackages(appContext)) {
                                    startApkDownloadAndInstall()
                                } else {
                                    pendingInstallResume = true
                                    showInstallPermDialog = true
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Cập nhật ngay")
                        }
                    }
                    is UpdateUiState.Downloading -> {
                        Text(upd.stageText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        LinearProgressIndicator(progress = { upd.progress }, modifier = Modifier.fillMaxWidth())
                        Text(upd.progressText, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    is UpdateUiState.Verifying -> {
                        Text(upd.stageText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                    }
                    is UpdateUiState.Error -> {
                        Text(upd.message, fontSize = 13.sp, color = MaterialTheme.colorScheme.error)
                        Button(
                            onClick = { vm.checkForUpdate() },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Thử lại")
                        }
                    }
                }
            }
        }
    }

    if (showInstallPermDialog) {
        AlertDialog(
            onDismissRequest = {
                showInstallPermDialog = false
                pendingInstallResume = false
            },
            title = { Text("Cho phép KotoJP cài bản cập nhật") },
            text = {
                Text("Cần bật quyền 'Cài đặt ứng dụng không xác định' cho riêng KotoJP (chỉ bật 1 lần, không cần bật Gỡ lỗi USB).")
            },
            confirmButton = {
                Button(onClick = {
                    showInstallPermDialog = false
                    installPermLauncher.launch(ApkInstaller.buildInstallPermissionIntent(appContext))
                }) {
                    Text("Mở cài đặt quyền")
                }
            },
            dismissButton = {
                TextButton(onClick = {
                    showInstallPermDialog = false
                    pendingInstallResume = false
                }) {
                    Text("Để sau")
                }
            }
        )
    }
}
