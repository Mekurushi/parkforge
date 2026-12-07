mod banner;
mod disc;

use std::path::Path;

use parkforge_types::MakerCode;

use crate::Result;

#[derive(Debug, Clone, Copy, Default)]
pub struct DiscMetadata<'a> {
    pub maker_code: Option<&'a MakerCode>,
    pub title_id_prefix: Option<u16>,
    pub game_title: Option<&'a str>,
}

pub fn update_disc_metadata(root: &Path, metadata: DiscMetadata<'_>) -> Result<()> {
    if metadata.maker_code.is_none()
        && metadata.title_id_prefix.is_none()
        && metadata.game_title.is_none()
    {
        return Ok(());
    }

    disc::update(root, metadata)?;
    if let Some(game_title) = metadata.game_title {
        banner::update(root, game_title)?;
    }
    Ok(())
}
