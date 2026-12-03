pluginManagement {
    repositories {
        gradlePluginPortal()
        mavenCentral()
    }
}

dependencyResolutionManagement {
    repositories {
        mavenCentral()
        google()
        maven("https://repo.polyfrost.org/releases")
    }
}

rootProject.name = "polyfrost-design-system"

include("design-tokens")
include("design-ui")
