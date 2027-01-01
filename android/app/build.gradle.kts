plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "app.hopdrop"
    compileSdk = 36

    defaultConfig {
        applicationId = "app.hopdrop.in"
        minSdk = 24
        targetSdk = 36
        // Must grow with every release, or Android refuses the update.
        versionCode = 9
        versionName = "0.1.1"
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a") }
    }

    buildFeatures { compose = true }
    // The language can be chosen in the app, so a store has to deliver all of them.
    bundle { language { enableSplit = false } }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.documentfile:documentfile:1.1.0")
    implementation("com.journeyapps:zxing-android-embedded:4.3.0")
}

// The Rust library is built separately, so fail clearly if that was forgotten.
val rustLibraries = listOf("arm64-v8a", "armeabi-v7a").map { file("src/main/jniLibs/$it/libhopdrop.so") }
tasks.named("preBuild") {
    doFirst {
        rustLibraries.forEach { check(it.exists()) { "Run ../build-android.sh first: $it is missing" } }
    }
}
