// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

use clap::{Parser, Subcommand};

use packwas::cli;
use packwas::cli::{GlobalOptions, InitOptions};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(flatten)]
    global: GlobalOptions,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize a packwiz modpack
    Init(InitOptions),

    Refresh {
        #[arg(long)]
        build: bool,
    },
}

fn main() -> eros::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init(options) => cli::init(cli.global, options),
        Commands::Refresh { build } => cli::refresh(cli.global, build),
    }
}
