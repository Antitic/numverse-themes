//! `Canvas` est l'API "méga facile" pour dessiner une texture 32x32 en
//! chaînant des méthodes, au lieu d'écrire à la main des boucles C++ avec
//! des modulos et des hash comme dans le moteur d'origine.

use crate::color::Color;
use crate::noise::hash2;

/// Taille d'une texture, identique à `k_tex` dans le moteur NUMVERSE.
pub const TEX: usize = 32;

/// Une texture 32x32 que l'on construit en chaînant des motifs.
///
/// ```
/// use numverse_themes::Canvas;
/// let wall = Canvas::blank()
///     .vgradient(0x0E041C, 0x4A1A72)
///     .noise(0x1A0A2E, 0x241244, 7)
///     .border(0x090910, 1);
/// assert_eq!(wall.get(0, 0), wall.get(0, 0));
/// ```
#[derive(Clone)]
pub struct Canvas {
    px: [[Color; TEX]; TEX], // indexé [v][u] : v = ligne, u = colonne
}

impl Canvas {
    /// Une texture vide, noire.
    pub fn blank() -> Self {
        Canvas {
            px: [[Color::new(0, 0, 0); TEX]; TEX],
        }
    }

    /// Remplit toute la texture d'une seule couleur.
    pub fn fill(mut self, c: impl Into<Color>) -> Self {
        let c = c.into();
        for row in self.px.iter_mut() {
            for p in row.iter_mut() {
                *p = c;
            }
        }
        self
    }

    /// Dégradé vertical (haut -> bas).
    pub fn vgradient(mut self, top: impl Into<Color>, bottom: impl Into<Color>) -> Self {
        let (top, bottom) = (top.into(), bottom.into());
        for v in 0..TEX {
            let c = Color::lerp(top, bottom, v as f32 / (TEX - 1) as f32);
            for u in 0..TEX {
                self.px[v][u] = c;
            }
        }
        self
    }

    /// Dégradé horizontal (gauche -> droite).
    pub fn hgradient(mut self, left: impl Into<Color>, right: impl Into<Color>) -> Self {
        let (left, right) = (left.into(), right.into());
        for u in 0..TEX {
            let c = Color::lerp(left, right, u as f32 / (TEX - 1) as f32);
            for v in 0..TEX {
                self.px[v][u] = c;
            }
        }
        self
    }

    /// Damier de cases de taille `size` texels.
    pub fn checker(mut self, a: impl Into<Color>, b: impl Into<Color>, size: usize) -> Self {
        let (a, b) = (a.into(), b.into());
        let size = size.max(1);
        for v in 0..TEX {
            for u in 0..TEX {
                let on = ((u / size) + (v / size)) % 2 == 0;
                self.px[v][u] = if on { a } else { b };
            }
        }
        self
    }

    /// Bruit déterministe (dithering) entre deux couleurs, avec le même
    /// hash que le moteur d'origine. `seed` permet d'obtenir des motifs
    /// différents sur deux appels.
    pub fn noise(mut self, a: impl Into<Color>, b: impl Into<Color>, seed: i32) -> Self {
        let (a, b) = (a.into(), b.into());
        for v in 0..TEX {
            for u in 0..TEX {
                let h = hash2(u as i32 + seed * 131, v as i32 + seed * 977);
                self.px[v][u] = if h & 1 == 0 { a } else { b };
            }
        }
        self
    }

    /// Bordure sur tout le contour de la texture.
    pub fn border(mut self, color: impl Into<Color>, thickness: usize) -> Self {
        let color = color.into();
        let t = thickness.max(1);
        for v in 0..TEX {
            for u in 0..TEX {
                if u < t || v < t || u >= TEX - t || v >= TEX - t {
                    self.px[v][u] = color;
                }
            }
        }
        self
    }

    /// Lignes horizontales répétées tous les `period` texels, sur `width` texels de haut.
    pub fn h_lines(mut self, color: impl Into<Color>, period: usize, width: usize) -> Self {
        let color = color.into();
        let period = period.max(1);
        let width = width.max(1);
        for v in 0..TEX {
            if v % period < width {
                for u in 0..TEX {
                    self.px[v][u] = color;
                }
            }
        }
        self
    }

    /// Lignes verticales répétées tous les `period` texels, sur `width` texels de large.
    pub fn v_lines(mut self, color: impl Into<Color>, period: usize, width: usize) -> Self {
        let color = color.into();
        let period = period.max(1);
        let width = width.max(1);
        for u in 0..TEX {
            if u % period < width {
                for v in 0..TEX {
                    self.px[v][u] = color;
                }
            }
        }
        self
    }

    /// Tache radiale (auréole de lumière, moisissure, impact...).
    pub fn radial(mut self, cx: f32, cy: f32, radius: f32, color: impl Into<Color>) -> Self {
        let color = color.into();
        for v in 0..TEX {
            for u in 0..TEX {
                let dx = u as f32 - cx;
                let dy = v as f32 - cy;
                if dx * dx + dy * dy <= radius * radius {
                    self.px[v][u] = color;
                }
            }
        }
        self
    }

    /// Ondulations sinusoïdales entre deux couleurs (ex : fond marin).
    pub fn waves(mut self, a: impl Into<Color>, b: impl Into<Color>, freq_u: f32, freq_v: f32) -> Self {
        let (a, b) = (a.into(), b.into());
        for v in 0..TEX {
            for u in 0..TEX {
                let s = (u as f32 * freq_u).sin() + (v as f32 * freq_v).sin();
                let t = (s + 2.0) / 4.0;
                self.px[v][u] = Color::lerp(a, b, t);
            }
        }
        self
    }

    /// Peint un texel précis (pour les finitions à la main).
    pub fn set(mut self, u: usize, v: usize, color: impl Into<Color>) -> Self {
        if u < TEX && v < TEX {
            self.px[v][u] = color.into();
        }
        self
    }

    /// Transformation libre : appelle `f(u, v, couleur_actuelle)` pour
    /// chaque texel et garde la couleur retournée. Utile pour composer un
    /// motif qui n'est pas déjà fourni par cette API.
    pub fn paint(mut self, mut f: impl FnMut(usize, usize, Color) -> Color) -> Self {
        for v in 0..TEX {
            for u in 0..TEX {
                self.px[v][u] = f(u, v, self.px[v][u]);
            }
        }
        self
    }

    /// Lit la couleur d'un texel (`u` = colonne, `v` = ligne).
    pub fn get(&self, u: usize, v: usize) -> Color {
        self.px[v][u]
    }

    pub(crate) fn pixels(&self) -> impl Iterator<Item = Color> + '_ {
        self.px.iter().flat_map(|row| row.iter().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_sets_every_texel() {
        let c = Canvas::blank().fill(0xAABBCC);
        for v in 0..TEX {
            for u in 0..TEX {
                assert_eq!(c.get(u, v), Color::hex(0xAABBCC));
            }
        }
    }

    #[test]
    fn vgradient_endpoints() {
        let top = Color::hex(0x000000);
        let bottom = Color::hex(0xFFFFFF);
        let c = Canvas::blank().vgradient(top, bottom);
        assert_eq!(c.get(0, 0), top);
        assert_eq!(c.get(0, TEX - 1), bottom);
    }

    #[test]
    fn border_touches_only_the_edges() {
        let c = Canvas::blank().fill(0x000000).border(0xFFFFFF, 1);
        assert_eq!(c.get(0, 0), Color::hex(0xFFFFFF));
        assert_eq!(c.get(TEX / 2, TEX / 2), Color::hex(0x000000));
    }
}
