package vn.kotojp.app.update

import android.content.Context
import android.os.StatFs
import vn.kotojp.app.BuildConfig
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

data class VerifiedAndroidUpdate(
    val versionName: String,
    val versionCode: Int,
    val tagName: String,
    val filename: String,
    val sizeBytes: Long,
    val sha256Hex: String,
    val downloadUrl: String,
    val releaseNotes: String
)

sealed interface UpdateCheckResult {
    data class UpToDate(val currentVersion: String) : UpdateCheckResult
    data class Available(val update: VerifiedAndroidUpdate) : UpdateCheckResult
}

sealed interface UpdateUiState {
    data object Idle : UpdateUiState
    data object Checking : UpdateUiState
    data class UpToDate(val currentVersion: String) : UpdateUiState
    data class Available(val update: VerifiedAndroidUpdate) : UpdateUiState
    data class Downloading(
        val progress: Float,
        val progressText: String,
        val stageText: String
    ) : UpdateUiState
    data class Verifying(val stageText: String) : UpdateUiState
    data class Error(val message: String) : UpdateUiState
}

object GithubAppUpdater {
    private const val MAX_MANIFEST_BYTES = 512 * 1024
    private const val MAX_SIG_BYTES = 4 * 1024
    private const val MIN_FREE_BYTES = 50L * 1024L * 1024L

    private data class EtagCache(val repo: String, val etag: String, val body: String)

    @Volatile
    private var etagCache: EtagCache? = null

    fun checkLatestUpdate(
        repo: String = BuildConfig.GITHUB_REPO,
        publicKeyB64: String = BuildConfig.UPDATE_PUBLIC_KEY,
        currentVersionName: String = BuildConfig.VERSION_NAME,
        currentVersionCode: Int = BuildConfig.VERSION_CODE
    ): UpdateCheckResult {
        val apiUrl = "https://api.github.com/repos/$repo/releases/latest"
        if (!UpdateVerifier.isAllowedHttpsUrl(apiUrl, repo)) {
            throw IOException("Địa chỉ repository GitHub không hợp lệ.")
        }

        val prevCache = etagCache?.takeIf { it.repo.equals(repo, ignoreCase = true) }
        val conn = (URL(apiUrl).openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 12_000
            readTimeout = 20_000
            setRequestProperty("Accept", "application/vnd.github+json")
            setRequestProperty("User-Agent", "KotoJP-Android/$currentVersionName")
            setRequestProperty("X-GitHub-Api-Version", "2022-11-28")
            prevCache?.etag?.let { setRequestProperty("If-None-Match", it) }
        }

        val releaseBody: String = try {
            val code = conn.responseCode
            when (code) {
                304 -> prevCache?.body
                    ?: throw IOException("Không có dữ liệu bộ nhớ đệm từ GitHub.")
                404 -> throw IOException("Chưa có bản phát hành chính thức nào trên GitHub.")
                403, 429 -> throw IOException(
                    "GitHub đang giới hạn tốc độ truy vấn, vui lòng thử lại sau ít phút."
                )
                in 200..299 -> {
                    val body = String(readBytesBounded(conn.inputStream, 2 * 1024 * 1024), Charsets.UTF_8)
                    conn.getHeaderField("ETag")?.takeIf { it.isNotBlank() }?.let { etag ->
                        etagCache = EtagCache(repo, etag, body)
                    }
                    body
                }
                else -> throw IOException("GitHub trả về mã lỗi HTTP $code.")
            }
        } finally {
            conn.disconnect()
        }

        return parseAndVerifyRelease(
            releaseBody = releaseBody,
            repo = repo,
            publicKeyB64 = publicKeyB64,
            currentVersionName = currentVersionName,
            currentVersionCode = currentVersionCode
        )
    }

