//! Une couleur RGB 24 bits, et les quelques opérations dont on a besoin
//! pour construire des dégradés (c'est exactement ce que fait `ramp()`
//! dans le moteur NUMVERSE d'origine).

/// Couleur RGB 24 bits (comme `KDColor::RGB888` côté Epsilon/NumWorks).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }

    /// Depuis un entier hexadécimal `0xRRGGBB`, comme dans le code C++ d'origine.
    pub const fn hex(v: u32) -> Self {
        Color {
            r: ((v >> 16) & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: (v & 0xFF) as u8,
        }
    }

    /// Interpolation linéaire entre deux couleurs. `t` est saturé dans `[0, 1]`.
    pub fn lerp(a: Color, b: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color {
            r: (a.r as f32 + (b.r as f32 - a.r as f32) * t).round() as u8,
            g: (a.g as f32 + (b.g as f32 - a.g as f32) * t).round() as u8,
            b: (a.b as f32 + (b.b as f32 - a.b as f32) * t).round() as u8,
        }
    }

    /// Distance quadratique entre deux couleurs (sert à la quantification).
    pub fn dist2(self, other: Color) -> u32 {
        let dr = self.r as i32 - other.r as i32;
        let dg = self.g as i32 - other.g as i32;
        let db = self.b as i32 - other.b as i32;
        (dr * dr + dg * dg + db * db) as u32
    }
}

impl From<u32> for Color {
    fn from(v: u32) -> Self {
        Color::hex(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let c = Color::hex(0xFF8040);
        assert_eq!(c, Color::new(0xFF, 0x80, 0x40));
    }

    #[test]
    fn lerp_endpoints() {
        let a = Color::hex(0x000000);
        let b = Color::hex(0xFFFFFF);
        assert_eq!(Color::lerp(a, b, 0.0), a);
        assert_eq!(Color::lerp(a, b, 1.0), b);
    }
}
