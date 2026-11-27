//! Le même mélange de bits ("hash") que celui utilisé dans le moteur
//! NUMVERSE d'origine (`patches/numverse-epsilon.patch`). Il est repris ici
//! à l'identique pour que `Canvas::noise` produise un dithering qui a
//! vraiment le même grain que les textures déjà présentes dans le mod.

/// Mélange de bits déterministe (xorshift-multiply), sans état.
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^= x >> 16;
    x
}

/// Hash 2D déterministe, pour générer du bruit stable à partir de
/// coordonnées de texture `(u, v)`.
pub fn hash2(a: i32, b: i32) -> u32 {
    hash((a as u32).wrapping_mul(73856093) ^ (b as u32).wrapping_mul(19349663))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(hash2(3, 7), hash2(3, 7));
    }

    #[test]
    fn varies_with_input() {
        assert_ne!(hash2(0, 0), hash2(1, 0));
    }
}