    internal fun parseAndVerifyRelease(
        releaseBody: String,
        repo: String,
        publicKeyB64: String,
        currentVersionName: String,
        currentVersionCode: Int,
        fetcher: (String, String, Int) -> ByteArray = ::downloadSmallHttpsAsset
    ): UpdateCheckResult {
        val rel = JSONObject(releaseBody)
        val tagName = rel.optString("tag_name", "").trim()
        val releaseNotesFallback = rel.optString("body", "").trim()
        val assets = rel.optJSONArray("assets")
            ?: throw IOException("Bản phát hành $tagName không có tệp đính kèm.")

        var manifestUrl = ""
        var sigUrl = ""
        val assetSizes = mutableMapOf<String, Long>()
        for (i in 0 until assets.length()) {
            val obj = assets.optJSONObject(i) ?: continue
            val name = obj.optString("name", "")
            val dl = obj.optString("browser_download_url", "")
            assetSizes[name] = obj.optLong("size", 0L)
            if (name == "manifest.json") manifestUrl = dl
            if (name == "manifest.json.sig") sigUrl = dl
        }

        val (manifestBytes, sigBytes) = if (manifestUrl.isNotBlank() && sigUrl.isNotBlank()) {
            Pair(
                fetcher(manifestUrl, repo, MAX_MANIFEST_BYTES),
                fetcher(sigUrl, repo, MAX_SIG_BYTES)
            )
        } else {
            val rawBase = "https://raw.githubusercontent.com/$repo/updater-metadata"
            val candidates = listOf(
                "$rawBase/releases/$tagName/manifest.json" to "$rawBase/releases/$tagName/manifest.json.sig",
                "$rawBase/latest/manifest.json" to "$rawBase/latest/manifest.json.sig"
            )
            var fetched: Pair<ByteArray, ByteArray>? = null
            var lastErr: Exception? = null
            for ((mCandidate, sCandidate) in candidates) {
                try {
                    fetched = Pair(
                        fetcher(mCandidate, repo, MAX_MANIFEST_BYTES),
                        fetcher(sCandidate, repo, MAX_SIG_BYTES)
                    )
                    break
                } catch (e: Exception) {
                    lastErr = e
                }
            }
            fetched ?: throw IOException(
                "Bản phát hành $tagName thiếu metadata xác thực từ updater-metadata (${lastErr?.message ?: "unknown"})."
            )
        }
        val sigText = String(sigBytes, Charsets.UTF_8)

        if (!UpdateVerifier.verifyEd25519Signature(manifestBytes, sigText, publicKeyB64)) {
            throw IOException("Xác thực chữ ký số Ed25519 thất bại! Đã từ chối bản cập nhật.")
        }

        return verifyManifestObject(
            manifestJson = String(manifestBytes, Charsets.UTF_8),
            expectedRepo = repo,
            expectedTag = tagName,
            assetSizes = assetSizes,
            releaseNotesFallback = releaseNotesFallback,
            currentVersionName = currentVersionName,
            currentVersionCode = currentVersionCode
        )
    }

    internal fun verifyManifestObject(
        manifestJson: String,
        expectedRepo: String,
        expectedTag: String,
        assetSizes: Map<String, Long>,
        releaseNotesFallback: String,
        currentVersionName: String,
        currentVersionCode: Int
    ): UpdateCheckResult {
        val m = JSONObject(manifestJson)
        if (m.optInt("schema_version", 0) != 1) {
            throw IOException("Phiên bản manifest không được hỗ trợ.")
        }
        val manifestRepo = m.optString("repo", "").trim()
        if (!manifestRepo.equals(expectedRepo, ignoreCase = true)) {
            throw IOException("Manifest không khớp với repository chính thức.")
        }
        val manifestTag = m.optString("tag", "").trim()
        if (manifestTag != expectedTag) {
            throw IOException("Tag phiên bản trong manifest không khớp với Release.")
        }
        val manifestVersion = m.optString("version", "").trim()
        val and = m.optJSONObject("android")
            ?: throw IOException("Bản phát hành chưa có gói cập nhật cho Android.")

        val filename = and.optString("filename", "KotoJP-android.apk")
        val versionCode = and.optInt("version_code", 0)
        val sizeBytes = and.optLong("size", 0L)
        val sha256 = and.optString("sha256", "").trim().lowercase()
        val dlUrl = and.optString("download_url", "").trim()

        if (sizeBytes <= 0L || sha256.length != 64 || !sha256.all { it in '0'..'9' || it in 'a'..'f' }) {
            throw IOException("Thông tin SHA-256 hoặc kích thước trong manifest không hợp lệ.")
        }
        if (!UpdateVerifier.isAllowedHttpsUrl(dlUrl, expectedRepo)) {
            throw IOException("Liên kết tải APK không thuộc máy chủ GitHub hợp lệ.")
        }
        val actualAssetSize = assetSizes[filename]
            ?: throw IOException("Không tìm thấy tệp $filename trên GitHub Release.")
        if (actualAssetSize != sizeBytes) {
            throw IOException("Kích thước tệp trên GitHub không khớp với manifest đã ký.")
        }

        if (!UpdateVerifier.isValidUpgrade(manifestVersion, versionCode, currentVersionName, currentVersionCode)) {
            return UpdateCheckResult.UpToDate(currentVersionName)
        }

        val notes = m.optString("release_notes", "").trim().ifBlank { releaseNotesFallback }
        return UpdateCheckResult.Available(
            VerifiedAndroidUpdate(
                versionName = manifestVersion,
                versionCode = versionCode,
                tagName = manifestTag,
                filename = filename,
                sizeBytes = sizeBytes,
                sha256Hex = sha256,
                downloadUrl = dlUrl,
                releaseNotes = notes
            )
        )
    }

    private fun openAllowlistedHttpsGet(
        startUrl: String,
        repo: String,
        connectTimeoutMs: Int,
        readTimeoutMs: Int,
        userAgent: String
    ): HttpURLConnection {
        var currentUrl = startUrl
        var redirects = 0
        while (true) {
            if (!UpdateVerifier.isAllowedHttpsUrl(currentUrl, repo)) {
                throw IOException("Từ chối chuyển hướng tới địa chỉ không an toàn.")
            }
            val urlObj = URL(currentUrl)
            val conn = (urlObj.openConnection() as HttpURLConnection).apply {
                instanceFollowRedirects = false
                requestMethod = "GET"
                connectTimeout = connectTimeoutMs
                readTimeout = readTimeoutMs
                setRequestProperty("User-Agent", userAgent)
            }
            val code = conn.responseCode
            if (code in listOf(301, 302, 303, 307, 308)) {
                val loc = conn.getHeaderField("Location")
                conn.disconnect()
                if (loc.isNullOrBlank() || redirects >= 5) {
                    throw IOException("Chuyển hướng tải từ GitHub không hợp lệ (HTTP $code).")
                }
                currentUrl = URL(urlObj, loc).toString()
                redirects++
                continue
            }
            if (code !in 200..299) {
                conn.disconnect()
                throw IOException("Không tải được dữ liệu từ GitHub (HTTP $code).")
            }
            return conn
        }
    }

