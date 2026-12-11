plugins {
    alias(libs.plugins.android.application)
}

android {
    namespace = "ewe.android.host.fixture"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    defaultConfig {
        applicationId = "ewe.android.host.fixture"
        minSdk = 26
        targetSdk = 36
    }
}
