import com.android.build.api.variant.ApplicationAndroidComponentsExtension
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.Internal
import org.gradle.api.tasks.Optional
import org.gradle.api.tasks.OutputDirectory
import org.gradle.process.ExecOperations
import java.io.File
import javax.inject.Inject

plugins {
    id("com.android.application") version "9.5.1"
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21"
}
android {
    namespace = "{{ APP_ID }}"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
{% if COMPOSED %}    val releaseStore = providers.environmentVariable("EWE_ANDROID_KEYSTORE")
    if (releaseStore.isPresent) {
        val releaseKey = signingConfigs.create("applicationRelease") {
            storeFile = rootProject.file(releaseStore.get())
            storePassword = providers.environmentVariable("EWE_ANDROID_STORE_PASSWORD").get()
            keyAlias = providers.environmentVariable("EWE_ANDROID_KEY_ALIAS").get()
            keyPassword = providers.environmentVariable("EWE_ANDROID_KEY_PASSWORD").get()
        }
        buildTypes.getByName("release").signingConfig = releaseKey
    }
{% endif %}    defaultConfig {
        applicationId = "{{ APP_ID }}"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "{{ VERSION }}"
        ndk { abiFilters += setOf("arm64-v8a", "x86_64") }
    }
{% if COMPOSED and HOST == "on-device" %}    for (type in listOf("debug", "release")) {
        sourceSets[type].kotlin.directories.add("build/generated/ewe-native/$type/kotlin")
        sourceSets[type].jniLibs.directories.add("build/generated/ewe-native/$type/jniLibs")
    }
{% elif HOST == "on-device" %}    sourceSets["main"].kotlin.directories.add("generated/kotlin")
    sourceSets["main"].jniLibs.directories.add("generated/jniLibs")
{% endif %}    buildFeatures { compose = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    implementation("${providers.gradleProperty("eweGroup").get()}:ewe-ui:${providers.gradleProperty("eweVersion").get()}")
{% if HOST == "on-device" %}    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
{% endif %}    implementation("androidx.activity:activity-compose:1.13.0")
}

abstract class StageAppResources @Inject constructor(
    private val commands: ExecOperations,
    private val files: FileSystemOperations
) : DefaultTask() {
    @get:Internal abstract val packageDirectory: DirectoryProperty
    @get:Input abstract val cargoProfile: Property<String>
    @get:Internal abstract val producerDirectory: DirectoryProperty
    @get:Input @get:Optional abstract val preparedResources: Property<String>
    @get:OutputDirectory abstract val assets: DirectoryProperty
{% if COMPOSED %}    @get:Input @get:Optional abstract val preparedLaunch: Property<String>
    @get:OutputDirectory abstract val launchRes: DirectoryProperty
{% endif %}

    @TaskAction
    fun stage() {
        val profile = cargoProfile.get()
        check(profile.matches(Regex("[A-Za-z0-9_-]+"))) { "Invalid Cargo profile $profile" }
        val inputs = producerDirectory.get().asFile.resolve(profile)
        val payload = preparedResources.orNull?.let { File(it) } ?: run {
            check(inputs.isDirectory || inputs.mkdirs()) { "Cannot create $inputs" }
            val receipt = inputs.resolve("payload-path")
            commands.exec {
                workingDir(packageDirectory.get().asFile)
                environment("EWE_RESOURCE_TARGET", "android")
{% if COMPOSED %}                environment("EWE_LAUNCH_DEST", inputs.resolve("launch"))
{% endif %}                environment("EWE_RESOURCE_DEST", System.getenv("EWE_RESOURCE_DEST") ?: inputs.resolve("stage"))
                environment("EWE_RESOURCE_PAYLOAD", System.getenv("EWE_RESOURCE_PAYLOAD") ?: "EweResources")
                environment("EWE_RESOURCE_RECEIPT", receipt)
                commandLine("cargo", "check", "--profile", profile, "--manifest-path", "Cargo.toml", "--no-default-features", "--lib")
            }.assertNormalExitValue()
            File(receipt.readText())
        }
        check(payload.isAbsolute && payload.isDirectory) { "Invalid resource directory $payload" }
        val destination = assets.dir("EweResources").get().asFile
        val sourcePath = payload.canonicalFile.toPath()
        val destinationPath = destination.canonicalFile.toPath()
        if (sourcePath != destinationPath) {
            check(!sourcePath.startsWith(destinationPath) && !destinationPath.startsWith(sourcePath)) {
                "Resource directory $payload overlaps packaging directory $destination"
            }
            files.sync { from(payload); into(destination) }
        }
{% if COMPOSED %}        val launch = preparedLaunch.orNull?.let { File(it) } ?: inputs.resolve("launch")
        val res = launch.resolve("res")
        check(res.isDirectory) { "Missing launch resources at $res" }
        files.sync { from(res); into(launchRes.get().asFile) }
{% endif %}    }
}

extensions.getByType<ApplicationAndroidComponentsExtension>().onVariants { variant ->
    val task = tasks.register<StageAppResources>("stage${variant.name.replaceFirstChar { it.uppercaseChar() }}Resources") {
        cargoProfile.set(providers.gradleProperty("eweResourceCargoProfile")
            .orElse(providers.environmentVariable("EWE_RESOURCE_CARGO_PROFILE"))
            .orElse(if (variant.buildType == "release") "release" else "dev"))
        preparedResources.set(providers.environmentVariable("EWE_PREPARED_RESOURCE_DIRECTORY"))
{% if COMPOSED %}        preparedLaunch.set(providers.environmentVariable("EWE_PREPARED_LAUNCH_DIRECTORY"))
{% endif %}
        packageDirectory.set(layout.projectDirectory.dir("../{{ RESOURCE_PACKAGE }}"))
        producerDirectory.set(layout.buildDirectory.dir("resource-producer/${variant.name}"))
        assets.set(layout.buildDirectory.dir("generated/ewe-assets/${variant.name}"))
{% if COMPOSED %}        launchRes.set(layout.buildDirectory.dir("generated/ewe-launch/${variant.name}/res"))
{% endif %}        // Cargo tracks the manifest, directories and generated inputs.
        outputs.upToDateWhen { false }
    }
    variant.sources.assets?.addGeneratedSourceDirectory(task, StageAppResources::assets)
{% if COMPOSED %}    variant.sources.res?.addGeneratedSourceDirectory(task, StageAppResources::launchRes)
{% endif %}
}

{% if COMPOSED and HOST == "on-device" %}
extensions.getByType<ApplicationAndroidComponentsExtension>().onVariants { variant ->
    val variantName = variant.name.replaceFirstChar { it.uppercaseChar() }
    val native = tasks.register<Exec>("prepare${variantName}Rust") {
        workingDir(rootProject.projectDir.parentFile)
        environment("EWE_ANDROID_BUILD_TYPE_STAGING", "1")
        commandLine(providers.environmentVariable("EWE_UI_BIN").getOrElse("ewe_ui"), "task", "run", "app:prepare", "--target", "android")
        if (variant.buildType == "release") args("--release")
    }
    tasks.matching { it.name == "pre${variantName}Build" }.configureEach { dependsOn(native) }
}
{% endif %}
