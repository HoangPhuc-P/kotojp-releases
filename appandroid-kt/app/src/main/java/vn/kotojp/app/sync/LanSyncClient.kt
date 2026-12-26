package vn.kotojp.app.sync

import android.net.Uri
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.decryptSyncPayload
import uniffi.kotojp_core.encryptSyncPayload
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

data class SyncQrParams(
    val ips: List<String>,
    val port: Int,
    val keyB64: String,
    val pin: String,
    val host: String
)

object LanSyncClient {
    private const val CONNECT_TIMEOUT_MS = 2500
    private const val READ_TIMEOUT_MS = 12000

    fun isPrivateIpv4(ip: String): Boolean {
        val parts = ip.trim().split('.')
        if (parts.size != 4) return false
        val octets = parts.map { it.toIntOrNull() ?: return false }
        if (octets.any { it < 0 || it > 255 }) return false
        val a = octets[0]
        val b = octets[1]
        return a == 10 || (a == 172 && b in 16..31) || (a == 192 && b == 168)
    }

    fun parseQrUri(raw: String): SyncQrParams? {
        return try {
            val uri = Uri.parse(raw.trim())
            if (uri.scheme != "kotojp" || uri.host != "sync") return null
            val ips = (uri.getQueryParameter("ips") ?: "")
                .split(',')
                .map { it.trim() }
                .filter { isPrivateIpv4(it) }
            val port = uri.getQueryParameter("port")?.toIntOrNull() ?: return null
            val key = uri.getQueryParameter("key")?.trim().orEmpty()
            val pin = uri.getQueryParameter("pin")?.trim().orEmpty()
            val host = uri.getQueryParameter("host")?.trim().orEmpty()
            if (ips.isEmpty() || port !in 1..65535 || key.length < 32 || pin.length != 6) {
                null
            } else {
                SyncQrParams(ips, port, key, pin, host)
            }
        } catch (_: Exception) {
            null
        }
    }

    /**
     * Perform encrypted 2-way LAN sync with the PC host.
     * Payload is gzip-compressed & AES-256-GCM encrypted using the shared Rust `kotojp-core` helpers.
     * Returns the merged backup JSON received back from PC.
     */
    suspend fun syncWithHost(params: SyncQrParams, localBackupJson: String): String =
        withContext(Dispatchers.IO) {
            val encrypted = encryptSyncPayload(localBackupJson, params.keyB64)
            var lastErr: Exception? = null

            for (ip in params.ips) {
                if (!isPrivateIpv4(ip)) continue
                var conn: HttpURLConnection? = null
                try {
                    val url = URL("http://$ip:${params.port}/kotojp/sync")
                    conn = (url.openConnection() as HttpURLConnection).apply {
                        requestMethod = "POST"
                        connectTimeout = CONNECT_TIMEOUT_MS
                        readTimeout = READ_TIMEOUT_MS
                        doOutput = true
                        setRequestProperty("Content-Type", "application/octet-stream")
                        setRequestProperty("X-KotoJP-Pin", params.pin)
                        setFixedLengthStreamingMode(encrypted.size)
                    }
                    conn.outputStream.use { it.write(encrypted) }
                    val code = conn.responseCode
                    if (code != HttpURLConnection.HTTP_OK) {
                        throw IOException("PC trả về mã lỗi HTTP $code")
                    }
                    val respBytes = conn.inputStream.use { it.readBytes() }
                    return@withContext decryptSyncPayload(respBytes, params.keyB64)
                } catch (e: Exception) {
                    lastErr = e
                } finally {
                    conn?.disconnect()
                }
            }

            throw IOException(
                "Không thể kết nối PC (${params.ips.joinToString(", ")}:${params.port}). Hãy chắc chắn điện thoại và PC cùng Wi-Fi. Chi tiết: ${lastErr?.message ?: "timeout"}"
            )
        }
}
