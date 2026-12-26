package vn.kotojp.app.ui.components

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import vn.kotojp.app.sync.LanSyncClient
import vn.kotojp.app.sync.SyncQrParams
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QrScannerSheet(
    onParamsReady: (SyncQrParams) -> Unit,
    onDismiss: () -> Unit
) {
    val context = LocalContext.current
    var tab by remember { mutableIntStateOf(0) } // 0 = Camera QR, 1 = Manual IP/PIN/Key
    var hasCameraPerm by remember {
        mutableStateOf(
            ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) ==
                PackageManager.PERMISSION_GRANTED
        )
    }
    var scanError by remember { mutableStateOf("") }

    var manualIpPort by remember { mutableStateOf("") }
    var manualPin by remember { mutableStateOf("") }
    var manualKey by remember { mutableStateOf("") }

    val permLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        hasCameraPerm = granted
        if (!granted) {
            scanError = "Bạn chưa cấp quyền Camera. Có thể chuyển sang tab Nhập thủ công."
        }
    }

    LaunchedEffect(tab) {
        if (tab == 0 && !hasCameraPerm) {
            permLauncher.launch(Manifest.permission.CAMERA)
        }
    }

    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = sheetState) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text("Đồng bộ nhanh với PC", fontWeight = FontWeight.Bold, fontSize = 18.sp)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(
                    selected = tab == 0,
                    onClick = { tab = 0; scanError = "" },
                    label = { Text("Quét mã QR") }
                )
                FilterChip(
                    selected = tab == 1,
                    onClick = { tab = 1; scanError = "" },
                    label = { Text("Nhập thủ công") }
                )
            }

            if (tab == 0) {
                if (hasCameraPerm) {
                    Text(
                        "Hướng camera vào mã QR đang hiện trên KotoJP PC (Thống kê → Đồng bộ QR).",
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    CameraQrPreview(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(270.dp)
                            .clip(RoundedCornerShape(16.dp)),
                        onQrDecoded = { raw ->
                            val parsed = LanSyncClient.parseQrUri(raw)
                            if (parsed != null) {
                                onParamsReady(parsed)
                                onDismiss()
                            } else {
                                scanError = "Mã QR không phải mã đồng bộ KotoJP hợp lệ."
                            }
                        }
                    )
                } else {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(140.dp),
                        contentAlignment = Alignment.Center
                    ) {
                        Button(onClick = { permLauncher.launch(Manifest.permission.CAMERA) }) {
                            Text("Cấp quyền Camera để quét QR")
                        }
                    }
                }
            } else {
                Text(
                    "Nhập thông tin hiển thị trong khung Đồng bộ QR trên máy tính:",
                    fontSize = 12.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                OutlinedTextField(
                    value = manualIpPort,
                    onValueChange = { manualIpPort = it },
                    label = { Text("Địa chỉ LAN (vd: 192.168.1.15:54321)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = manualPin,
                    onValueChange = { manualPin = it.filter(Char::isDigit).take(6) },
                    label = { Text("Mã PIN 6 số") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = manualKey,
                    onValueChange = { manualKey = it.trim() },
                    label = { Text("Khóa đồng bộ (từ màn hình PC)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                Button(
                    onClick = {
                        val parts = manualIpPort.trim().split(':')
                        val ip = parts.getOrNull(0)?.trim().orEmpty()
                        val port = parts.getOrNull(1)?.trim()?.toIntOrNull()
                        if (!LanSyncClient.isPrivateIpv4(ip) || port == null || port !in 1..65535) {
                            scanError = "Địa chỉ IP LAN hoặc cổng không hợp lệ."
                            return@Button
                        }
                        if (manualPin.length != 6 || manualKey.length < 32) {
                            scanError = "Hãy nhập đủ mã PIN 6 số và khóa đồng bộ."
                            return@Button
                        }
                        onParamsReady(SyncQrParams(listOf(ip), port, manualKey, manualPin, "PC"))
                        onDismiss()
                    },
                    modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                ) {
                    Text("Kết nối & đồng bộ 2 chiều")
                }
            }

            if (scanError.isNotBlank()) {
                Text(scanError, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.error)
            }
            OutlinedButton(
                onClick = onDismiss,
                modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp)
            ) {
                Text("Đóng")
            }
        }
    }
}

@Composable
private fun CameraQrPreview(
    modifier: Modifier = Modifier,
    onQrDecoded: (String) -> Unit
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val handled = remember { AtomicBoolean(false) }
    val executor = remember { Executors.newSingleThreadExecutor() }
    val reader = remember {
        MultiFormatReader().apply {
            setHints(mapOf(DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE)))
        }
    }

    DisposableEffect(Unit) {
        onDispose { executor.shutdown() }
    }

    AndroidView(
        modifier = modifier,
        factory = { ctx ->
            val previewView = PreviewView(ctx)
            val providerFuture = ProcessCameraProvider.getInstance(ctx)
            providerFuture.addListener({
                try {
                    val provider = providerFuture.get()
                    val preview = Preview.Builder().build().also {
                        it.surfaceProvider = previewView.surfaceProvider
                    }
                    val analysis = ImageAnalysis.Builder()
                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                        .build()
                        .also { ia ->
                            ia.setAnalyzer(executor) { imageProxy ->
                                try {
                                    if (!handled.get()) {
                                        val plane = imageProxy.planes[0]
                                        val buffer = plane.buffer
                                        val data = ByteArray(buffer.remaining())
                                        buffer.get(data)
                                        val source = PlanarYUVLuminanceSource(
                                            data,
                                            imageProxy.width,
                                            imageProxy.height,
                                            0,
                                            0,
                                            imageProxy.width,
                                            imageProxy.height,
                                            false
                                        )
                                        val bitmap = BinaryBitmap(HybridBinarizer(source))
                                        val result = reader.decodeWithState(bitmap)
                                        val text = result?.text
                                        if (!text.isNullOrBlank() && handled.compareAndSet(false, true)) {
                                            previewView.post { onQrDecoded(text) }
                                        }
                                    }
                                } catch (_: Exception) {
                                    // Frame had no readable QR code; ignore cleanly.
                                } finally {
                                    reader.reset()
                                    imageProxy.close()
                                }
                            }
                        }
                    provider.unbindAll()
                    provider.bindToLifecycle(
                        lifecycleOwner,
                        CameraSelector.DEFAULT_BACK_CAMERA,
                        preview,
                        analysis
                    )
                } catch (_: Exception) {
                }
            }, ContextCompat.getMainExecutor(ctx))
            previewView
        }
    )
}
