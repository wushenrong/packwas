use std::env;
use std::path::{Component, PathBuf};
use std::str::FromStr;

use clap::Args;
use inquire::Text;

use crate::cli::GlobalOptions;

use crate::formats::index;
use crate::formats::index::IndexFile;

use crate::formats::pack;
use crate::formats::pack::{
    DEFAULT_PACK_INDEX_FILE, DEFAULT_PACK_VERSION, PackFile, PackFileBuilder,
};

use crate::loaders::{LoaderManifest, Loaders};
use crate::mcversion;

#[derive(Debug, Args)]
pub struct InitOptions {
    /// Sets the author of the pack
    #[arg(long)]
    author: Option<String>,

    /// Sets the name of the pack
    #[arg(long)]
    name: Option<String>,

    /// Sets the version of the pack
    #[arg(long)]
    version: Option<String>,

    /// Sets the mod loader
    #[arg(long)]
    loader: Option<String>,

    /// Sets the mod loader version
    #[arg(long)]
    loader_version: Option<String>,

    /// Sets the path of the modpack index file
    #[arg(long, default_value = DEFAULT_PACK_INDEX_FILE)]
    index_file: PathBuf,

    /// Force create new the pack file if it exists
    #[arg(short, long)]
    force: bool,

    #[command(flatten)]
    mc_version: MCVersionOptions,
}

#[derive(Debug, Args)]
#[group(required = false, multiple = false)]
struct MCVersionOptions {
    /// Automatically use the latest version of Minecraft
    #[arg(short, long)]
    latest: bool,

    /// Automatically use the latest snapshot version of Minecraft
    #[arg(short, long)]
    snapshot: bool,
}

pub fn init(globals: GlobalOptions, init_opts: InitOptions) -> eros::Result<()> {
    let pack_file_path = PathBuf::from(globals.pack_file);
    let index_file_path = PathBuf::from(init_opts.index_file);

    if !init_opts.force && pack_file_path.exists() {
        return Err(eros::error!(
            "Modpack metadata file already exists, use --force to override!"
        ));
    }

    let mut index_config = get_index_config(&index_file_path)?;

    if globals.yes {
        index_config.refresh(&pack_file_path, &index_file_path, true)?;
        index::write_index_to_file(&index_config, &index_file_path)?;

        let mut pack_config = PackFile::new();

        pack_config.update_index_file_hash(true)?;
        pack::write_modpack_to_file(&pack_config, &pack_file_path)?;

        return Ok(());
    }

    let pack_name = get_pack_name(init_opts.name)?;
    let pack_author = get_pack_author(init_opts.author)?;
    let pack_version = get_pack_version(init_opts.version)?;
    let mc_version = get_mc_version(init_opts.mc_version)?;
    let mod_loader = get_mod_loader(init_opts.loader)?;

    index_config.refresh(&pack_file_path, &index_file_path, true)?;
    index::write_index_to_file(&index_config, &index_file_path)?;

    let pack_builder = PackFileBuilder::new()
        .index(index_file_path)
        .name(pack_name)
        .author(pack_author)
        .version(pack_version)
        .meta_folder(globals.meta_folder)
        .meta_base_folder(globals.meta_folder_base);

    let mut pack_config = match mod_loader {
        Loaders::None => pack_builder.mc_version(mc_version).build()?,
        loader => {
            let loader_version =
                get_mod_loader_version(&loader, &mc_version, init_opts.loader_version)?;

            pack_builder
                .mc_version(mc_version)
                .loader(loader, loader_version)
                .build()?
        }
    };

    pack_config.update_index_file_hash(true)?;
    pack::write_modpack_to_file(&pack_config, &pack_file_path)?;

    Ok(())
}

fn get_index_config(index_file_path: &PathBuf) -> eros::Result<IndexFile> {
    let index_config = if index_file_path.exists() {
        index::read_index_from_file(&index_file_path)?
    } else {
        IndexFile::new()
    };

    Ok(index_config)
}

fn get_pack_name(name: Option<String>) -> eros::Result<String> {
    if let Some(pack_name) = name {
        return Ok(pack_name);
    }

    let current_dir = env::current_dir()?;

    let dir_name = current_dir
        .file_name()
        .unwrap_or_else(|| Component::RootDir.as_os_str());

    let default_pack_name = dir_name
        .to_str()
        .expect("The current directory name should be in Unicode");

    prompt_with_default("Modpack name:", default_pack_name)
}

fn get_pack_author(author: Option<String>) -> eros::Result<String> {
    if let Some(pack_author) = author {
        return Ok(pack_author);
    }

    let response = Text::new("Author:").prompt()?;

    Ok(response)
}

fn get_pack_version(version: Option<String>) -> eros::Result<String> {
    if let Some(pack_version) = version {
        return Ok(pack_version);
    }

    prompt_with_default("Version:", DEFAULT_PACK_VERSION)
}

fn get_mc_version(mc_version_options: MCVersionOptions) -> eros::Result<String> {
    let mc_version_manifest = mcversion::fetch_minecraft_versions()?;

    if mc_version_options.snapshot {
        return Ok(mc_version_manifest
            .get_latest_snapshot_version()
            .to_string());
    }

    let latest_mc_version = mc_version_manifest.get_latest_release_version();

    if mc_version_options.latest {
        return Ok(latest_mc_version.to_string());
    }

    let response = prompt_with_default("Minecraft version:", latest_mc_version)?;

    eros::ensure!(
        mc_version_manifest.is_version_valid(&response),
        "The given version is not a valid Minecraft version"
    );

    Ok(response)
}

fn get_mod_loader(loader: Option<String>) -> eros::Result<Loaders> {
    if let Some(mod_loader) = loader {
        return Ok(Loaders::from_str(&mod_loader)?);
    }

    let response = prompt_with_default("Mod loader:", "none")?;

    Ok(Loaders::from_str(&response)?)
}

fn get_mod_loader_version(
    mod_loader: &Loaders,
    mc_version: &String,
    loader_version: Option<String>,
) -> eros::Result<String> {
    let loader_manifest = LoaderManifest::get_mod_loader_versions(&mod_loader, &mc_version)?;
    let latest_loader = loader_manifest.get_latest_release_version(&mc_version)?;

    let version = match loader_version {
        Some(ver) => ver,
        None => prompt_with_default(format!("{mod_loader} version:").as_str(), &latest_loader)?,
    };

    eros::ensure!(
        loader_manifest.is_mod_loader_version_valid(&version),
        "The given {mod_loader} loader version cannot be found"
    );

    Ok(version)
}

fn prompt_with_default(message: &str, default: &str) -> eros::Result<String> {
    let response = Text::new(message).with_default(default).prompt()?;

    Ok(response)
}
