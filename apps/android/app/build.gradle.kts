import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "io.wingman.app"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = "io.wingman.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0-dev.1"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk { abiFilters += setOf("arm64-v8a", "x86_64") }
    }
    signingConfigs {
        val store = providers.environmentVariable("WINGMAN_ANDROID_KEYSTORE").orNull
        if (!store.isNullOrBlank()) {
            create("production") {
                storeFile = file(store)
                storePassword = providers.environmentVariable("WINGMAN_ANDROID_STORE_PASSWORD").get()
                keyAlias = providers.environmentVariable("WINGMAN_ANDROID_KEY_ALIAS").get()
                keyPassword = providers.environmentVariable("WINGMAN_ANDROID_KEY_PASSWORD").get()
            }
        }
    }
    buildTypes {
        debug { applicationIdSuffix = ".dev"; versionNameSuffix = "-debug" }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.findByName("production")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    sourceSets.getByName("main").jniLibs.srcDir(layout.buildDirectory.dir("generated/native/jniLibs"))
    buildFeatures { compose = true; buildConfig = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    packaging {
        jniLibs { useLegacyPackaging = false; keepDebugSymbols += "**/libwingman_ffi.so" }
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
    lint { abortOnError = true; checkReleaseBuilds = true }
    testOptions { animationsDisabled = true }
}
kotlin { compilerOptions { jvmTarget.set(JvmTarget.JVM_17) } }

val buildNative by tasks.registering(Exec::class) {
    group = "build"
    description = "Build the real Rust engine for Android."
    workingDir(rootProject.projectDir.resolve("../.."))
    commandLine("python3", "scripts/build-android-native.py")
    onlyIf { !providers.gradleProperty("skipNativeBuild").map(String::toBoolean).getOrElse(false) }
}
val verifyNative by tasks.registering(Exec::class) {
    group = "verification"
    description = "Reject missing or stale native binaries before packaging."
    workingDir(rootProject.projectDir.resolve("../.."))
    commandLine("python3", "scripts/verify-android-native.py")
    dependsOn(buildNative)
}
tasks.named("preBuild").configure { dependsOn(buildNative) }
tasks.configureEach {
    if (name.startsWith("merge") && name.endsWith("NativeLibs") ||
        name in setOf("packageDebug", "packageRelease", "packageDebugAndroidTest", "bundleDebug", "bundleRelease")) {
        dependsOn(verifyNative)
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2025.10.01")
    implementation(composeBom)
    androidTestImplementation(composeBom)
    implementation("androidx.core:core-ktx:1.17.0")
    implementation("androidx.activity:activity-compose:1.11.0")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-core")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.9.4")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.9.4")
    implementation("androidx.lifecycle:lifecycle-viewmodel-ktx:2.9.4")
    implementation("androidx.work:work-runtime-ktx:2.10.5")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test:rules:1.7.0")
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-tooling")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
