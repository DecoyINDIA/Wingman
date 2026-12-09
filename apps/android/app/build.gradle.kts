import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import groovy.json.JsonOutput
import org.gradle.api.artifacts.component.ModuleComponentIdentifier
import org.gradle.api.artifacts.result.ResolvedArtifactResult
import org.gradle.api.artifacts.result.ResolvedDependencyResult
import org.gradle.maven.MavenModule
import org.gradle.maven.MavenPomArtifact
import java.security.MessageDigest
import javax.xml.parsers.DocumentBuilderFactory

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val suppliedVersionName = providers.environmentVariable("WINGMAN_VERSION_NAME").orNull
val suppliedVersionCode = providers.environmentVariable("WINGMAN_VERSION_CODE").orNull
require((suppliedVersionName == null) == (suppliedVersionCode == null)) {
    "WINGMAN_VERSION_NAME and WINGMAN_VERSION_CODE must be provided together."
}
val releaseChannel = providers.environmentVariable("WINGMAN_RELEASE_CHANNEL").orNull ?: "stable"
val versionNamePattern = when (releaseChannel) {
    "stable" -> Regex("(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)")
    "closed-track" -> Regex("(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)-closed\\.[1-9][0-9]*")
    else -> error("WINGMAN_RELEASE_CHANNEL must be stable or closed-track.")
}
require(releaseChannel == "stable" || suppliedVersionName != null) {
    "The closed-track channel requires WINGMAN_VERSION_NAME and WINGMAN_VERSION_CODE."
}
val releaseVersionName = suppliedVersionName?.also {
    require(it.matches(versionNamePattern)) {
        "WINGMAN_VERSION_NAME must be a " + (if (releaseChannel == "stable") "stable semantic version, such as 1.2.3."
            else "closed-track version, such as 1.2.3-closed.4.")
    }
    require(releaseChannel == "stable" || it.endsWith("-closed." + suppliedVersionCode)) {
        "The closed-track version name must end with its version code."
    }
} ?: "0.1.0-dev.1"
val releaseVersionCode = suppliedVersionCode?.let {
    require(it.matches(Regex("[1-9][0-9]*"))) { "WINGMAN_VERSION_CODE must be a positive integer." }
    it.toIntOrNull()?.also { code ->
        require(code in 1..2_100_000_000) { "WINGMAN_VERSION_CODE exceeds the Android release limit." }
    } ?: error("WINGMAN_VERSION_CODE exceeds the Android release limit.")
} ?: 1

