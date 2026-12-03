import groovy.json.JsonSlurper

plugins {
    kotlin("jvm") version "2.4.21" apply false
    kotlin("plugin.compose") version "2.4.21" apply false
}

val packageJson = JsonSlurper().parse(rootDir.resolve("../package.json")) as Map<*, *>

allprojects {
    group = "org.polyfrost.design"
    version = packageJson["version"] as String
}
