package vn.kotojp.app.update

import android.content.Context
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.Signature
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import java.io.File
import java.security.MessageDigest
import java.util.zip.ZipFile

object ApkInstaller {
    fun cleanupUpdateCache(context: Context) {
        try {
            val dir = File(context.cacheDir, "updates")
            if (dir.exists()) {
                dir.listFiles()?.forEach { it.delete() }
            }
        } catch (_: Exception) {
        }
    }

    fun canInstallPackages(context: Context): Boolean =
        context.packageManager.canRequestPackageInstalls()

    fun buildInstallPermissionIntent(context: Context): Intent =
        Intent(
            Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
            Uri.parse("package:${context.packageName}")
        )

    fun buildInstallApkIntent(context: Context, apkFile: File): Intent {
        val uri = FileProvider.getUriForFile(
            context,
            "${context.packageName}.fileprovider",
            apkFile
        )
        return Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
    }

    fun verifyDownloadedApk(
        context: Context,
        apkFile: File,
        expectedVersionCode: Int
    ): Result<Unit> {
        if (!apkFile.exists() || apkFile.length() < 4) {
            return Result.failure(IllegalStateException("Tệp cập nhật tải về bị lỗi hoặc không tồn tại."))
        }
        val magic = ByteArray(2)
        apkFile.inputStream().use { it.read(magic) }
        if (magic[0] != 0x50.toByte() || magic[1] != 0x4B.toByte()) {
            return Result.failure(IllegalStateException("Tệp tải về không hợp lệ. Vui lòng thử lại."))
        }

        val pm = context.packageManager
        val archiveInfo = getArchiveInfoWithSignatures(pm, apkFile.absolutePath)
            ?: return Result.failure(IllegalStateException("Không thể đọc thông tin bản cập nhật tải về."))

        if (archiveInfo.packageName != context.packageName) {
            return Result.failure(
                IllegalStateException("Bản cập nhật không thuộc ứng dụng KotoJP.")
            )
        }

        val archiveVersionCode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            archiveInfo.longVersionCode
        } else {
            @Suppress("DEPRECATION")
            archiveInfo.versionCode.toLong()
        }

        val installedInfo = getInstalledInfoWithSignatures(pm, context.packageName)
            ?: return Result.failure(IllegalStateException("Không kiểm tra được thông tin ứng dụng hiện tại."))

        val installedVersionCode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            installedInfo.longVersionCode
        } else {
            @Suppress("DEPRECATION")
            installedInfo.versionCode.toLong()
        }

        if (expectedVersionCode > 0 && archiveVersionCode != expectedVersionCode.toLong()) {
            return Result.failure(
                IllegalStateException("Thông tin bản cập nhật không đồng nhất. Vui lòng thử lại sau.")
            )
        }
        if (archiveVersionCode <= installedVersionCode) {
            return Result.failure(
                IllegalStateException("Bạn đang sử dụng phiên bản mới nhất rồi.")
            )
        }

        val archiveSigs = extractCertSha256Set(archiveInfo)
        val installedSigs = extractCertSha256Set(installedInfo)
        if (archiveSigs.isEmpty() || installedSigs.isEmpty() || archiveSigs.intersect(installedSigs).isEmpty()) {
            return Result.failure(
                IllegalStateException(
                    "Bản cập nhật không tương thích với bản đang cài trên máy. Hãy sao lưu tiến độ trước khi cài lại bản chính thức."
                )
            )
        }

        val minSdk = archiveInfo.applicationInfo?.minSdkVersion ?: 26
        if (minSdk > Build.VERSION.SDK_INT) {
            return Result.failure(
                IllegalStateException("Bản cập nhật yêu cầu phiên bản Android mới hơn.")
            )
        }

        if (!hasCompatibleNativeAbi(apkFile)) {
            return Result.failure(
                IllegalStateException("Bản cập nhật chưa tương thích với thiết bị này.")
            )
        }

        return Result.success(Unit)
    }

    private fun hasCompatibleNativeAbi(apkFile: File): Boolean {
        return try {
            ZipFile(apkFile).use { zip ->
                val abis = mutableSetOf<String>()
                val entries = zip.entries()
                while (entries.hasMoreElements()) {
                    val name = entries.nextElement().name
                    if (name.startsWith("lib/") && name.endsWith(".so")) {
                        val parts = name.split('/')
                        if (parts.size >= 3) abis.add(parts[1])
                    }
                }
                if (abis.isEmpty()) true else Build.SUPPORTED_ABIS.any { it in abis }
            }
        } catch (_: Exception) {
            false
        }
    }

    @Suppress("DEPRECATION")
    private fun getArchiveInfoWithSignatures(pm: PackageManager, path: String): PackageInfo? {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            pm.getPackageArchiveInfo(
                path,
                PackageManager.PackageInfoFlags.of(PackageManager.GET_SIGNING_CERTIFICATES.toLong())
            )
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            pm.getPackageArchiveInfo(path, PackageManager.GET_SIGNING_CERTIFICATES)
        } else {
            pm.getPackageArchiveInfo(path, PackageManager.GET_SIGNATURES)
        }
    }

    @Suppress("DEPRECATION")
    private fun getInstalledInfoWithSignatures(pm: PackageManager, pkg: String): PackageInfo? {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            pm.getPackageInfo(
                pkg,
                PackageManager.PackageInfoFlags.of(PackageManager.GET_SIGNING_CERTIFICATES.toLong())
            )
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            pm.getPackageInfo(pkg, PackageManager.GET_SIGNING_CERTIFICATES)
        } else {
            pm.getPackageInfo(pkg, PackageManager.GET_SIGNATURES)
        }
    }

    @Suppress("DEPRECATION")
    private fun extractCertSha256Set(info: PackageInfo): Set<String> {
        val sigs: Array<Signature> = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val signingInfo = info.signingInfo ?: return emptySet()
            if (signingInfo.hasMultipleSigners()) {
                signingInfo.apkContentsSigners ?: emptyArray()
            } else {
                signingInfo.signingCertificateHistory ?: emptyArray()
            }
        } else {
            info.signatures ?: emptyArray()
        }

        val md = MessageDigest.getInstance("SHA-256")
        return sigs.map { sig ->
            md.reset()
            md.digest(sig.toByteArray()).joinToString("") { "%02x".format(it) }
        }.toSet()
    }
}
