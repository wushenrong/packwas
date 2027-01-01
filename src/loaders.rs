// SPDX-FileCopyrightText: 2019 Packwiz Contributors
// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::collections::HashMap;
use std::error;
use std::fmt;

use eros::context;
use serde::Deserialize;
use strum::{Display, EnumString};
use url::Url;

use crate::net;

const FABRIC_MANIFEST_URL: &str =
    "https://maven.fabricmc.net/net/fabricmc/fabric-loader/maven-metadata.xml";

const FORGE_MANIFEST_URL: &str =
    "https://maven.minecraftforge.net/releases/net/minecraftforge/forge/maven-metadata.xml";
const FORGE_RECOMMENDATIONS_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

const LITELOADER_MANIFEST_URL: &str = "https://repo.mumfrey.com/content/repositories/snapshots/com/mumfrey/liteloader/maven-metadata.xml";

const QUILT_MANIFEST_URL: &str =
    "https://maven.quiltmc.org/repository/release/org/quiltmc/quilt-loader/maven-metadata.xml";

const NEOFORGE_OLD_MANIFEST_URL: &str =
    "https://maven.neoforged.net/releases/net/neoforged/forge/maven-metadata.xml";
const NEOFORGE_NEW_MANIFEST_URL: &str =
    "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";

const PURPUR_MANIFEST_URL: &str = "https://api.purpurmc.org/v2/purpur/";

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct LoaderParseError(String);

impl fmt::Display for LoaderParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unsupported mod loader: `{}`", self.0)
    }
}

impl error::Error for LoaderParseError {}

fn unsupported_loader_error(s: &str) -> LoaderParseError {
    LoaderParseError(s.to_string())
}

#[derive(Debug, PartialEq, Display, EnumString)]
#[strum(
    ascii_case_insensitive,
    parse_err_fn = unsupported_loader_error,
    parse_err_ty = LoaderParseError
)]
pub enum Loaders {
    #[strum(serialize = "none", serialize = "")]
    None,
    Fabric,
    Forge,
    LiteLoader,
    Quilt,
    NeoForge,
    Purpur,
}

impl Default for Loaders {
    fn default() -> Loaders {
        Loaders::new()
    }
}

impl Loaders {
    fn new() -> Loaders {
        Loaders::None
    }
}

#[derive(Debug)]
pub enum LoaderManifest {
    Fabric(MavenMetadata),
    Forge(MavenMetadata),
    LiteLoader(MavenMetadata),
    Quilt(MavenMetadata),
    NeoForge(MavenMetadata),
    Purpur(PurpurManifest),
}

impl LoaderManifest {
    pub fn get_mod_loader_versions(
        loader: &Loaders,
        mc_version: &str,
    ) -> eros::Result<LoaderManifest> {
        match *loader {
            Loaders::Fabric => fetch_fabric_manifest(),
            Loaders::Forge => fetch_forge_manifest(),
            Loaders::LiteLoader => fetch_liteloader_manifest(),
            Loaders::Quilt => fetch_quilt_manifest(),
            Loaders::NeoForge => fetch_neoforge_manifest(mc_version),
            Loaders::Purpur => fetch_purpur_manifest(mc_version),
            _ => Err(eros::error!("Unsupported mod loader")),
        }
    }

    pub fn get_latest_release_version(&self, mc_version: &str) -> eros::Result<String> {
        match self {
            // Note from packwiz
            // Fabric loaders isn't locked to a mc version per se
            LoaderManifest::Fabric(metadata) => Ok(metadata.versioning.latest.clone()),
            LoaderManifest::Forge(metadata) => {
                get_forge_version(mc_version, &metadata.versioning.versions)
            }
            LoaderManifest::LiteLoader(metadata) => {
                get_liteloader_version(mc_version, &metadata.versioning.versions)
            }
            LoaderManifest::Quilt(metadata) => Ok(metadata.versioning.latest.clone()),
            LoaderManifest::NeoForge(metadata) => {
                // Notes from packwiz
                // NeoForge reused Forge's versioning scheme for 1.20.1, but moved to their own versioning scheme for 1.20.2 and above
                if let "1.20.1" = mc_version {
                    let Some(("1.20.1", forge_version)) =
                        metadata.versioning.latest.split_once('-')
                    else {
                        return Err(eros::error!(
                            "No compatible NeoForge version for given Minecraft version {mc_version}"
                        ));
                    };

                    Ok(String::from(forge_version))
                } else if mc_version.starts_with("1.") {
                    get_old_neoforge_version(mc_version, &metadata.versioning.versions)
                } else {
                    get_new_neoforge_version(mc_version, &metadata.versioning.versions)
                }
            }
            LoaderManifest::Purpur(manifest) => {
                if mc_version == manifest.version {
                    Ok(manifest.builds.latest.clone())
                } else {
                    Err(eros::error!(
                        "No compatible Purpur version for given Minecraft version {mc_version}"
                    ))
                }
            }
        }
    }

