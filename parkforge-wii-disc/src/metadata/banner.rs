use std::fs;
use std::io;
use std::path::Path;

use crate::{Error, Result};

const IMET_HEADER_SIZE: usize = 0x600;
const IMET_MAGIC_OFFSET: usize = 0x40;
const IMET_NAMES_OFFSET: usize = 0x5c;
const IMET_NAME_COUNT: usize = 10;
const IMET_NAME_SIZE: usize = 84;
const IMET_HASH_SIZE: usize = 16;

pub(super) fn update(root: &Path, game_title: &str) -> Result<()> {
    let path = root.join("DATA/files/opening.bnr");
    let mut banner = fs::read(&path).map_err(|source| Error::Io {
        path: path.clone(),
        source,
    })?;
    update_imet_channel_names(&mut banner, game_title).map_err(|source| Error::BannerMetadata {
        path: path.clone(),
        source: Box::new(source),
    })?;
    fs::write(&path, banner).map_err(|source| Error::Io { path, source })
}

fn update_imet_channel_names(banner: &mut [u8], game_title: &str) -> io::Result<()> {
    let header = banner.get_mut(..IMET_HEADER_SIZE).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "banner is shorter than its IMET header",
        )
    })?;
    if header[IMET_MAGIC_OFFSET..IMET_MAGIC_OFFSET + 4] != *b"IMET" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "banner does not contain an IMET header",
        ));
    }

    let title: Vec<u16> = game_title.encode_utf16().collect();
    if title.len() > IMET_NAME_SIZE / 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "game title exceeds the IMET limit of 42 UTF-16 code units",
        ));
    }
    for index in 0..IMET_NAME_COUNT {
        let start = IMET_NAMES_OFFSET + index * IMET_NAME_SIZE;
        let name = &mut header[start..start + IMET_NAME_SIZE];
        name.fill(0);
        for (destination, code_unit) in name.chunks_exact_mut(2).zip(&title) {
            destination.copy_from_slice(&code_unit.to_be_bytes());
        }
    }

    let hash_offset = IMET_HEADER_SIZE - IMET_HASH_SIZE;
    header[hash_offset..].fill(0);
    let hash = md5::compute(&*header);
    header[hash_offset..].copy_from_slice(hash.as_ref());
    Ok(())
}
