use std::path::PathBuf;

use clap::Args;

use crate::formats::pack::DEFAULT_PACK_FILE;

mod init;
mod refresh;

pub use crate::cli::init::{InitOptions, init};
pub use crate::cli::refresh::refresh;

#[derive(Debug, Args)]
#[clap(next_help_heading = "Global Options")]
pub struct GlobalOptions {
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
    meta_folder: Option<PathBuf>,

    /// Path to the base directory for where the meta folders and files will be
    /// resolved
    #[arg(long, default_value = ".", global = true)]
    meta_folder_base: PathBuf,

    /// The modpack metadata file to use
    #[arg(long, default_value = DEFAULT_PACK_FILE, global = true)]
    pack_file: PathBuf,

    /// Automatically answers the default or "yes" for all questions
    #[arg(short, long, global = true)]
    yes: bool,
}
