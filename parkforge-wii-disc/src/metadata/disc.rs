use std::fs;
use std::io::Cursor;
use std::path::Path;

use super::DiscMetadata;
use crate::{Error, Result};
use binrw::{BinReaderExt, BinWriterExt};
use disc_riider::structs::{DiscHeader, TMD, Ticket};

pub(super) fn update(root: &Path, metadata: DiscMetadata<'_>) -> Result<()> {
    let boot_path = root.join("DATA/sys/boot.bin");
    let header_path = root.join("DATA/disc/header.bin");
    let tmd_path = root.join("DATA/tmd.bin");
    let ticket_path = root.join("DATA/ticket.bin");

    let mut boot_data = fs::read(&boot_path).map_err(|source| Error::Io {
        path: boot_path.clone(),
        source,
    })?;
    let mut boot: DiscHeader =
        Cursor::new(&boot_data)
            .read_be()
            .map_err(|source| Error::BinRw {
                path: boot_path.clone(),
                source,
            })?;

    let mut header_data = fs::read(&header_path).map_err(|source| Error::Io {
        path: header_path.clone(),
        source,
    })?;
    let mut header: DiscHeader =
        Cursor::new(&header_data)
            .read_be()
            .map_err(|source| Error::BinRw {
                path: header_path.clone(),
                source,
            })?;

    let mut tmd_data = fs::read(&tmd_path).map_err(|source| Error::Io {
        path: tmd_path.clone(),
        source,
    })?;
    let mut tmd: TMD = Cursor::new(&tmd_data)
        .read_be()
        .map_err(|source| Error::BinRw {
            path: tmd_path.clone(),
            source,
        })?;

    let mut ticket_data = fs::read(&ticket_path).map_err(|source| Error::Io {
        path: ticket_path.clone(),
        source,
    })?;
    let mut ticket: Ticket =
        Cursor::new(&ticket_data)
            .read_be()
            .map_err(|source| Error::BinRw {
                path: ticket_path.clone(),
                source,
            })?;

    if let Some(maker_code) = metadata.maker_code {
        let maker_code_bytes = maker_code.as_str().as_bytes();
        boot.game_id[4..].copy_from_slice(maker_code_bytes);
        header.game_id[4..].copy_from_slice(maker_code_bytes);
        tmd.group_id = u16::from_be_bytes([maker_code_bytes[0], maker_code_bytes[1]]);
    }
    if let Some(title_id_prefix) = metadata.title_id_prefix {
        tmd.title_id_major = tmd_title_id_with_prefix(tmd.title_id_major, title_id_prefix);
        ticket.title_id = ticket_title_id_with_prefix(ticket.title_id, title_id_prefix);
    }
    if let Some(game_title) = metadata.game_title {
        boot.game_title = game_title.to_owned();
        header.game_title = game_title.to_owned();
    }

    Cursor::new(&mut boot_data)
        .write_be(&boot)
        .map_err(|source| Error::BinRw {
            path: boot_path.clone(),
            source,
        })?;
    Cursor::new(&mut header_data)
        .write_be(&header)
        .map_err(|source| Error::BinRw {
            path: header_path.clone(),
            source,
        })?;
    Cursor::new(&mut tmd_data)
        .write_be(&tmd)
        .map_err(|source| Error::BinRw {
            path: tmd_path.clone(),
            source,
        })?;
    Cursor::new(&mut ticket_data)
        .write_be(&ticket)
        .map_err(|source| Error::BinRw {
            path: ticket_path.clone(),
            source,
        })?;

    for (path, data) in [
        (boot_path, boot_data),
        (header_path, header_data),
        (tmd_path, tmd_data),
        (ticket_path, ticket_data),
    ] {
        fs::write(&path, data).map_err(|source| Error::Io { path, source })?;
    }
    Ok(())
}

fn tmd_title_id_with_prefix(title_id: u32, prefix: u16) -> u32 {
    (u32::from(prefix) << 16) | (title_id & 0xFFFF)
}

fn ticket_title_id_with_prefix(mut title_id: [u8; 8], prefix: u16) -> [u8; 8] {
    title_id[..2].copy_from_slice(&prefix.to_be_bytes());
    title_id
}
