//! Rendu PNG d'un `BuiltTheme`, pour voir à quoi ressemble un thème sans
//! avoir à recompiler tout le firmware NUMVERSE.

use image::{Rgb, RgbImage};

use crate::canvas::TEX;
use crate::color::Color;
use crate::theme::BuiltTheme;

fn texture_to_image(idx: &[u8], palette: &[Color], scale: u32) -> RgbImage {
    let scale = scale.max(1);
    let mut img = RgbImage::new(TEX as u32 * scale, TEX as u32 * scale);
    for v in 0..TEX {
        for u in 0..TEX {
            let c = palette[idx[v * TEX + u] as usize];
            for sy in 0..scale {
                for sx in 0..scale {
                    img.put_pixel(u as u32 * scale + sx, v as u32 * scale + sy, Rgb([c.r, c.g, c.b]));
                }
            }
        }
    }
    img
}

impl BuiltTheme {
    /// Texture de mur, agrandie `scale` fois (nearest-neighbor) pour rester lisible.
    pub fn wall_image(&self, scale: u32) -> RgbImage {
        texture_to_image(&self.wall_idx, &self.palette, scale)
    }

    pub fn accent_image(&self, scale: u32) -> RgbImage {
        texture_to_image(&self.accent_idx, &self.palette, scale)
    }

    pub fn floor_image(&self, scale: u32) -> RgbImage {
        texture_to_image(&self.floor_idx, &self.palette, scale)
    }

    pub fn ceiling_image(&self, scale: u32) -> RgbImage {
        texture_to_image(&self.ceiling_idx, &self.palette, scale)
    }

    /// Aperçu combiné très simplifié : ciel en dégradé au-dessus d'un mur
    /// et d'un sol carrelés. Ce n'est pas le rendu raycasté réel du mod,
    /// juste un coup d'oeil rapide sur l'ambiance générale du thème.
    pub fn mockup(&self, width: u32, height: u32) -> RgbImage {
        let mut img = RgbImage::new(width.max(1), height.max(1));
        let horizon = height / 2;

        for y in 0..horizon {
            let c = Color::lerp(self.sky_top, self.sky_bottom, y as f32 / horizon.max(1) as f32);
            for x in 0..width {
                img.put_pixel(x, y, Rgb([c.r, c.g, c.b]));
            }
        }

        for y in horizon..height {
            for x in 0..width {
                let u = (x as usize / 4) % TEX;
                let v = ((y - horizon) as usize / 4) % TEX;
                let idx = self.wall_idx[v * TEX + u];
                let c = self.palette[idx as usize];
                img.put_pixel(x, y, Rgb([c.r, c.g, c.b]));
            }
        }

        img
    }
}
