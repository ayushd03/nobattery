plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val repoRoot = rootDir.parentFile.parentFile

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

    buildTypes {
        release {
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
    into(layout.buildDirectory.dir("generated/res/raw"))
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

android.sourceSets.getByName("main").res.srcDir(layout.buildDirectory.dir("generated/res"))

tasks.named("preBuild").configure { dependsOn(copyAlarms) }
tasks.matching { it.name.startsWith("compile") && it.name.contains("UnitTest") }.configureEach {
    dependsOn(copyAlarms)
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.core:core-ktx:1.15.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
