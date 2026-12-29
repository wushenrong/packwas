// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum HashFormat {
    SHA256,
    SHA512,
    SHA1,
    MD1,
    MURMUR2,
}

impl Default for HashFormat {
    fn default() -> Self {
        Self::new()
    }
}

impl HashFormat {
    pub fn new() -> Self {
        HashFormat::SHA256
    }
}
