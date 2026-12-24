package vn.kotojp.app

import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateCheckResult
import vn.kotojp.app.update.UpdateVerifier
import net.i2p.crypto.eddsa.EdDSAEngine
import net.i2p.crypto.eddsa.EdDSAPrivateKey
import net.i2p.crypto.eddsa.spec.EdDSANamedCurveTable
import net.i2p.crypto.eddsa.spec.EdDSAPrivateKeySpec
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.security.MessageDigest
import java.util.Base64

class UpdateVerifierTest {
    @Test
    fun httpsAllowlist_acceptsGithubAndRejectsUntrusted() {
        val repo = "HoangPhuc-P/kotojp-releases"
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://api.github.com/repos/HoangPhuc-P/kotojp-releases/releases/latest",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.4.0/KotoJP-android.apk",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://objects.githubusercontent.com/github-production-release-asset/123.apk",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/HoangPhuc-P/kotojp-releases/updater-metadata/latest/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/HoangPhuc-P/kotojp-releases/main/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/someone/else/updater-metadata/latest/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "http://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.4.0/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://evil.example.com/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/someone/else/releases/download/v1.0.0/KotoJP-android.apk",
                repo
            )
        )
    }

    @Test
    fun ed25519Signature_acceptsValidAndRejectsTampered() {
        val spec = EdDSANamedCurveTable.getByName(EdDSANamedCurveTable.ED_25519)
        val seed = ByteArray(32) { 7 }
        val privSpec = EdDSAPrivateKeySpec(seed, spec)
        val privKey = EdDSAPrivateKey(privSpec)
        val pubB64 = Base64.getEncoder().encodeToString(privKey.a.toByteArray())

        val payload = "{\"version\":\"2.5.0\"}".toByteArray(Charsets.UTF_8)
        val signer = EdDSAEngine(MessageDigest.getInstance(spec.hashAlgorithm))
        signer.initSign(privKey)
        signer.update(payload)
        val sigB64 = Base64.getEncoder().encodeToString(signer.sign())

        assertTrue(UpdateVerifier.verifyEd25519Signature(payload, sigB64, pubB64))
        assertFalse(
            UpdateVerifier.verifyEd25519Signature(
                "{\"version\":\"2.5.1\"}".toByteArray(Charsets.UTF_8),
                sigB64,
                pubB64
            )
        )
        assertFalse(UpdateVerifier.verifyEd25519Signature(payload, "bad-sig", pubB64))
    }

    @Test
    fun upgradeValidation_enforcesAntiDowngrade() {
        assertTrue(UpdateVerifier.isValidUpgrade("2.4.1", 7, "2.4.0", 6))
        assertTrue(UpdateVerifier.isValidUpgrade("3.0.0", 11, "2.8.0", 10))
        // Android strictly requires versionCode > installedVersionCode (aligned with ApkInstaller)
        assertFalse(UpdateVerifier.isValidUpgrade("2.5.0", 6, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("2.4.0", 6, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("2.3.0", 5, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("invalid", 99, "2.4.0", 6))
    }

    @Test
    fun sha256AndSignedReleaseParsing_workEndToEnd() {
        val tmp = File.createTempFile("kotojp_sha_", ".bin")
        try {
            tmp.writeBytes("hello-kotojp".toByteArray(Charsets.UTF_8))
            val digest = UpdateVerifier.sha256Hex(tmp)
            assertEquals(64, digest.length)
        } finally {
            tmp.delete()
        }

        val spec = EdDSANamedCurveTable.getByName(EdDSANamedCurveTable.ED_25519)
        val seed = ByteArray(32) { 11 }
        val privKey = EdDSAPrivateKey(EdDSAPrivateKeySpec(seed, spec))
        val pubB64 = Base64.getEncoder().encodeToString(privKey.a.toByteArray())

        val manifestJson = """
            {
              "schema_version": 1,
              "app": "KotoJP",
              "repo": "HoangPhuc-P/kotojp-releases",
              "version": "2.5.0",
              "tag": "v2.5.0",
              "release_notes": "Signed update",
              "android": {
                "filename": "KotoJP-android.apk",
                "version_code": 7,
                "size": 123456,
                "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.5.0/KotoJP-android.apk"
              }
            }
        """.trimIndent()
        val manifestBytes = manifestJson.toByteArray(Charsets.UTF_8)
        val signer = EdDSAEngine(MessageDigest.getInstance(spec.hashAlgorithm))
        signer.initSign(privKey)
        signer.update(manifestBytes)
        val sigBytes = Base64.getEncoder().encode(signer.sign())

        val releaseJson = """
            {
              "tag_name": "v2.5.0",
              "body": "Notes",
              "assets": [
                {
                  "name": "manifest.json",
                  "size": ${manifestBytes.size},
                  "browser_download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.5.0/manifest.json"
                },
                {
                  "name": "manifest.json.sig",
                  "size": ${sigBytes.size},
                  "browser_download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.5.0/manifest.json.sig"
                },
                {
                  "name": "KotoJP-android.apk",
                  "size": 123456,
                  "browser_download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.5.0/KotoJP-android.apk"
                }
              ]
            }
        """.trimIndent()

        val result = GithubAppUpdater.parseAndVerifyRelease(
            releaseBody = releaseJson,
            repo = "HoangPhuc-P/kotojp-releases",
            publicKeyB64 = pubB64,
            currentVersionName = "2.4.0",
            currentVersionCode = 6,
            fetcher = { url, _, _ ->
                if (url.endsWith("manifest.json.sig")) sigBytes else manifestBytes
            }
        )
        assertTrue(result is UpdateCheckResult.Available)
        val avail = (result as UpdateCheckResult.Available).update
        assertEquals("2.5.0", avail.versionName)
        assertEquals(7, avail.versionCode)
    }

    @Test
    fun embeddedBuildConfig_hasRepoAndValidPublicKey() {
        assertEquals("HoangPhuc-P/kotojp-releases", BuildConfig.GITHUB_REPO)
        val raw = Base64.getDecoder().decode(BuildConfig.UPDATE_PUBLIC_KEY)
        assertEquals(32, raw.size)
    }

    @Test
    fun signedReleaseParsing_usesUpdaterMetadataBranchWhenManifestAbsentFromAssets() {
        val spec = EdDSANamedCurveTable.getByName(EdDSANamedCurveTable.ED_25519)
        val seed = ByteArray(32) { 19 }
        val privKey = EdDSAPrivateKey(EdDSAPrivateKeySpec(seed, spec))
        val pubB64 = Base64.getEncoder().encodeToString(privKey.a.toByteArray())

        val manifestJson = """
            {
              "schema_version": 1,
              "app": "KotoJP",
              "repo": "HoangPhuc-P/kotojp-releases",
              "version": "2.7.0",
              "tag": "v2.7.0",
              "release_notes": "Clean 2-asset release",
              "android": {
                "filename": "KotoJP-android.apk",
                "version_code": 9,
                "size": 222222,
                "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.7.0/KotoJP-android.apk"
              }
            }
        """.trimIndent()
        val manifestBytes = manifestJson.toByteArray(Charsets.UTF_8)
        val signer = EdDSAEngine(MessageDigest.getInstance(spec.hashAlgorithm))
        signer.initSign(privKey)
        signer.update(manifestBytes)
        val sigBytes = Base64.getEncoder().encode(signer.sign())

        // Public Release assets contain ONLY the APK (no manifest.json or .sig clutter)
        val releaseJson = """
            {
              "tag_name": "v2.7.0",
              "body": "Release notes",
              "assets": [
                {
                  "name": "KotoJP-android.apk",
                  "size": 222222,
                  "browser_download_url": "https://github.com/HoangPhuc-P/kotojp-releases/releases/download/v2.7.0/KotoJP-android.apk"
                }
              ]
            }
        """.trimIndent()

        val requestedUrls = mutableListOf<String>()
        val result = GithubAppUpdater.parseAndVerifyRelease(
            releaseBody = releaseJson,
            repo = "HoangPhuc-P/kotojp-releases",
            publicKeyB64 = pubB64,
            currentVersionName = "2.6.0",
            currentVersionCode = 8,
            fetcher = { url, _, _ ->
                requestedUrls.add(url)
                if (url.endsWith("manifest.json.sig")) sigBytes else manifestBytes
            }
        )
        assertTrue(result is UpdateCheckResult.Available)
        val avail = (result as UpdateCheckResult.Available).update
        assertEquals("2.7.0", avail.versionName)
        assertEquals(9, avail.versionCode)
        assertTrue(requestedUrls.any { it.contains("/updater-metadata/releases/v2.7.0/manifest.json") })
    }
}
