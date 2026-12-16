//! Only the font queries used by GPUI 0.3 and its WGPU renderer.
//! Keep all parsing and collection indexing in Fontations.
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    raw::{
        ReadError, TableProvider,
        tables::{cbdt::Cbdt, colr::Colr, sbix::Sbix},
    },
};

pub struct Face<'a>(FontRef<'a>);

pub struct FaceTables<'a> {
    pub colr: Option<Colr<'a>>,
    pub cbdt: Option<Cbdt<'a>>,
    pub sbix: Option<Sbix<'a>>,
}

impl<'a> Face<'a> {
    pub fn parse(data: &'a [u8], index: u32) -> Result<Self, ReadError> {
        let font = FontRef::from_index(data, index)?;
        // A readable directory alone is insufficient for a usable fallback face.
        font.head()?;
        font.hhea()?;
        font.maxp()?;
        Ok(Self(font))
    }

    pub fn glyph_index(&self, ch: char) -> Option<GlyphId> {
        self.0.charmap().map(ch)
    }

    pub fn tables(&self) -> FaceTables<'a> {
        // COLR needs its palette, and CBDT needs its bitmap locations.
        FaceTables {
            colr: self.0.cpal().and_then(|_| self.0.colr()).ok(),
            cbdt: self.0.cblc().and_then(|_| self.0.cbdt()).ok(),
            sbix: self.0.sbix().ok(),
        }
    }
}

#[cfg(test)]
mod tests;