android {
    namespace = "io.wingman.app"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = "io.wingman.app"
        minSdk = 26
        targetSdk = 36
        versionCode = releaseVersionCode
        versionName = releaseVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        providers.gradleProperty("wingman.testLocale").orNull?.let {
            testInstrumentationRunnerArguments["wingmanLocale"] = it
        }
        providers.gradleProperty("wingman.testFontScale").orNull?.let {
            testInstrumentationRunnerArguments["wingmanFontScale"] = it
        }
        providers.gradleProperty("wingman.testLowRamMb").orNull?.let {
            testInstrumentationRunnerArguments["wingmanLowRamMb"] = it
        }
        providers.gradleProperty("wingman.testSmallestWidthDp").orNull?.let {
            testInstrumentationRunnerArguments["wingmanSmallestWidthDp"] = it
        }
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
    sourceSets.getByName("androidTest").assets.srcDir(layout.buildDirectory.dir("generated/androidTestFixtures"))
    buildFeatures { compose = true; buildConfig = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    androidResources {
        // AAB source-pool identifiers depend on host resource-directory enumeration.
        // Keep resource definitions; omit this optional protobuf source metadata.
        additionalParameters += "--exclude-sources"
    }
    packaging {
        jniLibs { useLegacyPackaging = false; keepDebugSymbols += "**/libwingman_ffi.so" }
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
    lint { abortOnError = true; checkReleaseBuilds = true }
    testOptions {
        animationsDisabled = true
        managedDevices {
            localDevices {
                create("api26") {
                    device = "Pixel 2"
                    apiLevel = 26
                    systemImageSource = "google"
                }
                create("api30") {
                    device = "Pixel 2"
                    apiLevel = 30
                    systemImageSource = "google"
                }
                create("api34") {
                    device = "Pixel 6"
                    apiLevel = 34
                    systemImageSource = "google"
                }
                create("api36") {
                    device = "Pixel 6"
                    apiLevel = 36
                    systemImageSource = "google"
                }
                create("lowRam320dpHiApi30") {
                    // 2 GB low-RAM / 320 dp / Hindi locale (hi-IN) / 200% font scale profile (D28, M13).
                    // CI pairs this 320 dp hardware class with -memory 2048, wm size/density, hi-IN, and 2.0 font_scale.
                    device = "Small Phone"
                    apiLevel = 30
                    systemImageSource = "google"
                }
            }
            groups {
                create("ciMatrix") {
                    targetDevices.add(localDevices.getByName("api26"))
                    targetDevices.add(localDevices.getByName("api30"))
                    targetDevices.add(localDevices.getByName("api34"))
                    targetDevices.add(localDevices.getByName("api36"))
                    targetDevices.add(localDevices.getByName("lowRam320dpHiApi30"))
                }
            }
        }
    }
}
kotlin { compilerOptions { jvmTarget.set(JvmTarget.JVM_17) } }

val generateAndroidTestFixtures by tasks.registering(Exec::class) {
    group = "verification"
    description = "Create a closed, synthetic SQLite fixture from the canonical v1 migration."
    val repository = rootProject.projectDir.resolve("../..")
    val fixtureDirectory = layout.buildDirectory.dir("generated/androidTestFixtures")
    workingDir(repository)
    inputs.files(repository.resolve("scripts/generate-android-test-fixtures.py"),
        repository.resolve("crates/wingman-core/migrations/001.sql"))
    outputs.dir(fixtureDirectory)
    commandLine("python3", "scripts/generate-android-test-fixtures.py", "--output", fixtureDirectory.get().asFile.absolutePath)
}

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
    if (name.startsWith("merge") && name.endsWith("AndroidTestAssets") ||
        name.startsWith("lintAnalyze") && name.endsWith("AndroidTest") ||
        name.startsWith("generate") && name.endsWith("AndroidTestLintModel")) {
        dependsOn(generateAndroidTestFixtures)
    }
    if (name.startsWith("merge") && name.endsWith("NativeLibs") ||
        name in setOf("packageDebug", "packageRelease", "packageDebugAndroidTest", "bundleDebug", "bundleRelease")) {
        dependsOn(verifyNative)
    }
}

tasks.register("runtimeDependencyInventory") {
    group = "verification"
    description = "Record resolved Android runtime dependencies, file hashes and declared POM licenses."
    doLast {
        val runtime = configurations.getByName("releaseRuntimeClasspath")
        val components = runtime.incoming.resolutionResult.allComponents
            .filter { it.id is ModuleComponentIdentifier }
            .sortedBy { it.id.displayName }
        val identities = components.map { it.id as ModuleComponentIdentifier }
        val artifacts = runtime.incoming.artifacts.artifacts.groupBy { it.id.componentIdentifier }
        val poms = dependencies.createArtifactResolutionQuery()
            .forComponents(identities)
            .withArtifacts(MavenModule::class.java, MavenPomArtifact::class.java)
            .execute().resolvedComponents.associate { result ->
                result.id to result.getArtifacts(MavenPomArtifact::class.java)
                    .filterIsInstance<ResolvedArtifactResult>().firstOrNull()?.file
            }
        fun sha256(file: File): String {
            val digest = MessageDigest.getInstance("SHA-256")
            file.inputStream().use { stream ->
                val buffer = ByteArray(64 * 1024)
                while (true) {
                    val count = stream.read(buffer)
                    if (count < 0) break
                    digest.update(buffer, 0, count)
                }
            }
            return digest.digest().joinToString("") { "%02x".format(it) }
        }
        fun purl(id: ModuleComponentIdentifier) = "pkg:maven/${id.group}/${id.module}@${id.version}"
        fun licenses(file: File?): List<Map<String, String>> {
            if (file == null) return emptyList()
            val factory = DocumentBuilderFactory.newInstance().apply {
                setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
                setFeature("http://xml.org/sax/features/external-general-entities", false)
                setFeature("http://xml.org/sax/features/external-parameter-entities", false)
                isXIncludeAware = false
                isExpandEntityReferences = false
            }
            val nodes = factory.newDocumentBuilder().parse(file).getElementsByTagName("license")
            return (0 until nodes.length).mapNotNull { index ->
                val node = nodes.item(index) as? org.w3c.dom.Element ?: return@mapNotNull null
                val name = node.getElementsByTagName("name").item(0)?.textContent?.trim()
                    ?.takeIf { it.isNotEmpty() } ?: return@mapNotNull null
                buildMap {
                    put("name", name)
                    node.getElementsByTagName("url").item(0)?.textContent?.trim()
                        ?.takeIf { it.isNotEmpty() }?.let { put("url", it) }
                }
            }
        }
        fun licenseEvidence(file: File?): Triple<List<Map<String, String>>, File?, Boolean> {
            var current = file
            for (depth in 0..4) {
                val direct = licenses(current)
                if (direct.isNotEmpty() || current == null || depth == 4) return Triple(direct, current, depth > 0)
                val factory = DocumentBuilderFactory.newInstance().apply {
                    setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
                    setFeature("http://xml.org/sax/features/external-general-entities", false)
                    setFeature("http://xml.org/sax/features/external-parameter-entities", false)
                    isXIncludeAware = false
                    isExpandEntityReferences = false
                }
                val parent = factory.newDocumentBuilder().parse(current).getElementsByTagName("parent").item(0)
                    as? org.w3c.dom.Element ?: return Triple(emptyList(), current, depth > 0)
                val group = parent.getElementsByTagName("groupId").item(0)?.textContent?.trim()
                    ?: return Triple(emptyList(), current, depth > 0)
                val module = parent.getElementsByTagName("artifactId").item(0)?.textContent?.trim()
                    ?: return Triple(emptyList(), current, depth > 0)
                val version = parent.getElementsByTagName("version").item(0)?.textContent?.trim()
                    ?: return Triple(emptyList(), current, depth > 0)
                if (listOf(group, module, version).any { it.contains('$') }) return Triple(emptyList(), current, depth > 0)
                current = dependencies.createArtifactResolutionQuery().forModule(group, module, version)
                    .withArtifacts(MavenModule::class.java, MavenPomArtifact::class.java)
                    .execute().resolvedComponents.flatMap { it.getArtifacts(MavenPomArtifact::class.java) }
                    .filterIsInstance<ResolvedArtifactResult>().firstOrNull()?.file
            }
            return Triple(emptyList(), current, true)
        }
        val licenseEvidenceById = identities.associateWith { licenseEvidence(poms[it]) }
        val records = identities.map { id ->
            val pom = poms[id]
            val evidence = licenseEvidenceById.getValue(id)
            val declarations = evidence.first
            mapOf(
                "coordinate" to "${id.group}:${id.module}:${id.version}",
                "purl" to purl(id),
                "artifacts" to artifacts[id].orEmpty().sortedBy { it.file.name }.map {
                    mapOf("file" to it.file.name, "sha256" to sha256(it.file), "bytes" to it.file.length())
                },
                "pom_sha256" to pom?.let(::sha256),
                "license_source_pom_sha256" to evidence.second?.let(::sha256),
                "license_source_pom" to evidence.second?.name,
                "licenses" to declarations,
                "license_status" to if (declarations.isEmpty()) "unresolved" else
                    if (evidence.third) "declared_in_parent_pom" else "declared_in_pom"
            )
        }
        val directory = layout.buildDirectory.dir("reports/dependencies").get().asFile.apply { mkdirs() }
        fun writeJson(name: String, content: Any) = directory.resolve(name)
            .writeText(JsonOutput.prettyPrint(JsonOutput.toJson(content)) + "\n")
        writeJson("android-runtime-dependencies.json", mapOf(
            "schema_version" to 1, "variant" to "release", "components" to records,
            "scope" to "Resolved Maven release runtime graph only; Rust has a separate SBOM.",
            "license_review" to "POM declarations are evidence, not legal approval. Unresolved licenses require review."
        ))
        val applicationRef = "pkg:generic/wingman-android@$releaseVersionName"
        writeJson("android-runtime-sbom.cdx.json", mapOf(
            "bomFormat" to "CycloneDX", "specVersion" to "1.5", "version" to 1,
            "metadata" to mapOf("component" to mapOf(
                "type" to "application", "bom-ref" to applicationRef,
                "name" to "Wingman Android", "version" to releaseVersionName
            )),
            "components" to identities.zip(records).map { (id, record) ->
                mapOf(
                    "type" to "library", "bom-ref" to purl(id), "group" to id.group,
                    "name" to id.module, "version" to id.version, "purl" to purl(id),
                    "licenses" to licenseEvidenceById.getValue(id).first.map { mapOf("license" to it) },
                    "properties" to listOf(
                        mapOf("name" to "wingman:artifact-evidence", "value" to JsonOutput.toJson(record["artifacts"])),
                        mapOf("name" to "wingman:license-status", "value" to record["license_status"])
                    )
                )
            },
            "dependencies" to (components.map { component ->
                mapOf("ref" to purl(component.id as ModuleComponentIdentifier),
                    "dependsOn" to component.dependencies.filterIsInstance<ResolvedDependencyResult>()
                        .mapNotNull { (it.selected.id as? ModuleComponentIdentifier)?.let(::purl) }.distinct().sorted())
            } + mapOf("ref" to applicationRef,
                "dependsOn" to runtime.incoming.resolutionResult.root.dependencies
                    .filterIsInstance<ResolvedDependencyResult>()
                    .mapNotNull { (it.selected.id as? ModuleComponentIdentifier)?.let(::purl) }.distinct().sorted()))
        ))
        directory.resolve("ANDROID_THIRD_PARTY_NOTICES.txt").writeText(buildString {
            appendLine("Wingman Android — resolved runtime dependency notices")
            appendLine("Maven POM declarations; verify unresolved entries before a production release.")
            appendLine("Rust/native dependencies are recorded separately. Full license texts remain required where applicable.")
            records.forEach { record ->
                appendLine(); appendLine(record["coordinate"])
                @Suppress("UNCHECKED_CAST") val declarations = record["licenses"] as List<Map<String, String>>
                if (declarations.isEmpty()) appendLine("License: UNRESOLVED")
                declarations.forEach { appendLine("License: ${it["name"]} ${it["url"].orEmpty()}") }
            }
        })
        logger.lifecycle("Recorded ${records.size} Android runtime components in ${directory.absolutePath}")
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
    // Compose1.9.4 already supplies this exact version at test runtime. Expose its
    // public dialog-root selection API for the pre-28 screenshot fallback.
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
    debugImplementation("androidx.compose.ui:ui-tooling")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
