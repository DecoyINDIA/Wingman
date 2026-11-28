pluginManagement {
    repositories {
        google()
        if (providers.environmentVariable("WINGMAN_USE_CENTRAL_MIRROR").orNull == "true") {
            maven("https://maven-central.storage-download.googleapis.com/maven2/") {
                name = "GooglePublicMavenCentralMirror"
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        if (providers.environmentVariable("WINGMAN_USE_CENTRAL_MIRROR").orNull == "true") {
            maven("https://maven-central.storage-download.googleapis.com/maven2/") {
                name = "GooglePublicMavenCentralMirror"
            }
        }
        mavenCentral()
    }
}
rootProject.name = "Wingman"
include(":app")
