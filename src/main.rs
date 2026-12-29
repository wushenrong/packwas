// SPDX-FileCopyrightText: 2026 Samuel Wu
//
// SPDX-License-Identifier: MIT

pub mod packwas;

use std::{env, fs, io::BufWriter, path::PathBuf, str::FromStr};

use clap::{Args, Parser, Subcommand};
use inquire::Text;

use crate::packwas::{
    formats::{
        index::IndexFile,
        pack::{DEFAULT_PACK_FILE_PATH, DEFAULT_PACK_INDEX_PATH, DEFAULT_PACK_VERSION, PackFile},
    },
    loaders::{LoaderManifest, Loaders},
    mcversion::fetch_minecraft_versions,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(flatten)]
    global: GlobalOptions,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
#[clap(next_help_heading = "Global Options")]
struct GlobalOptions {
    /// Path to the cache directory
    #[arg(long, env = "PACKWIZ_CACHE_DIR", global = true)]
    cache_dir: Option<PathBuf>,

    /// Path to a `packwas.toml` file to use for configuration
    #[arg(long, env = "PACKWAS_CONFIG_FILE", global = true)]
    config_file: Option<PathBuf>,

    /// The name of the directory which new metadata files will be added,
    /// defaulting to a directory based on the category (mods, resourcepacks,
    /// etc; if the category is unknown the current directory is used)
    #[arg(long, global = true)]
    meta_folder: Option<String>,

    /// Path to the base directory for the meta-folder
    #[arg(long, default_value = ".", global = true)]
    meta_folder_base: PathBuf,

    /// Path to a `pack.toml` file to use for modpack metadata
    #[arg(long, default_value = DEFAULT_PACK_FILE_PATH, global = true)]
    pack_file: PathBuf,

    /// Automatically answers "yes" for all questions
    #[arg(short, long, global = true)]
    yes: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a packwiz modpack
    Init,
}

fn main() -> eros::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Init => init(cli.global),
    }
}

fn init(globals: GlobalOptions) -> eros::Result<()> {
    let current_dir = env::current_dir()?;
    let pack_path = current_dir.join(globals.pack_file);

    if pack_path.exists() {
        return Err(eros::error!(
            "Modpack metadata file already exists, use --force to override!"
        ));
    }

    let dir_name = current_dir.file_name().ok_or_else(|| {
        eros::error!("The current working directory should be inside of a subdirectory")
    })?;

    let default_pack_name = dir_name
        .to_str()
        .ok_or_else(|| eros::error!("The current directory name should be in Unicode"))?;

    let pack_name = Text::new("Modpack name:")
        .with_default(default_pack_name)
        .prompt()?;

    let pack_author = Text::new("Author:").prompt()?;

    let pack_version = Text::new("Version:")
        .with_default(DEFAULT_PACK_VERSION)
        .prompt()?;

    let mc_version_manifest = fetch_minecraft_versions()?;

    let mc_version = Text::new("Minecraft version:")
        .with_default(mc_version_manifest.get_latest_release_version())
        .prompt()?;

    eros::ensure!(
        mc_version_manifest.is_version_valid(&mc_version),
        "The given version is not a valid Minecraft version"
    );

    let loader_name = Text::new("Mod loader:").with_placeholder("none").prompt()?;

    let mod_loader = Loaders::from_str(&loader_name)?;

    let pack_builder = PackFile::builder()
        .name(&pack_name)
        .author(&pack_author)
        .version(&pack_version)
        .mc_version(&mc_version);

    let pack_config = match mod_loader {
        Loaders::None => pack_builder.build(),
        loader => {
            let loader_manifest = LoaderManifest::get_mod_loader_versions(&loader, &mc_version)?;

            let latest_loader = loader_manifest.get_latest_release_version(&mc_version)?;

            let loader_version = Text::new(format!("{} version:", &loader).as_str())
                .with_default(&latest_loader)
                .prompt()?;

            pack_builder.loader(loader, &loader_version).build()
        }
    }?;

    let index_config = IndexFile::new();
    let index_file = fs::File::create_new(current_dir.join(DEFAULT_PACK_INDEX_PATH))?;
    let mut index_file_buffer = BufWriter::new(index_file);

    index_config.to_writer(&mut index_file_buffer)?;

    let pack_file = fs::File::create_new(pack_path)?;
    let mut pack_file_buffer = BufWriter::new(pack_file);

    pack_config.to_writer(&mut pack_file_buffer)?;

    Ok(())
}
