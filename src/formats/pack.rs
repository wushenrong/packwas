// SPDX-FileCopyrightText: 2019 Packwiz Contributors
// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::fs;
use std::path::{Path, PathBuf};

use data_encoding::HEXLOWER;
use eros::context;
use serde::{Deserialize, Serialize};

use crate::formats::hash::{HashFormat, hash_file};
use crate::loaders::Loaders;

pub const DEFAULT_PACK_FILE: &str = "pack.toml";
pub const DEFAULT_PACK_INDEX_FILE: &str = "index.toml";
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

impl Default for PackFile {
    fn default() -> PackFile {
        PackFile::new()
    }
}

impl PackFile {
    pub fn new() -> PackFile {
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

    pub fn update_index_file_hash(&mut self, should_hash_index_file: bool) -> eros::Result<()> {
        self.index.hash = if should_hash_index_file {
            let hash = hash_file(&self.index.hash_format, &self.index.file)?;

            Some(HEXLOWER.encode(&hash))
        } else {
            None
        };

        Ok(())
    }

    pub fn get_index_file(&self) -> &Path {
        &self.index.file
    }

    pub fn get_internal_hashes_preference(&self) -> bool {
        let Some(options) = &self.options else {
            return true;
        };

        let Some(no_internal_hashes) = options.no_internal_hashes else {
            return true;
        };

        return !no_internal_hashes;
    }
}

#[context("Reading modpack metadata file")]
pub fn read_modpack_from_file<P: AsRef<Path>>(file_path: P) -> eros::Result<PackFile> {
    let pack_toml = fs::read_to_string(file_path)?;
    let pack_config = toml::from_str(&pack_toml)?;

    Ok(pack_config)
}

#[context("Writing modpack metadata file")]
pub fn write_modpack_to_file<P: AsRef<Path>>(
    pack_file: &PackFile,
    file_path: P,
) -> eros::Result<()> {
    let pack_toml = toml::to_string(pack_file)?;

    fs::write(file_path, pack_toml)?;

    Ok(())
}

#[derive(Debug, Default)]
pub struct PackFileBuilder {
    index: Option<PackIndex>,
    name: Option<String>,
    mc_version: Option<String>,
    loader: (Loaders, Option<String>),
    author: Option<String>,
    version: Option<String>,

    // Additional modpack options
    meta_folder: Option<PathBuf>,
    meta_base_folder: Option<PathBuf>,
}

impl PackFileBuilder {
    pub fn new() -> PackFileBuilder {
        PackFileBuilder::default()
    }

    #[context("Building modpack meatdata")]
    pub fn build(self) -> eros::Result<PackFile> {
        let mc_version = self
            .mc_version
            .ok_or_else(|| eros::error!("A minecraft version is required"))?;

        let versions_builder = PackVersions::builder().minecraft(mc_version);

        let versions = match self.loader {
            (Loaders::None, _) => Ok(versions_builder),
            (Loaders::Fabric, Some(version)) => Ok(versions_builder.fabric(version)),
            (Loaders::Forge, Some(version)) => Ok(versions_builder.forge(version)),
            (Loaders::LiteLoader, Some(version)) => Ok(versions_builder.liteloader(version)),
            (Loaders::Quilt, Some(version)) => Ok(versions_builder.quilt(version)),
            (Loaders::NeoForge, Some(version)) => Ok(versions_builder.neoforge(version)),
            (Loaders::Purpur, Some(version)) => Ok(versions_builder.purpur(version)),
            (loader, None) => Err(eros::error!("A {loader} version is required")),
        };

        let mut options = PackOptions::default();

        options.meta_folder = self.meta_folder;
        options.meta_base_folder = self.meta_base_folder;

        Ok(PackFile {
            index: self.index.unwrap_or_default(),
            name: self.name.unwrap_or_default(),
            pack_format: String::from(DEFAULT_PACK_FORMAT),
            versions: versions?.build(),
            author: self.author,
            description: None,
            version: self.version,
            options: (options.meta_folder.is_some() && options.meta_base_folder.is_some())
                .then(|| options),
        })
    }

    pub fn index(mut self, index: PathBuf) -> PackFileBuilder {
        self.index = Some(PackIndex {
            file: index,
            hash_format: HashFormat::SHA256,
            hash: Some(String::new()),
        });
        self
    }

    pub fn name(mut self, name: String) -> PackFileBuilder {
        self.name = Some(name);
        self
    }

    pub fn mc_version(mut self, mc_version: String) -> PackFileBuilder {
        self.mc_version = Some(mc_version);
        self
    }

    pub fn loader(mut self, loader: Loaders, loader_version: String) -> PackFileBuilder {
        self.loader = (loader, Some(loader_version));
        self
    }

    pub fn author(mut self, author: String) -> PackFileBuilder {
        self.author = (!author.is_empty()).then(|| author);
        self
    }

    pub fn version(mut self, version: String) -> PackFileBuilder {
        self.version = Some(version);
        self
    }

    pub fn meta_folder(mut self, meta_folder: Option<PathBuf>) -> PackFileBuilder {
        self.meta_base_folder = meta_folder;
        self
    }

    pub fn meta_base_folder(mut self, meta_base_folder: PathBuf) -> PackFileBuilder {
        self.meta_base_folder = if meta_base_folder.as_path() != Path::new(".") {
            Some(meta_base_folder)
        } else {
            None
        };
        self
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct PackIndex {
    file: PathBuf,
    hash_format: HashFormat,
    hash: Option<String>,
}

impl Default for PackIndex {
    fn default() -> PackIndex {
        PackIndex::new()
    }
}

impl PackIndex {
    fn new() -> PackIndex {
        PackIndex {
            file: PathBuf::from(DEFAULT_PACK_INDEX_FILE),
            hash_format: HashFormat::new(),
            hash: Some(String::new()),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct PackVersions {
    minecraft: String,
    fabric: Option<String>,
    forge: Option<String>,
    liteloader: Option<String>,
    quilt: Option<String>,
    neoforge: Option<String>,
    purpur: Option<String>,
}

impl PackVersions {
    fn new() -> PackVersions {
        PackVersions::default()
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

    fn minecraft(mut self, minecraft: String) -> PackVersionsBuilder {
        self.minecraft = minecraft;
        self
    }

    fn fabric(mut self, fabric: String) -> PackVersionsBuilder {
        self.fabric = Some(fabric);
        self
    }
    fn forge(mut self, forge: String) -> PackVersionsBuilder {
        self.forge = Some(forge);
        self
    }
    fn liteloader(mut self, liteloader: String) -> PackVersionsBuilder {
        self.liteloader = Some(liteloader);
        self
    }
    fn quilt(mut self, quilt: String) -> PackVersionsBuilder {
        self.quilt = Some(quilt);
        self
    }
    fn neoforge(mut self, neoforge: String) -> PackVersionsBuilder {
        self.neoforge = Some(neoforge);
        self
    }

    fn purpur(mut self, purpur: String) -> PackVersionsBuilder {
        self.purpur = Some(purpur);
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
struct PackOptions {
    acceptable_game_versions: Option<Vec<String>>,
    meta_folder: Option<PathBuf>,
    meta_base_folder: Option<PathBuf>,
    no_internal_hashes: Option<bool>,
    datapack_folder: Option<PathBuf>,
}
