pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "ewe-ui-android"
include(":core", ":binding", ":ui", ":device-host", ":device-host-fixture")
project(":device-host-fixture").projectDir = file("device-host/fixture")
