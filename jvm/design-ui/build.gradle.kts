@file:OptIn(ExperimentalAbiValidation::class)

import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.abi.ExperimentalAbiValidation
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    kotlin("jvm")
    kotlin("plugin.compose")
    `maven-publish`
}

configurations.configureEach {
    exclude(group = "org.jetbrains.skiko")
    exclude(group = "org.jetbrains.compose.ui", module = "ui-skiko")
    exclude(group = "org.jetbrains.compose.ui", module = "ui-skiko-desktop")
    exclude(group = "org.jetbrains.compose.ui", module = "ui")
    exclude(group = "org.jetbrains.compose.ui", module = "ui-desktop")
}

val repoRoot = rootDir.parentFile
val themeSpecDir = layout.buildDirectory.dir("generated/themeSpec")

val copyThemeSpec by tasks.registering(Sync::class) {
    group = "build"
    description = "Copies the theme rules and schema from the repo's spec folder into the resources."
    from(repoRoot.resolve("spec")) {
        include("theme-rules.json", "theme.schema.json")
    }
    into(themeSpecDir.map { it.dir("org/polyfrost/design/ui/theme") })
}

sourceSets.main {
    resources.srcDir(files(themeSpecDir).builtBy(copyThemeSpec))
}

dependencies {
    api(project(":design-tokens"))
    api("org.polyfrost:polycompose-core:3.1.0")
    api("net.kyori:adventure-api:4.25.0")
    implementation("net.kyori:adventure-text-serializer-plain:4.25.0")
    implementation("org.jetbrains:annotations:26.1.0")
    compileOnly("org.apache.logging.log4j:log4j-api:2.0-beta9")
    compileOnly("com.google.code.gson:gson:2.2.4")

    testImplementation(platform("org.junit:junit-bom:6.1.3"))
    testImplementation("org.junit.jupiter:junit-jupiter")
    testImplementation("org.apache.logging.log4j:log4j-core:2.23.1")
    testImplementation("com.google.code.gson:gson:2.2.4")
    testCompileOnly("org.jetbrains:annotations:26.1.0")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

java {
    withSourcesJar()
    toolchain {
        languageVersion = JavaLanguageVersion.of(21)
    }
}

kotlin {
    jvmToolchain(21)
    explicitApi()
    compilerOptions {
        jvmTarget = JvmTarget.JVM_21
        allWarningsAsErrors = true
        extraWarnings = true
        progressiveMode = true
        optIn.add("org.polyfrost.design.ui.InternalDesignUiApi")
    }
    abiValidation {
        filters.exclude {
            byNames.add("org.polyfrost.design.ui.internal.**")
            byNames.add("org.polyfrost.design.ui.**.internal.**")
            annotatedWith.add("org.jetbrains.annotations.ApiStatus.Internal")
            annotatedWith.add("org.polyfrost.design.ui.InternalDesignUiApi")
        }
    }
}

tasks.withType<KotlinCompile>().configureEach {
    if (name.contains("Test")) {
        compilerOptions.freeCompilerArgs.add("-Xjspecify-annotations=ignore")
    }
}

tasks.withType<JavaCompile>().configureEach {
    options.compilerArgs.addAll(listOf("-Xlint:all,-serial,-classfile,-processing", "-Werror"))
}

tasks.test {
    useJUnitPlatform()
    inputs.files(repoRoot.resolve("dist/spec/theme-cases.json"))
    inputs.dir(repoRoot.resolve("fonts"))
}

tasks.named("checkKotlinAbi") {
    mustRunAfter("updateKotlinAbi")
}

tasks.jar {
    manifest {
        attributes("Fabric-Loom-Remap" to false)
    }
}

publishing {
    repositories {
        listOf("releases", "snapshots").forEach { type ->
            maven {
                name = type
                url = uri("https://repo.polyfrost.org/$type")
                credentials {
                    username = providers.gradleProperty("polyfrostRepoUsername").orNull
                    password = providers.gradleProperty("polyfrostRepoToken").orNull
                }
                authentication { create<BasicAuthentication>("basic") }
            }
        }
    }

    publications {
        create<MavenPublication>("maven") {
            from(components["java"])
            artifactId = "design-ui"
            pom {
                name = "Polyfrost design UI kit"
                description = "Polyfrost's Compose UI kit for PolyCompose: themes, components, icons and fonts."
                licenses {
                    license {
                        name = "LGPL-3.0-or-later with the Additional Terms Applicable to OneConfig"
                    }
                }
            }
        }
    }
}