    private fun readBytesBounded(input: java.io.InputStream, maxBytes: Int): ByteArray {
        val baos = java.io.ByteArrayOutputStream()
        val buf = ByteArray(8 * 1024)
        var total = 0
        input.use { stream ->
            while (true) {
                val n = stream.read(buf)
                if (n <= 0) break
                total += n
                if (total > maxBytes) {
                    throw IOException("Dữ liệu tải về vượt quá giới hạn an toàn cho phép.")
                }
                baos.write(buf, 0, n)
            }
        }
        return baos.toByteArray()
    }

    private fun downloadSmallHttpsAsset(url: String, repo: String, maxBytes: Int): ByteArray {
        val conn = openAllowlistedHttpsGet(
            startUrl = url,
            repo = repo,
            connectTimeoutMs = 12_000,
            readTimeoutMs = 20_000,
            userAgent = "KotoJP-Android/${BuildConfig.VERSION_NAME}"
        )
        try {
            val contentLen = conn.contentLengthLong
            if (contentLen > maxBytes) {
                throw IOException("Tệp xác thực vượt quá kích thước cho phép.")
            }
            return readBytesBounded(conn.inputStream, maxBytes)
        } finally {
            conn.disconnect()
        }
    }

    fun downloadAndVerifyApk(
        context: Context,
        update: VerifiedAndroidUpdate,
        repo: String = BuildConfig.GITHUB_REPO,
        onProgress: (Long, Long) -> Unit,
        onStage: (String) -> Unit,
        isCancelled: () -> Boolean = { false }
    ): File {
        val updateDir = File(context.cacheDir, "updates").apply { mkdirs() }
        updateDir.listFiles()?.forEach { it.delete() }

        val requiredBytes = (update.sizeBytes * 2.5).toLong().coerceAtLeast(MIN_FREE_BYTES)
        val freeBytes = StatFs(updateDir.path).availableBytes
        if (freeBytes < requiredBytes) {
            val needMb = requiredBytes / (1024 * 1024)
            val availMb = freeBytes / (1024 * 1024)
            throw IOException("Bộ nhớ trống không đủ (cần $needMb MB, còn $availMb MB).")
        }

        val partFile = File(updateDir, "KotoJP-update.apk.part")
        val finalFile = File(updateDir, "KotoJP-update.apk")

        val conn = openAllowlistedHttpsGet(
            startUrl = update.downloadUrl,
            repo = repo,
            connectTimeoutMs = 15_000,
            readTimeoutMs = 90_000,
            userAgent = "KotoJP-Android/${BuildConfig.VERSION_NAME}"
        )

        try {
            var totalRead = 0L
            var lastReported = 0L
            val buf = ByteArray(16 * 1024)

            conn.inputStream.use { input ->
                FileOutputStream(partFile).use { output ->
                    while (true) {
                        if (isCancelled()) throw kotlinx.coroutines.CancellationException("Download cancelled")
                        val read = input.read(buf)
                        if (read == -1) break
                        totalRead += read
                        if (totalRead > update.sizeBytes) {
                            throw IOException("Kích thước APK tải về vượt quá manifest đã ký.")
                        }
                        output.write(buf, 0, read)
                        if (totalRead - lastReported >= 64 * 1024 || totalRead == update.sizeBytes) {
                            lastReported = totalRead
                            onProgress(totalRead, update.sizeBytes)
                        }
                    }
                    output.flush()
                }
            }
            onProgress(totalRead, update.sizeBytes)

            if (totalRead != update.sizeBytes) {
                throw IOException("Tải thiếu dữ liệu ($totalRead / ${update.sizeBytes} bytes).")
            }

            onStage("Đang xác thực SHA-256 & chữ ký APK...")
            val actualSha = UpdateVerifier.sha256Hex(partFile)
            if (!actualSha.equals(update.sha256Hex, ignoreCase = true)) {
                throw IOException("Mã kiểm tra SHA-256 không khớp! Đã hủy cài đặt.")
            }

            ApkInstaller.verifyDownloadedApk(context, partFile, update.versionCode).getOrThrow()

            if (finalFile.exists()) finalFile.delete()
            if (!partFile.renameTo(finalFile)) {
                partFile.copyTo(finalFile, overwrite = true)
                partFile.delete()
            }
            return finalFile
        } catch (t: Throwable) {
            partFile.delete()
            finalFile.delete()
            throw t
        } finally {
            conn.disconnect()
        }
    }
}
