plugins {
    alias(libs.plugins.android.application)
}

android {
    namespace = "app.streamphone"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "app.streamphone"
        // Android 8: the oldest phones the dashboard itself supports.
        minSdk = 26
        targetSdk = 37
        versionCode = 10501
        versionName = "1.5.1"
        // Where the app asks for new versions; `-PupdateApi=…` points a test
        // build at a stand-in.
        val updateApi = (project.findProperty("updateApi") as String?)
            ?: "https://api.github.com/repos/opdev-271/StreamPhone/releases?per_page=20"
        buildConfigField("String", "UPDATE_API", "\"$updateApi\"")
    }

    buildFeatures {
        buildConfig = true
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            // Signed with the local debug key until the project has a release key;
            // see README ("Signing"). Unlike a debug build it is not debuggable.
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

dependencies {
    // The QR scanner for pairing over Wi-Fi.
    implementation(libs.zxing.embedded)
    // The scanner asks for the camera permission through AndroidX, which it
    // does not bring along itself; without it the app closes when scanning.
    implementation(libs.androidx.core)
}
