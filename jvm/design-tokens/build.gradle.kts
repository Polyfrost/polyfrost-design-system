@file:OptIn(ExperimentalAbiValidation::class)

import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.abi.ExperimentalAbiValidation

plugins {
    kotlin("jvm")
    `maven-publish`
}

val repoRoot = rootDir.parentFile
val generatedDir = layout.projectDirectory.dir("src/generated/kotlin")

val generateTokens by tasks.registering(Exec::class) {
    group = "build"
    description = "Generates the Kotlin token sources from the token files."
    workingDir = repoRoot
    commandLine("node", "scripts/build.ts", "--kotlin")
    inputs.dir(repoRoot.resolve("tokens"))
    inputs.dir(repoRoot.resolve("scripts"))
    outputs.dir(generatedDir)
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
    }
    sourceSets.main {
        kotlin.srcDir(generatedDir)
    }
    abiValidation {}
}

tasks.compileKotlin {
    dependsOn(generateTokens)
}

tasks.named("checkKotlinAbi") {
    mustRunAfter("updateKotlinAbi")
}

tasks.named("sourcesJar") {
    dependsOn(generateTokens)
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
            artifactId = "design-tokens"
            pom {
                name = "Polyfrost design tokens"
                description = "Polyfrost's colors, themes, spacing, motion and type scale as plain Kotlin constants."
                licenses {
                    license {
                        name = "LGPL-3.0-or-later with the Additional Terms Applicable to OneConfig"
                    }
                }
            }
        }
    }
}
