pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "GreetingHost"
includeBuild(providers.gradleProperty("eweAndroidLibrary").get()) {
    dependencySubstitution {
        substitute(module("ewe.fixture:ui")).using(project(":ui"))
    }
}