    pub fn get_recommended_release_version(&self, given_mc_version: &str) -> eros::Result<String> {
        match self {
            LoaderManifest::Forge(_) => {
                let recommendations = fetch_forge_recommendations()?;

                recommendations.get_promo(given_mc_version)
            }
            _ => self.get_latest_release_version(given_mc_version),
        }
    }

    pub fn is_mod_loader_version_valid(&self, loader_version: &str) -> bool {
        match self {
            LoaderManifest::Purpur(manifest) => manifest
                .builds
                .all
                .iter()
                .any(|version| version == loader_version),
            LoaderManifest::Fabric(manifest) => {
                is_maven_mod_loader_version_valid(manifest, loader_version)
            }
            LoaderManifest::Forge(manifest) => {
                is_maven_mod_loader_version_valid(manifest, loader_version)
            }
            LoaderManifest::LiteLoader(manifest) => {
                is_maven_mod_loader_version_valid(manifest, loader_version)
            }
            LoaderManifest::Quilt(manifest) => {
                is_maven_mod_loader_version_valid(manifest, loader_version)
            }
            LoaderManifest::NeoForge(manifest) => {
                is_maven_mod_loader_version_valid(manifest, loader_version)
            }
        }
    }
}

fn get_forge_version(
    given_mc_version: &str,
    forge_versions: &MavenVersions,
) -> eros::Result<String> {
    // Note from Packwiz
    // Forge style:
    // each version is formatted like `mcVersion-forgeVersion`
    // eg: `1.18.1-39.0.18`
    for release in &forge_versions.version {
        let Some((mc_version, forge_version)) = release.split_once('-') else {
            continue;
        };

        if given_mc_version == mc_version {
            return Ok(String::from(forge_version));
        }
    }

    Err(eros::error!(
        "No compatible Forge version for given Minecraft version {given_mc_version}"
    ))
}

fn get_liteloader_version(
    given_mc_version: &str,
    liteloader_versions: &MavenVersions,
) -> eros::Result<String> {
    // Note from packwiz
    // Liteloader style:
    // each version is formatted like `mcVersion-SNAPSHOT`
    // eg: `1.12.2-SNAPSHOT`
    // (yes, it appears like liteloader only has a single version per mc version)
    for release in &liteloader_versions.version {
        let Some((mc_version, "-SNAPSHOT")) = release.split_once('-') else {
            continue;
        };

        if given_mc_version == mc_version {
            return Ok(release.clone());
        }
    }

    Err(eros::error!(
        "No compatible LiteLoader version for the given Minecraft version {given_mc_version}"
    ))
}

fn get_new_neoforge_version(
    given_mc_version: &str,
    neoforge_versions: &MavenVersions,
) -> eros::Result<String> {
    // Note from packwiz
    // NeoForge style, for mc versions above 26.1:
    // If minecraft versions are in the form of year.major.minor-(pre-release),
    // then neoforge versions are in the form of year.major.minor.x(nf-pre-release)+(pre-release)
    // Eg, for minecraft 26.1-snapshot-6, neoforge has versions 26.1.0.0-alpha.9+snapshot-6 and 26.1.0.0-alpha.10+snapshot-6
    let mut mc_version_split = given_mc_version.splitn(3, '.');

    let (Some(year), Some(major), minor_or_prerelease, None) = (
        mc_version_split.next(),
        mc_version_split.next(),
        mc_version_split.next(),
        mc_version_split.next(),
    ) else {
        return Err(eros::error!(
            "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
        ));
    };

    let (major, minor, prerelease) = match minor_or_prerelease {
        Some(patch_string) => {
            let mut patch_split = patch_string.split("-");
            let (Some(minor), prerelease, _) =
                (patch_split.next(), patch_split.next(), patch_split.next())
            else {
                return Err(eros::error!(
                    "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
                ));
            };

            (major, minor, prerelease)
        }
        None => {
            let mut major_split = major.split("-");

            let (Some(major), prerelease, None) =
                (major_split.next(), major_split.next(), major_split.next())
            else {
                return Err(eros::error!(
                    "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
                ));
            };

            // match prerelease {
            //     Some(rel) => (major, "0", rel),
            //     None => (major, "0", ""),
            // }
            (major, "0", prerelease)
        }
    };

    let version_prefix = format!("{year}.{major}.{minor}");
    let prerelease = prerelease.unwrap_or_default();

    for release in &neoforge_versions.version {
        if release.starts_with(&version_prefix) && release.ends_with(&prerelease) {
            return Ok(release.clone());
        }
    }

    Err(eros::error!(
        "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
    ))
}

