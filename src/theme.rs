//! Assemble les 4 textures d'une "réalité" NUMVERSE (mur, accent, sol,
//! plafond) plus son ciel et son brouillard, puis les quantifie sur une
//! palette commune : c'est `ThemeSpec::build()` qui fait tout le travail.

use crate::canvas::{Canvas, TEX};
use crate::color::Color;
use crate::quantize::quantize;

/// Description d'un thème avant quantification : on dessine chaque couche
/// avec `Canvas`, puis on appelle `.build()`.
pub struct ThemeSpec {
    pub name: String,
    pub wall: Canvas,
    pub accent: Canvas,
    pub floor: Canvas,
    pub ceiling: Canvas,
    pub sky_top: Color,
    pub sky_bottom: Color,
    pub fog: Color,
    pub fog_density: f32,
    pub has_ceiling: bool,
    pub max_colors: usize,
}

impl ThemeSpec {
    /// Un thème vide ("placeholder" gris) prêt à être personnalisé.
    pub fn new(name: impl Into<String>) -> Self {
        ThemeSpec {
            name: name.into(),
            wall: Canvas::blank().fill(0x303038),
            accent: Canvas::blank().fill(0x404048),
            floor: Canvas::blank().fill(0x181818),
            ceiling: Canvas::blank().fill(0x101010),
            sky_top: Color::hex(0x202030),
            sky_bottom: Color::hex(0x101018),
            fog: Color::hex(0x101018),
            fog_density: 1.0,
            has_ceiling: false,
            max_colors: 64,
        }
    }

    pub fn wall(mut self, c: Canvas) -> Self {
        self.wall = c;
        self
    }

    pub fn accent(mut self, c: Canvas) -> Self {
        self.accent = c;
        self
    }

    pub fn floor(mut self, c: Canvas) -> Self {
        self.floor = c;
        self
    }

    /// Fixe la texture de plafond et active automatiquement `m_hasCeiling`.
    pub fn ceiling(mut self, c: Canvas) -> Self {
        self.ceiling = c;
        self.has_ceiling = true;
        self
    }

    pub fn sky(mut self, top: impl Into<Color>, bottom: impl Into<Color>) -> Self {
        self.sky_top = top.into();
        self.sky_bottom = bottom.into();
        self
    }

    pub fn fog(mut self, color: impl Into<Color>, density: f32) -> Self {
        self.fog = color.into();
        self.fog_density = density;
        self
    }

    /// Nombre maximum de couleurs dans la palette partagée (défaut 64,
    /// comme la convention utilisée dans le moteur d'origine).
    pub fn max_colors(mut self, n: usize) -> Self {
        self.max_colors = n;
        self
    }

    /// Quantifie les 4 textures sur une palette commune.
    pub fn build(&self) -> BuiltTheme {
        let q = quantize(&[&self.wall, &self.accent, &self.floor, &self.ceiling], self.max_colors);
        BuiltTheme {
            name: self.name.clone(),
            palette: q.palette,
            wall_idx: q.indices[0].clone(),
            accent_idx: q.indices[1].clone(),
            floor_idx: q.indices[2].clone(),
            ceiling_idx: q.indices[3].clone(),
            sky_top: self.sky_top,
            sky_bottom: self.sky_bottom,
            fog: self.fog,
            fog_density: self.fog_density,
            has_ceiling: self.has_ceiling,
        }
    }
}

/// Un thème prêt à l'emploi : palette + textures en index, prêt pour
/// l'aperçu PNG (`preview`) ou la génération de code (`codegen`).
pub struct BuiltTheme {
    pub name: String,
    pub palette: Vec<Color>,
    pub wall_idx: Vec<u8>,
    pub accent_idx: Vec<u8>,
    pub floor_idx: Vec<u8>,
    pub ceiling_idx: Vec<u8>,
    pub sky_top: Color,
    pub sky_bottom: Color,
    pub fog: Color,
    pub fog_density: f32,
    pub has_ceiling: bool,
}

impl BuiltTheme {
    pub fn texel_count(&self) -> usize {
        TEX * TEX
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_produces_full_size_textures() {
        let t = ThemeSpec::new("Test").build();
        assert_eq!(t.wall_idx.len(), TEX * TEX);
        assert_eq!(t.accent_idx.len(), TEX * TEX);
        assert_eq!(t.floor_idx.len(), TEX * TEX);
        assert_eq!(t.ceiling_idx.len(), TEX * TEX);
        assert!(!t.palette.is_empty());
        assert!(t.palette.len() <= 64);
    }

    #[test]
    fn ceiling_enables_has_ceiling() {
        let t = ThemeSpec::new("Test").ceiling(Canvas::blank().fill(0x222222));
        assert!(t.has_ceiling);
    }
}
