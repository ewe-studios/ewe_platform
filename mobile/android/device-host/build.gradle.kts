plugins {
    alias(libs.plugins.jvm)
    application
}

java {
    targetCompatibility = JavaVersion.VERSION_17
    sourceCompatibility = JavaVersion.VERSION_17
}
kotlin {
    compilerOptions.jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
}

application {
    mainClass = "ewe.android.host.MainKt"
}

dependencies {
    implementation("dev.mobile:dadb:2.0.0")
    implementation("com.squareup.okio:okio:3.18.1")
    implementation(libs.json)
}

tasks.register<Jar>("standaloneJar") {
    archiveClassifier.set("standalone")
    manifest.attributes["Main-Class"] = application.mainClass.get()
    duplicatesStrategy = DuplicatesStrategy.EXCLUDE
    from(sourceSets.main.get().output)
    dependsOn(configurations.runtimeClasspath)
    from({ configurations.runtimeClasspath.get().map { if (it.isDirectory) it else zipTree(it) } })
    exclude("META-INF/*.SF", "META-INF/*.RSA", "META-INF/*.DSA")
}
