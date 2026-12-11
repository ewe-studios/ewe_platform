pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "FrameHost"
includeBuild("../../../../mobile/android") {
    dependencySubstitution {
        substitute(module("ewe.fixture:ui")).using(project(":ui"))
    }
}
