//! Thème "Neko" : chats chibi kawaii, direction artistique rose pastel.
//! Inspiré de l'esthétique "cute kawaii chibi cats pastel" (wallpapers-clan.com).
//!
//! Comme le moteur NUMVERSE ne charge aucune image (tout est généré par
//! code, texel par texel), la tête de chat est dessinée géométriquement :
//! deux triangles pour les oreilles, un cercle pour la tête, des petits
//! cercles pour les yeux / joues / nez.
//!
//! Lancer avec : `cargo run --example neko`

use numverse_themes::noise::hash2;
use numverse_themes::{Canvas, Color, ThemeSpec};

/// Test d'appartenance point/triangle par signes de produits en croix.
fn in_triangle(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> bool {
    let sign = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| (px - bx) * (ay - by) - (ax - bx) * (py - by);
    let d1 = sign(px, py, ax, ay, bx, by);
    let d2 = sign(px, py, bx, by, cx, cy);
    let d3 = sign(px, py, cx, cy, ax, ay);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Petit coeur pixel-art 7x6, pour le motif "accent".
const HEART: [&str; 6] = [
    ".##.##.",
    "#######",
    "#######",
    ".#####.",
    "..###..",
    "...#...",
];

fn cat_face_wall() -> Canvas {
    let cream = Color::hex(0xFFF6F8);
    let ear_outer = Color::hex(0xFF9EC4);
    let ear_inner = Color::hex(0xFFC9E0);
    let eye = Color::hex(0x5B4250);
    let blush = Color::hex(0xFFAFCB);
    let nose = Color::hex(0xFF7FAE);
    let whisker = Color::hex(0xE8A9C4);

    Canvas::blank()
        .vgradient(0xFFE1EE, 0xFFC3DE)
        .paint(move |u, v, c| {
            let (x, y) = (u as f32 + 0.5, v as f32 + 0.5);

            // Oreilles (triangle extérieur rose + triangle intérieur clair)
            if in_triangle(x, y, 9.0, 4.0, 4.0, 14.0, 14.0, 12.0) {
                return ear_outer;
            }
            if in_triangle(x, y, 23.0, 4.0, 18.0, 12.0, 28.0, 14.0) {
                return ear_outer;
            }
            if in_triangle(x, y, 9.0, 6.5, 6.3, 12.2, 11.8, 11.2) {
                return ear_inner;
            }
            if in_triangle(x, y, 23.0, 6.5, 20.2, 11.2, 25.7, 12.2) {
                return ear_inner;
            }

            // Tete (cercle) + traits du visage
            let (dx, dy) = (x - 16.0, y - 19.0);
            if dx * dx + dy * dy <= 9.0 * 9.0 {
                let mut col = cream;
                if (x - 12.0).powi(2) + (y - 18.0).powi(2) <= 1.8 * 1.8 {
                    col = eye;
                }
                if (x - 20.0).powi(2) + (y - 18.0).powi(2) <= 1.8 * 1.8 {
                    col = eye;
                }
                if (x - 9.5).powi(2) + (y - 22.0).powi(2) <= 2.3 * 2.3 {
                    col = blush;
                }
                if (x - 22.5).powi(2) + (y - 22.0).powi(2) <= 2.3 * 2.3 {
                    col = blush;
                }
                if (x - 16.0).powi(2) + (y - 20.5).powi(2) <= 1.0 * 1.0 {
                    col = nose;
                }
                return col;
            }

            // Moustaches : quelques points discrets de part et d'autre du visage
            if (v == 19 || v == 20) && (u == 3 || u == 4 || u == 5) {
                return whisker;
            }
            if (v == 19 || v == 20) && (u == 26 || u == 27 || u == 28) {
                return whisker;
            }

            c
        })
}

fn hearts_accent() -> Canvas {
    let heart_color = Color::hex(0xFF6FA0);
    Canvas::blank()
        .vgradient(0xFFD9EC, 0xFFEAF5)
        .paint(move |u, v, c| {
            let period = 8usize;
            let shift = if (v / period) % 2 == 1 { 4 } else { 0 };
            let lu = (u + shift) % period;
            let lv = v % period;
            if lv < HEART.len() && lu < HEART[0].len() {
                if HEART[lv].as_bytes()[lu] == b'#' {
                    return heart_color;
                }
            }
            c
        })
}

fn cafe_floor() -> Canvas {
    let cream = Color::hex(0xFFF3F6);
    let pink = Color::hex(0xFFD6E6);
    let grout = Color::hex(0xF2B8D4);
    Canvas::blank()
        .checker(cream, pink, 4)
        .h_lines(grout, 8, 1)
        .v_lines(grout, 8, 1)
}

fn starry_ceiling() -> Canvas {
    let star = Color::hex(0xFFF9FC);
    Canvas::blank()
        .vgradient(0xE4D4F6, 0xD8C6EE)
        .paint(move |u, v, c| {
            if hash2(u as i32, v as i32) % 23 == 0 {
                star
            } else {
                c
            }
        })
}

fn main() -> std::io::Result<()> {
    let theme = ThemeSpec::new("Neko")
        .wall(cat_face_wall())
        .accent(hearts_accent())
        .floor(cafe_floor())
        .ceiling(starry_ceiling())
        .sky(0xD9C7F2, 0xFFD2C2) // lavande -> peche, ciel kawaii
        .fog(0xFFE2EE, 0.75);

    let built = theme.build();

    std::fs::create_dir_all("out")?;
    built.wall_image(8).save("out/neko_wall.png").expect("wall png");
    built.accent_image(8).save("out/neko_accent.png").expect("accent png");
    built.floor_image(8).save("out/neko_floor.png").expect("floor png");
    built.ceiling_image(8).save("out/neko_ceiling.png").expect("ceiling png");
    built.mockup(256, 192).save("out/neko_mockup.png").expect("mockup png");
    std::fs::write("out/neko.cpp", built.to_cpp("Neko"))?;

    println!(
        "Theme '{}' genere : {} couleurs dans la palette partagee.",
        built.name,
        built.palette.len()
    );
    println!("Apercus PNG + bloc C++ ecrits dans out/");

    Ok(())
}
