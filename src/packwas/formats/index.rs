// SPDX-FileCopyrightText: 2019 Packwiz Contributors
// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::{
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};

use data_encoding::HEXLOWER;
use eros::context;
use ignore::{
    WalkBuilder,
    overrides::{Override, OverrideBuilder},
};
use serde::{Deserialize, Serialize};

use crate::packwas::formats::{
    hash::{HashFormat, hash_file},
    mod_pw::MOD_FILE_EXTENSION,
};

const PACKWIZ_IGNORE_FILE: &str = ".packwizignore";

const DEFAULT_IGNORED_FILES: [&str; 8] = [
    // From Packwiz
    // Defaults (can be overridden by removing the proceeding !)

    // Exclude Git metadata
    "!.git/**",
    "!.gitattributes",
    "!.gitignore",
    // Exclude macOS metadata
    "!.DS_Store",
    // Exclude exported CurseForge zip files
    "!/*.zip",
    // Exclude exported Modrinth packs
    "!*.mrpack",
    // Exclude packwiz binaries, if the user puts them in their pack folder
    "!packwas.exe",
    "!packwas", // Note: also excludes packwas/ as a directory - you can negate this pattern if you want a directory called packwiz
];

#[derive(Deserialize, Serialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub struct IndexFile {
    hash_format: HashFormat,
    files: Vec<IndexEntry>,
}

impl IndexFile {
    pub fn new() -> IndexFile {
        IndexFile::default()
    }

    pub fn refresh(
        &mut self,
        pack_file: &Path,
        index_file: &Path,
        should_hash_files: bool,
    ) -> eros::Result<&IndexFile> {
        let mut entries_in_index: Vec<IndexEntry> = Vec::new();

        entries_in_index.append(&mut self.files);

        for entry in &mut entries_in_index {
            entry.file = entry.file.trim_prefix("./").to_path_buf();
        }

        let additional_ignored_files = build_ignored_files(vec![pack_file, index_file])?;
        let file_walker = WalkBuilder::new(".")
            .add_custom_ignore_filename(PACKWIZ_IGNORE_FILE)
            .overrides(additional_ignored_files)
            .build();

        for dir_entry in file_walker {
            let file = dir_entry?.path().trim_prefix("./").to_path_buf();

            if file.is_dir() || entries_in_index.iter().any(|entry| entry.file == file) {
                continue;
            }

            entries_in_index.push(IndexEntry::new(file));
        }

        let mut entries_to_process: Vec<IndexEntry> = entries_in_index
            .into_iter()
            .filter(|entry| entry.file.exists())
            .collect();

        for entry in &mut entries_to_process {
            entry.hash = if should_hash_files {
                let hash_algo = match &entry.hash_format {
                    Some(hash_format) => hash_format,
                    None => &self.hash_format,
                };

                let hash = hash_file(hash_algo, &entry.file)?;

                Some(HEXLOWER.encode(&hash))
            } else {
                None
            };

            if entry
                .file
                .file_name()
                .is_some_and(|file_name| file_name.to_string_lossy().ends_with(MOD_FILE_EXTENSION))
            {
                entry.metafile = Some(true);
            }
        }

        self.files.append(&mut entries_to_process);

        Ok(self)
    }

    pub fn from_reader<R: Read>(reader: &mut BufReader<R>) -> eros::Result<IndexFile> {
        let mut index_toml = String::new();
        reader.read_to_string(&mut index_toml)?;
        let pack_index = toml::from_str(&index_toml)?;

        Ok(pack_index)
    }

    #[context("Writing modpack index file")]
    pub fn to_writer<W: Write>(&self, writer: &mut BufWriter<W>) -> eros::Result<()> {
        let index_toml = toml::to_string(self)?;

        writer.write_all(index_toml.as_bytes())?;
        writer.flush()?;

        Ok(())
    }
}

#[derive(Deserialize, Serialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
struct IndexEntry {
    file: PathBuf,
    hash: Option<String>,
    alias: Option<String>,
    hash_format: Option<HashFormat>,
    metafile: Option<bool>,
    preserve: Option<bool>,
}

impl IndexEntry {
    fn new(file: PathBuf) -> IndexEntry {
        IndexEntry {
            file,
            ..Default::default()
        }
    }
}

#[context("Failed to build ignore database")]
fn build_ignored_files(additional_ignores: Vec<&Path>) -> eros::Result<Override> {
    let mut builder = OverrideBuilder::new(".");

    for ignored_files in DEFAULT_IGNORED_FILES {
        builder.add(ignored_files)?;
    }

    for additional_ignore in additional_ignores {
        builder.add(format!("!{}", additional_ignore.to_string_lossy()).as_str())?;
    }

    let ignore_override = builder.build()?;

    Ok(ignore_override)
}
