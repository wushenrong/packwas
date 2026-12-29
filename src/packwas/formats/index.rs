// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::{
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use crate::packwas::formats::hash::HashFormat;

use serde::{Deserialize, Serialize};

pub const DEFAULT_INDEX_HASH_FORMAT: HashFormat = HashFormat::SHA256;

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub struct IndexFile {
    hash_format: HashFormat,
    files: Vec<Files>,
}

impl IndexFile {
    pub fn new() -> Self {
        IndexFile {
            hash_format: DEFAULT_INDEX_HASH_FORMAT,
            files: Vec::new(),
        }
    }

    pub fn from_reader<R: Read>(reader: &mut BufReader<R>) -> eros::Result<IndexFile> {
        let mut index_toml = String::new();
        reader.read_to_string(&mut index_toml)?;
        let pack_index = toml::from_str(&index_toml)?;

        Ok(pack_index)
    }

    pub fn to_writer<W: Write>(&self, writer: &mut BufWriter<W>) -> eros::Result<()> {
        let index_toml = toml::to_string(self)?;
        writer.write_all(index_toml.as_bytes())?;
        writer.flush()?;

        Ok(())
    }
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "kebab-case")]
struct Files {
    file: PathBuf,
    hash: Option<String>,
    alias: Option<String>,
    hash_format: Option<HashFormat>,
}
