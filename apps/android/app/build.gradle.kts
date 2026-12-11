plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val repoRoot = rootDir.parentFile.parentFile

// Release signing comes from CI secrets (see .github/workflows/release.yml).
val keystorePath: String? = System.getenv("ANDROID_KEYSTORE_PATH")

android {
    namespace = "com.nobattery.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.nobattery.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        if (keystorePath != null) {
            create("release") {
                storeFile = file(keystorePath)
                storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            if (keystorePath != null) signingConfig = signingConfigs.getByName("release")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets {
        getByName("test") {
            resources.srcDir(repoRoot.resolve("testdata"))
        }
    }
}

val alarmIds = listOf("siren", "two-tone", "klaxon", "whoop", "pulse", "horn", "beacon", "sweep")
val alarmsDir = repoRoot.resolve("assets/alarms")

val copyAlarms = tasks.register<Copy>("copyAlarms") {
    from(alarmsDir)
    into(layout.buildDirectory.dir("generated/alarms/res/raw"))
    rename { it.replace("-", "_") }
    doFirst {
        alarmIds.forEach { id ->
            val wav = alarmsDir.resolve("$id.wav")
            require(wav.isFile) {
                "Missing alarm WAV ${wav.invariantSeparatorsPath}. Run: cargo run -p nobattery-core --bin render-tones"
            }
        }
    }
}

// Own folder: AGP writes its own outputs under build/generated/res.
android.sourceSets.getByName("main").res.srcDir(layout.buildDirectory.dir("generated/alarms/res"))

tasks.named("preBuild").configure { dependsOn(copyAlarms) }
tasks.matching { it.name.startsWith("compile") && it.name.contains("UnitTest") }.configureEach {
    dependsOn(copyAlarms)
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.core:core-ktx:1.15.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
