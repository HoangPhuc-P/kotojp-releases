package vn.kotojp.app.update

import net.i2p.crypto.eddsa.EdDSAEngine
import net.i2p.crypto.eddsa.EdDSAPublicKey
import net.i2p.crypto.eddsa.spec.EdDSANamedCurveTable
import net.i2p.crypto.eddsa.spec.EdDSAPublicKeySpec
import java.io.File
import java.net.URL
import java.security.MessageDigest
import java.util.Base64

object UpdateVerifier {
    private val ALLOWED_HOSTS = setOf(
        "api.github.com",
        "github.com",
        "raw.githubusercontent.com",
        "objects.githubusercontent.com",
        "release-assets.githubusercontent.com"
    )

    fun isAllowedHttpsUrl(urlStr: String, repo: String): Boolean {
        return try {
            val url = URL(urlStr.trim())
            if (!url.protocol.equals("https", ignoreCase = true)) return false
            if (!url.userInfo.isNullOrEmpty()) return false
            if (url.port != -1 && url.port != 443) return false
            val host = url.host.lowercase()
            if (host !in ALLOWED_HOSTS) return false
            val lowerPath = url.path.lowercase()
            if (lowerPath.contains("..") || lowerPath.contains("%2e%2e")) return false
            val normalizedRepo = repo.trim().lowercase()
            when (host) {
                "api.github.com" -> if (!lowerPath.startsWith("/repos/$normalizedRepo/")) return false
                "github.com" -> if (!lowerPath.startsWith("/$normalizedRepo/releases/download/")) return false
                "raw.githubusercontent.com" -> if (!lowerPath.startsWith("/$normalizedRepo/updater-metadata/")) return false
            }
            true
        } catch (_: Exception) {
            false
        }
    }

    fun verifyEd25519Signature(
        messageBytes: ByteArray,
        signatureB64: String,
        publicKeyB64: String
    ): Boolean {
        return try {
            val pubBytes = Base64.getDecoder().decode(publicKeyB64.trim())
            val sigBytes = Base64.getDecoder().decode(signatureB64.trim())
            if (pubBytes.size != 32 || sigBytes.size != 64) return false

            val spec = EdDSANamedCurveTable.getByName(EdDSANamedCurveTable.ED_25519)
                ?: return false
            val pubKey = EdDSAPublicKey(EdDSAPublicKeySpec(pubBytes, spec))
            val verifier = EdDSAEngine(MessageDigest.getInstance(spec.hashAlgorithm))
            verifier.initVerify(pubKey)
            verifier.update(messageBytes)
            verifier.verify(sigBytes)
        } catch (_: Exception) {
            false
        }
    }

    fun sha256Hex(file: File): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val buf = ByteArray(16 * 1024)
        file.inputStream().use { input ->
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                digest.update(buf, 0, n)
            }
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    fun compareSemver(a: String, b: String): Int {
        val pa = parseSemverTriple(a) ?: return 0
        val pb = parseSemverTriple(b) ?: return 0
        for (i in 0..2) {
            if (pa[i] != pb[i]) return pa[i].compareTo(pb[i])
        }
        return 0
    }

    fun parseSemverTriple(raw: String): IntArray? {
        val clean = raw.trim().removePrefix("v").removePrefix("V")
        val parts = clean.split('.')
        if (parts.size != 3) return null
        val nums = IntArray(3)
        for (i in 0..2) {
            val n = parts[i].toIntOrNull() ?: return null
            if (n < 0) return null
            nums[i] = n
        }
        return nums
    }

    /**
     * Strict monotonic Android upgrade check aligned with ApkInstaller.verifyDownloadedApk:
     * requires BOTH strictly greater versionCode AND non-decreasing semver.
     */
    fun isValidUpgrade(
        remoteVersion: String,
        remoteVersionCode: Int,
        currentVersion: String,
        currentVersionCode: Int
    ): Boolean {
        if (parseSemverTriple(remoteVersion) == null) return false
        if (remoteVersionCode <= currentVersionCode) return false
        return compareSemver(remoteVersion, currentVersion) >= 0
    }
}
