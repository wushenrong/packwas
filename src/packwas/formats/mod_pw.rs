// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use serde::{Deserialize, Serialize};
use url::Url;

use crate::packwas::formats::hash::HashFormat;

pub const MOD_FILE_EXTENSION: &str = ".pw.toml";

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "lowercase")]
enum ModSide {
    SERVER,
    CLIENT,
    BOTH,
}

#[derive(Deserialize, Serialize, Debug)]
struct ModFile {
    download: ModDownload,
    filename: String,
    name: String,
    option: ModOptions,
    side: ModSide,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct ModDownload {
    hash_format: HashFormat,
    hash: String,
    url: Url,
}

#[derive(Deserialize, Serialize, Debug)]
struct ModOptions {
    optional: bool,
    default: Option<bool>,
    description: Option<String>,
}

#[derive(Deserialize, Serialize, Debug)]
struct ModUpdate {
    curseforge: ModCurseForgeSource,
    modrinth: ModModrinthSource,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct ModCurseForgeSource {
    file_id: u32,
    project_id: u32,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct ModModrinthSource {
    mod_id: String,
    version: String,
}
