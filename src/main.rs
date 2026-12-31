// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

pub mod packwas;

use clap::{Parser, Subcommand};

use crate::packwas::cli::{
    GlobalOptions,
    init::{InitOptions, init},
};

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(flatten)]
    global: GlobalOptions,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Initialize a packwiz modpack
    Init(InitOptions),
}

fn main() -> eros::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init(options) => init(cli.global, options),
    }
}
