import java.util.Properties

plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "dev.claudehud.phone"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "dev.claudehud.phone"
        // Before 9 the lock with fingerprint or PIN works differently.
        minSdk = 28
        // From 37 on Android asks before an app may reach the home network.
        targetSdk = 36
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    // The key is made once and lies outside the repository: `tools/phone.ps1`. Without it only a build for tries is possible.
    val key = System.getenv("CLAUDE_HUD_KEY")?.let { file(it) }?.takeIf { it.exists() }
    if (key != null) {
        val all = Properties().apply { key.inputStream().use { load(it) } }
        signingConfigs.create("own") {
            storeFile = key.resolveSibling(all.getProperty("file"))
            storePassword = all.getProperty("password")
            keyAlias = all.getProperty("alias")
            keyPassword = all.getProperty("password")
        }
    }
    // Flutter makes nothing for these, so the app could not start there.
    packaging { jniLibs { excludes += listOf("lib/armeabi-v7a/**", "lib/x86/**") } }
    buildTypes {
        release { signingConfig = signingConfigs.getByName(if (key != null) "own" else "debug") }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
