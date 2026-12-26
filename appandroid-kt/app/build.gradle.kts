import groovy.json.JsonSlurper
import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties().apply {
    if (keystorePropertiesFile.exists()) {
        val clean = keystorePropertiesFile.readText(Charsets.UTF_8).removePrefix("\uFEFF")
        clean.reader().use { load(it) }
    }
}

fun signingProp(propKey: String, envKey: String): String? =
    (keystoreProperties.getProperty(propKey) ?: System.getenv(envKey))?.takeIf { it.isNotBlank() }

val releaseStoreFile = signingProp("storeFile", "ANDROID_KEYSTORE_PATH")
val releaseStorePassword = signingProp("storePassword", "ANDROID_KEYSTORE_PASSWORD")
val releaseKeyAlias = signingProp("keyAlias", "ANDROID_KEY_ALIAS")
val releaseKeyPassword = signingProp("keyPassword", "ANDROID_KEY_PASSWORD")
val hasReleaseSigning = !releaseStoreFile.isNullOrBlank() &&
    rootProject.file(releaseStoreFile).exists() &&
    !releaseStorePassword.isNullOrBlank() &&
    !releaseKeyAlias.isNullOrBlank() &&
    !releaseKeyPassword.isNullOrBlank()

val releaseConfigFile = rootProject.file("../release.config.json")
@Suppress("UNCHECKED_CAST")
val releaseConfig: Map<String, Any> = if (releaseConfigFile.exists()) {
    JsonSlurper().parse(releaseConfigFile) as Map<String, Any>
} else {
    emptyMap()
}

val embeddedGithubRepo = (System.getenv("KOTOJP_GITHUB_REPO")?.takeIf { it.isNotBlank() }
    ?: releaseConfig["github_repo"]?.toString()
    ?: "HoangPhuc-P/kotojp-releases").trim()

val embeddedUpdatePublicKey = (System.getenv("KOTOJP_UPDATE_PUBKEY")?.takeIf { it.isNotBlank() }
    ?: releaseConfig["update_public_key_ed25519"]?.toString()
    ?: "").trim()

android {
    namespace = "vn.kotojp.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "vn.kotojp.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 13
        versionName = "4.0.0"

        buildConfigField("String", "GITHUB_REPO", "\"$embeddedGithubRepo\"")
        buildConfigField("String", "UPDATE_PUBLIC_KEY", "\"$embeddedUpdatePublicKey\"")

        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    signingConfigs {
        if (hasReleaseSigning && releaseStoreFile != null) {
            create("release") {
                storeFile = rootProject.file(releaseStoreFile)
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
                enableV1Signing = true
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            assets.srcDirs("../../data")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.10.01")
    implementation(composeBom)

    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")

    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.material3:material3")

    // WorkManager for SRS daily reminder notifications
    implementation("androidx.work:work-runtime-ktx:2.10.0")
    // Glance for Home Screen Widget
    implementation("androidx.glance:glance-appwidget:1.1.1")

    // Offline CameraX + ZXing QR scanner for LAN 2-way sync (zero Google Play Services)
    val cameraxVersion = "1.4.0"
    implementation("androidx.camera:camera-core:$cameraxVersion")
    implementation("androidx.camera:camera-camera2:$cameraxVersion")
    implementation("androidx.camera:camera-lifecycle:$cameraxVersion")
    implementation("androidx.camera:camera-view:$cameraxVersion")
    implementation("com.google.zxing:core:3.5.3")

    // UniFFI Kotlin runtime dependency (JNA AAR)
    implementation("net.i2p.crypto:eddsa:0.3.0")
    implementation("net.java.dev.jna:jna:5.15.0@aar")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