fn get_old_neoforge_version(
    given_mc_version: &str,
    neoforge_versions: &MavenVersions,
) -> eros::Result<String> {
    // Note from packwiz
    // NeoForge style, for mc versions below 1.21.11:
    // If minecraft versions are in the form of 1.a.b, then neoforge versions are in the form of a.b.x
    // Eg, for minecraft 1.20.6, neoforge version 20.6.2 and 20.6.83-beta would both be valid versions
    // for minecraft 1.20.2, neoforge version 20.2.23-beta
    // for minecraft 1.21, neoforge version 21.0.143 would be valid
    let mut mc_version_split = given_mc_version.splitn(3, '.');

    let (Some(mc_major), mc_minor, None) = (
        mc_version_split.next(),
        mc_version_split.next(),
        mc_version_split.next(),
    ) else {
        return Err(eros::error!(
            "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
        ));
    };

    let mc_minor = mc_minor.unwrap_or("0");
    let version_prefix = format!("{mc_major}.{mc_minor}.");

    for release in &neoforge_versions.version {
        if release.starts_with(&version_prefix) {
            return Ok(release.clone());
        }
    }

    Err(eros::error!(
        "No compatible NeoForge version for the given Minecraft version {given_mc_version}"
    ))
}

fn is_maven_mod_loader_version_valid(manifest: &MavenMetadata, loader_version: &str) -> bool {
    manifest
        .versioning
        .versions
        .version
        .iter()
        .any(|release| release == loader_version)
}

#[derive(Debug, Deserialize)]
pub struct MavenMetadata {
    #[serde(rename = "groupId")]
    group_id: String,
    #[serde(rename = "artifactId")]
    artifact_id: String,
    versioning: MavenVersioning,
}

#[derive(Debug, Deserialize)]
struct MavenVersioning {
    latest: String,
    release: String,
    versions: MavenVersions,
    #[serde(rename = "lastUpdated")]
    last_updated: String,
}

#[derive(Debug, Deserialize)]
struct MavenVersions {
    version: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct PurpurManifest {
    project: String,
    version: String,
    builds: PurpurBuilds,
}

#[derive(Debug, Deserialize)]
struct PurpurBuilds {
    latest: String,
    all: Vec<String>,
}

fn fetch_fabric_manifest() -> eros::Result<LoaderManifest> {
    let manifest = net::fetch_xml_manifest(FABRIC_MANIFEST_URL)?;

    Ok(LoaderManifest::Fabric(manifest))
}

fn fetch_forge_manifest() -> eros::Result<LoaderManifest> {
    let manifest = net::fetch_xml_manifest(FORGE_MANIFEST_URL)?;

    Ok(LoaderManifest::Forge(manifest))
}

fn fetch_liteloader_manifest() -> eros::Result<LoaderManifest> {
    let manifest = net::fetch_xml_manifest(LITELOADER_MANIFEST_URL)?;

    Ok(LoaderManifest::LiteLoader(manifest))
}

fn fetch_quilt_manifest() -> eros::Result<LoaderManifest> {
    let manifest = net::fetch_xml_manifest(QUILT_MANIFEST_URL)?;

    Ok(LoaderManifest::Quilt(manifest))
}

fn fetch_neoforge_manifest(mc_version: &str) -> eros::Result<LoaderManifest> {
    let manifest_url = match mc_version {
        "1.20.1" => NEOFORGE_OLD_MANIFEST_URL,
        _ => NEOFORGE_NEW_MANIFEST_URL,
    };

    let manifest = net::fetch_xml_manifest(manifest_url)?;

    Ok(LoaderManifest::NeoForge(manifest))
}

fn fetch_purpur_manifest(mc_version: &str) -> eros::Result<LoaderManifest> {
    let purpur_url = Url::parse(PURPUR_MANIFEST_URL)
            .expect("The Purpur manifest URL should be able to be parsed by the url library")
            .join(mc_version)
            .expect("The full Purpur manifest URL should be able to joined with the given Minecraft version string");

    let purpur_manifest = net::fetch_json_manifest(purpur_url.as_str())?;

    Ok(LoaderManifest::Purpur(purpur_manifest))
}

#[derive(Debug, Deserialize)]
struct ForgeRecommendations {
    homepage: Url,
    promos: HashMap<String, String>,
}

impl ForgeRecommendations {
    fn get_promo(&self, given_mc_version: &str) -> eros::Result<String> {
        let recommended_version_string = format!("{given_mc_version}-recommended");

        if self.promos.contains_key(&recommended_version_string) {
            return Ok(self.promos[&recommended_version_string].clone());
        }

        let latests_version_string = format!("{given_mc_version}-latest");

        if self.promos.contains_key(&latests_version_string) {
            return Ok(self.promos[&latests_version_string].clone());
        }

        Err(eros::error!(
            "Unable to find recommended forge version for Minecraft version {given_mc_version}"
        ))
    }
}

fn fetch_forge_recommendations() -> eros::Result<ForgeRecommendations> {
    let recommendations = net::fetch_json_manifest(FORGE_RECOMMENDATIONS_URL)?;

    Ok(recommendations)
}
