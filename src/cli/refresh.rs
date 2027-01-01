use std::path::PathBuf;

use crate::cli::GlobalOptions;

use crate::formats::index;
use crate::formats::pack;

pub fn refresh(globals: GlobalOptions, build_modpack: bool) -> eros::Result<()> {
    let pack_file_path = PathBuf::from(globals.pack_file);
    let mut pack_config = pack::read_modpack_from_file(&pack_file_path)?;

    let index_file_path = pack_config.get_index_file();
    let mut index_config = index::read_index_from_file(pack_config.get_index_file())?;

    let should_hash_files = pack_config.get_internal_hashes_preference() || build_modpack;

    index_config.refresh(&pack_file_path, index_file_path, should_hash_files)?;

    index::write_index_to_file(&index_config, index_file_path)?;

    pack_config.update_index_file_hash(should_hash_files)?;

    pack::write_modpack_to_file(&pack_config, pack_file_path)?;

    Ok(())
}
