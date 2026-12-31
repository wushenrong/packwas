// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use serde::{Deserialize, Serialize};

use crate::packwas::net::fetch_json_manifest;

const MC_VERSIONS_MANIFEST_URL: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest.json";

#[derive(Debug, Deserialize)]
pub struct MCVersionManifest {
    latest: LatestMCVersions,
    versions: Vec<MCVersion>,
}

impl MCVersionManifest {
    pub fn get_latest_release_version(&self) -> &str {
        self.latest.release.as_str()
    }

    pub fn get_latest_snapshot_version(&self) -> &str {
        self.latest.snapshot.as_str()
    }

    pub fn is_version_valid(&self, version_id: &str) -> bool {
        self.versions.iter().any(|version| version.id == version_id)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LatestMCVersions {
    release: String,
    snapshot: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MCVersion {
    id: String,
    #[serde(rename = "type")]
    release_type: String,
    url: String,
    time: String,
    release_time: String,
}

pub fn fetch_minecraft_versions() -> eros::Result<MCVersionManifest> {
    let mc_version_manifest = fetch_json_manifest(MC_VERSIONS_MANIFEST_URL)?;

    Ok(mc_version_manifest)
}
