# ProGuard / R8 rules for KotoJP (Android)

# Keep UniFFI generated bindings and JNA native bridge
-keep class uniffi.nihongo_core.** { *; }
-keepclassmembers class uniffi.nihongo_core.** { *; }

-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-dontwarn com.sun.jna.**

# Keep Glance widget & WorkManager entry points
-keep class com.nihongo.app.widget.** { *; }
-keep class com.nihongo.app.worker.** { *; }

# Keep Ed25519 signature verifier classes
-keep class net.i2p.crypto.eddsa.** { *; }
-dontwarn net.i2p.crypto.eddsa.**
