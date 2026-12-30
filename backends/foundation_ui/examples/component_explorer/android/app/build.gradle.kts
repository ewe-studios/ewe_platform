import com.android.build.api.variant.ApplicationAndroidComponentsExtension
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.file.FileSystemOperations
import org.gradle.api.file.RegularFileProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFile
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
    namespace = "io.ewe.examples.componentexplorer"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    val releaseStore = providers.environmentVariable("EWE_ANDROID_KEYSTORE")
    if (releaseStore.isPresent) {
        val releaseKey = signingConfigs.create("applicationRelease") {
            storeFile = rootProject.file(releaseStore.get())
            storePassword = providers.environmentVariable("EWE_ANDROID_STORE_PASSWORD").get()
            keyAlias = providers.environmentVariable("EWE_ANDROID_KEY_ALIAS").get()
            keyPassword = providers.environmentVariable("EWE_ANDROID_KEY_PASSWORD").get()
        }
        buildTypes.getByName("release").signingConfig = releaseKey
    }
    defaultConfig {
        applicationId = "io.ewe.examples.componentexplorer"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.2"
        ndk { abiFilters += setOf("arm64-v8a", "x86_64") }
    }
    buildFeatures { compose = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    implementation("${providers.gradleProperty("eweGroup").get()}:ewe-ui:${providers.gradleProperty("eweVersion").get()}")
    implementation("androidx.activity:activity-compose:1.13.0")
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
    @get:Input @get:Optional abstract val preparedLaunch: Property<String>
    @get:OutputDirectory abstract val launchRes: DirectoryProperty
    @get:InputFile abstract val themeManifest: RegularFileProperty
    @get:Internal abstract val explorerMediaDirectory: DirectoryProperty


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
                environment("EWE_LAUNCH_DEST", inputs.resolve("launch"))
                environment("EWE_RESOURCE_DEST", System.getenv("EWE_RESOURCE_DEST") ?: inputs.resolve("stage"))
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
        val launch = preparedLaunch.orNull?.let { File(it) } ?: inputs.resolve("launch")
        val res = launch.resolve("res")
        check(res.isDirectory) { "Missing launch resources at $res" }
        files.sync { from(res); into(launchRes.get().asFile) }
        themeManifest.get().asFile.copyTo(assets.file("native-theme.json").get().asFile, overwrite = true)
        val mediaSource = explorerMediaDirectory.get().asFile
        if (mediaSource.isDirectory) {
            files.sync {
                from(mediaSource)
                include("*.png", "*.jpg", "*.jpeg", "*.webp")
                into(assets.dir("explorer-media").get().asFile)
            }
        }
    }
}

extensions.getByType<ApplicationAndroidComponentsExtension>().onVariants { variant ->
    val task = tasks.register<StageAppResources>("stage${variant.name.replaceFirstChar { it.uppercaseChar() }}Resources") {
        cargoProfile.set(providers.gradleProperty("eweResourceCargoProfile")
            .orElse(providers.environmentVariable("EWE_RESOURCE_CARGO_PROFILE"))
            .orElse(if (variant.buildType == "release") "release" else "dev"))
        preparedResources.set(providers.environmentVariable("EWE_PREPARED_RESOURCE_DIRECTORY"))
        preparedLaunch.set(providers.environmentVariable("EWE_PREPARED_LAUNCH_DIRECTORY"))

        packageDirectory.set(layout.projectDirectory.dir("../../application"))
        producerDirectory.set(layout.buildDirectory.dir("resource-producer/${variant.name}"))
        assets.set(layout.buildDirectory.dir("generated/ewe-assets/${variant.name}"))
        launchRes.set(layout.buildDirectory.dir("generated/ewe-launch/${variant.name}/res"))
        themeManifest.set(layout.projectDirectory.file("../../../../src/stories/explorer/native-theme.json"))
        explorerMediaDirectory.set(layout.projectDirectory.dir("../../../../assets/explorer-media"))
        // Cargo tracks the manifest, directories and generated inputs.
        outputs.upToDateWhen { false }
    }
    variant.sources.assets?.addGeneratedSourceDirectory(task, StageAppResources::assets)
    variant.sources.res?.addGeneratedSourceDirectory(task, StageAppResources::launchRes)

}
