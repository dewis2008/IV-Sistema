use genpdf::fonts::{FontData, FontFamily};

pub const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../../resources/fonts/regular.ttf");
pub const FONT_BOLD_BYTES: &[u8] = include_bytes!("../../resources/fonts/bold.ttf");
pub const FONT_ITALIC_BYTES: &[u8] = include_bytes!("../../resources/fonts/italic.ttf");

pub fn load_bundled_font_family() -> Result<FontFamily<FontData>, genpdf::error::Error> {
    let regular = FontData::new(FONT_REGULAR_BYTES.to_vec(), None)?;
    let bold = FontData::new(FONT_BOLD_BYTES.to_vec(), None)?;
    let italic = FontData::new(FONT_ITALIC_BYTES.to_vec(), None)?;
    let bold_italic = FontData::new(FONT_BOLD_BYTES.to_vec(), None)?;

    Ok(FontFamily {
        regular,
        bold,
        italic,
        bold_italic,
    })
}
