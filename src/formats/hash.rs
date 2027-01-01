// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use eros::context;
use serde::{Deserialize, Serialize};

use digest::{Digest, DynDigest};
use md5::Md5;
use sha1::Sha1;
use sha2::{Sha256, Sha512};

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum HashFormat {
    SHA256,
    SHA512,
    SHA1,
    MD5,
    MURMUR2,
}

impl Default for HashFormat {
    fn default() -> HashFormat {
        HashFormat::new()
    }
}

impl HashFormat {
    pub fn new() -> HashFormat {
        HashFormat::SHA256
    }

    pub fn get_hash_function(&self) -> Box<dyn DynDigest> {
        match *self {
            HashFormat::SHA256 => Box::new(Sha256::new()),
            HashFormat::SHA512 => Box::new(Sha512::new()),
            HashFormat::SHA1 => Box::new(Sha1::new()),
            HashFormat::MD5 => Box::new(Md5::new()),
            HashFormat::MURMUR2 => todo!("Create a Murmur2 hash that is compatible with digest"),
        }
    }
}

#[context("Unable to hash file: {}", file_path.display())]
pub fn hash_file(hash_algo: &HashFormat, file_path: &Path) -> eros::Result<Vec<u8>> {
    let mut hasher = hash_algo.get_hash_function();
    let mut buffer = [0; 1024];

    let file = File::open(file_path)?;
    let mut reader = BufReader::new(file);

    loop {
        let count = reader.read(&mut buffer)?;

        if count == 0 {
            break;
        }

        hasher.update(&buffer[..count]);
    }

    Ok(hasher.finalize().to_vec())
}
