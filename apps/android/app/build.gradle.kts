import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android)
    alias(libs.plugins.kotlin)
    alias(libs.plugins.compose)
    alias(libs.plugins.serialization)
}

/** ABI de Android → destino de Rust. Con `-Pabis=x86_64` se compila para el emulador. */
val targets = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86_64" to "x86_64-linux-android",
)
val abis = (findProperty("abis") as String? ?: "arm64-v8a").split(",")
val minimum = 30

android {
    namespace = "app.nexo"
    compileSdk = 36
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "app.nexo.android"
        minSdk = minimum
        // Con 37 habría que pedir a la persona el permiso de red local, que hoy viene concedido.
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += abis }
    }
    signingConfigs {
        // Clave de pruebas, sin secreto: solo sirve para que una versión se instale encima de la anterior.
        // Las versiones publicadas llevan otra, que no está en el repositorio: docs/FIRMA.md.
        getByName("debug") {
            storeFile = rootProject.file("pruebas.keystore")
            storePassword = "android"; keyAlias = "androiddebugkey"; keyPassword = "android"
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    // Los mismos dibujos que el escritorio.
    sourceSets["main"].assets.srcDir("../../desktop/src/art")
    buildFeatures { compose = true; buildConfig = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    packaging { resources.excludes += "/META-INF/{AL2.0,LGPL2.1,*.version}" }
    androidResources { localeFilters += "es" }
}
kotlin { compilerOptions { jvmTarget = JvmTarget.JVM_17 } }

/** Compila el motor en Rust y deja las bibliotecas donde Android las recoge. */
abstract class Motor @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:Internal abstract val root: DirectoryProperty
    @get:Internal abstract val ndk: DirectoryProperty
    @get:Input abstract val triples: MapProperty<String, String>
    @get:Input abstract val api: Property<Int>
    @get:OutputDirectory abstract val out: DirectoryProperty

    @TaskAction fun build() {
        val host = if (System.getProperty("os.name").startsWith("Mac")) "darwin-x86_64" else if (System.getProperty("os.name").startsWith("Win")) "windows-x86_64" else "linux-x86_64"
        val cmd = if (host.startsWith("win")) ".cmd" else ""
        val bin = ndk.get().asFile.resolve("toolchains/llvm/prebuilt/$host/bin")
        for ((abi, triple) in triples.get()) {
            val clang = bin.resolve(triple.replace("armv7-", "armv7a-") + api.get() + "-clang" + cmd).path
            exec.exec {
                workingDir = root.get().asFile
                environment("CC_" + triple.replace('-', '_'), clang)
                environment("AR_" + triple.replace('-', '_'), bin.resolve("llvm-ar").path)
                environment("CARGO_TARGET_" + triple.replace('-', '_').uppercase() + "_LINKER", clang)
                commandLine("cargo", "build", "--locked", "--profile", "movil", "-p", "nexo-mobile", "--target", triple)
            }
            root.get().file("target/$triple/movil/libnexo_mobile.so").asFile
                .copyTo(out.get().file("$abi/libnexo_mobile.so").asFile, overwrite = true)
        }
    }
}
val motor = tasks.register<Motor>("motor") {
    root = rootProject.layout.projectDirectory.dir("../..")
    ndk = androidComponents.sdkComponents.ndkDirectory
    triples = abis.associateWith { targets.getValue(it) }
    api = minimum
    // Cargo ya sabe si hay algo que volver a compilar.
    outputs.upToDateWhen { false }
}
androidComponents.onVariants { it.sources.jniLibs?.addGeneratedSourceDirectory(motor, Motor::out) }

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    implementation(libs.activity.compose)
    implementation(libs.core)
    implementation(libs.lifecycle.compose)
    implementation(libs.lifecycle.service)
    implementation(libs.coroutines)
    implementation(libs.json)
}
