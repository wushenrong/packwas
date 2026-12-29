// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::{
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use crate::packwas::{formats::hash::HashFormat, loaders::Loaders};
use serde::{Deserialize, Serialize};

pub const DEFAULT_PACK_FILE_PATH: &str = "pack.toml";
pub const DEFAULT_PACK_INDEX_PATH: &str = "index.toml";
pub const DEFAULT_PACK_FORMAT: &str = "packwiz:1.1.0";
pub const DEFAULT_PACK_VERSION: &str = "0.1.0";

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub struct PackFile {
    index: PackIndex,
    name: String,
    pack_format: String,
    versions: PackVersions,
    author: Option<String>,
    description: Option<String>,
    version: Option<String>,
    options: Option<PackOptions>,
}

impl PackFile {
    fn new() -> Self {
        PackFile {
            index: PackIndex::new(),
            name: String::new(),
            pack_format: String::from(DEFAULT_PACK_FORMAT),
            versions: PackVersions::new(),
            author: None,
            description: None,
            version: Some(String::from(DEFAULT_PACK_VERSION)),
            options: None,
        }
    }

    pub fn builder() -> PackFileBuilder {
        PackFileBuilder::default()
    }

    pub fn from_reader<R: Read>(reader: &mut BufReader<R>) -> eros::Result<PackFile> {
        let mut pack_toml = String::new();
        reader.read_to_string(&mut pack_toml)?;
        let pack_config = toml::from_str(&pack_toml)?;

        Ok(pack_config)
    }

    pub fn to_writer<W: Write>(&self, writer: &mut BufWriter<W>) -> eros::Result<()> {
        let pack_toml = toml::to_string(&self)?;
        writer.write_all(pack_toml.as_bytes())?;
        writer.flush()?;

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct PackFileBuilder {
    name: Option<String>,
    mc_version: Option<String>,
    loader: (Loaders, Option<String>),
    author: Option<String>,
    version: Option<String>,
}

impl PackFileBuilder {
    pub fn build(self) -> eros::Result<PackFile> {
        let mc_version = self
            .mc_version
            .ok_or_else(|| eros::error!("A minecraft version is required"))?;

        let versions_builder = PackVersions::builder().minecraft(&mc_version);

        let versions = match self.loader {
            (Loaders::None, _) => Ok(versions_builder),
            (Loaders::Fabric, Some(version)) => Ok(versions_builder.fabric(&version)),
            (Loaders::Forge, Some(version)) => Ok(versions_builder.forge(&version)),
            (Loaders::LiteLoader, Some(version)) => Ok(versions_builder.liteloader(&version)),
            (Loaders::Quilt, Some(version)) => Ok(versions_builder.quilt(&version)),
            (Loaders::NeoForge, Some(version)) => Ok(versions_builder.neoforge(&version)),
            (Loaders::Purpur, Some(version)) => Ok(versions_builder.purpur(&version)),
            (loader, None) => Err(eros::error!("A {} version is required", loader)),
        }?
        .build();

        Ok(PackFile {
            index: PackIndex::new(),
            name: self.name.unwrap_or_default(),
            pack_format: String::from(DEFAULT_PACK_FORMAT),
            versions,
            author: self.author,
            description: None,
            version: self.version,
            options: None,
        })
    }

    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }

    pub fn mc_version(mut self, mc_version: &str) -> Self {
        self.mc_version = Some(mc_version.to_string());
        self
    }

    pub fn loader(mut self, loader: Loaders, loader_version: &str) -> Self {
        self.loader = (loader, Some(loader_version.to_string()));
        self
    }

    pub fn author(mut self, author: &str) -> Self {
        self.author = (!author.is_empty()).then(|| author.to_string());
        self
    }

    pub fn version(mut self, version: &str) -> Self {
        self.version = Some(version.to_string());
        self
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct PackIndex {
    file: PathBuf,
    hash_format: HashFormat,
    hash: String,
}

impl Default for PackIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl PackIndex {
    fn new() -> Self {
        Self {
            file: PathBuf::from(DEFAULT_PACK_INDEX_PATH),
            hash_format: HashFormat::new(),
            hash: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct PackVersions {
    minecraft: String,
    fabric: Option<String>,
    forge: Option<String>,
    liteloader: Option<String>,
    quilt: Option<String>,
    neoforge: Option<String>,
    purpur: Option<String>,
}

impl Default for PackVersions {
    fn default() -> Self {
        Self::new()
    }
}

impl PackVersions {
    fn new() -> Self {
        PackVersions {
            minecraft: String::new(),
            fabric: None,
            forge: None,
            liteloader: None,
            quilt: None,
            neoforge: None,
            purpur: None,
        }
    }

    fn builder() -> PackVersionsBuilder {
        PackVersionsBuilder::default()
    }
}

#[derive(Debug, Default)]
struct PackVersionsBuilder {
    minecraft: String,
    fabric: Option<String>,
    forge: Option<String>,
    liteloader: Option<String>,
    quilt: Option<String>,
    neoforge: Option<String>,
    purpur: Option<String>,
}

impl PackVersionsBuilder {
    fn build(self) -> PackVersions {
        PackVersions {
            minecraft: self.minecraft,
            fabric: self.fabric,
            forge: self.forge,
            liteloader: self.liteloader,
            quilt: self.quilt,
            neoforge: self.neoforge,
            purpur: self.purpur,
        }
    }

    fn minecraft(mut self, minecraft: &str) -> Self {
        self.minecraft = minecraft.to_string();
        self
    }

    fn fabric(mut self, fabric: &str) -> Self {
        self.fabric = Some(fabric.to_string());
        self
    }
    fn forge(mut self, forge: &str) -> Self {
        self.forge = Some(forge.to_string());
        self
    }
    fn liteloader(mut self, liteloader: &str) -> Self {
        self.liteloader = Some(liteloader.to_string());
        self
    }
    fn quilt(mut self, quilt: &str) -> Self {
        self.quilt = Some(quilt.to_string());
        self
    }
    fn neoforge(mut self, neoforge: &str) -> Self {
        self.neoforge = Some(neoforge.to_string());
        self
    }

    fn purpur(mut self, purpur: &str) -> Self {
        self.purpur = Some(purpur.to_string());
        self
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct PackOptions {
    acceptable_game_versions: Option<Vec<String>>,
    meta_folder: Option<PathBuf>,
    meta_base_folder: Option<PathBuf>,
    no_internal_hashes: Option<bool>,
    datapack_folder: Option<PathBuf>,
}
