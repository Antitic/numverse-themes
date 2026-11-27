//! Quantification couleur (median-cut) : réduit les couleurs de plusieurs
//! textures à une palette partagée d'au plus `max_colors` entrées, comme
//! l'exige le moteur NUMVERSE (chaque texel n'est qu'un index 8 bits dans
//! une palette commune, pas une couleur directe).

use crate::canvas::Canvas;
use crate::color::Color;

/// Résultat de la quantification : une palette, et un index de palette par
/// texel pour chaque `Canvas` passé en entrée (dans le même ordre).
pub struct Quantized {
    pub palette: Vec<Color>,
    pub indices: Vec<Vec<u8>>,
}

/// Quantifie plusieurs textures ensemble sur une palette commune d'au plus
/// `max_colors` couleurs (saturé entre 1 et 256).
pub fn quantize(canvases: &[&Canvas], max_colors: usize) -> Quantized {
    let max_colors = max_colors.clamp(1, 256);
    let pixels: Vec<Color> = canvases.iter().flat_map(|c| c.pixels()).collect();
    let palette = median_cut(&pixels, max_colors);

    let indices = canvases
        .iter()
        .map(|c| {
            c.pixels()
                .map(|px| nearest(px, &palette) as u8)
                .collect::<Vec<u8>>()
        })
        .collect();

    Quantized { palette, indices }
}

fn nearest(c: Color, palette: &[Color]) -> usize {
    palette
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| c.dist2(**p))
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// Étendue (min, max) du canal le plus "étalé" d'un lot de couleurs, et
/// l'indice de ce canal (0 = rouge, 1 = vert, 2 = bleu).
fn widest_channel(pixels: &[Color]) -> (usize, u8, u8) {
    let mut min = [255u8; 3];
    let mut max = [0u8; 3];
    for p in pixels {
        let v = [p.r, p.g, p.b];
        for i in 0..3 {
            if v[i] < min[i] {
                min[i] = v[i];
            }
            if v[i] > max[i] {
                max[i] = v[i];
            }
        }
    }
    let ranges = [
        max[0].saturating_sub(min[0]),
        max[1].saturating_sub(min[1]),
        max[2].saturating_sub(min[2]),
    ];
    let ch = (0..3).max_by_key(|&i| ranges[i]).unwrap_or(0);
    (ch, min[ch], max[ch])
}

fn average(pixels: &[Color]) -> Color {
    let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
    for p in pixels {
        r += p.r as u32;
        g += p.g as u32;
        b += p.b as u32;
    }
    let n = (pixels.len() as u32).max(1);
    Color::new((r / n) as u8, (g / n) as u8, (b / n) as u8)
}

fn median_cut(pixels: &[Color], max_colors: usize) -> Vec<Color> {
    if pixels.is_empty() {
        return vec![Color::new(0, 0, 0)];
    }
    let mut buckets: Vec<Vec<Color>> = vec![pixels.to_vec()];

    while buckets.len() < max_colors {
        let split = buckets
            .iter()
            .enumerate()
            .filter(|(_, b)| b.len() > 1 && {
                let (_, lo, hi) = widest_channel(b);
                hi > lo // une pastille déjà monochrome ne peut plus être affinée
            })
            .max_by_key(|(_, b)| {
                let (_, lo, hi) = widest_channel(b);
                hi as i32 - lo as i32
            })
            .map(|(i, _)| i);

        let Some(idx) = split else { break };
        let mut bucket = buckets.remove(idx);
        let (ch, _, _) = widest_channel(&bucket);
        bucket.sort_by_key(|p| match ch {
            0 => p.r,
            1 => p.g,
            _ => p.b,
        });
        let mid = bucket.len() / 2;
        let right = bucket.split_off(mid);
        buckets.push(bucket);
        buckets.push(right);
    }

    buckets.iter().map(|b| average(b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn respects_max_colors() {
        let a = Canvas::blank().vgradient(0x000000, 0xFFFFFF);
        let b = Canvas::blank().checker(0xFF0000, 0x00FF00, 1);
        let q = quantize(&[&a, &b], 16);
        assert!(q.palette.len() <= 16);
        assert!(!q.palette.is_empty());
    }

    #[test]
    fn indices_stay_in_bounds() {
        let a = Canvas::blank().noise(0x112233, 0x445566, 3);
        let q = quantize(&[&a], 8);
        for &i in &q.indices[0] {
            assert!((i as usize) < q.palette.len());
        }
    }

    #[test]
    fn one_solid_color_collapses_to_one_entry() {
        let a = Canvas::blank().fill(0x123456);
        let q = quantize(&[&a], 64);
        assert_eq!(q.palette.len(), 1);
    }
}
