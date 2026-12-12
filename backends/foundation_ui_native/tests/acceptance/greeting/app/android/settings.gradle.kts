pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "GreetingHost"
includeBuild("../../../../mobile/android") {
    dependencySubstitution {
        substitute(module("ewe.fixture:ui")).using(project(":ui"))
    }
}
