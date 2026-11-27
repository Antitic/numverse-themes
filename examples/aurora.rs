//! Exemple complet : dessine un thème "Aurora" de zéro, exporte des
//! aperçus PNG et le bloc de code C++ à coller dans NUMVERSE.
//!
//! Lancer avec : `cargo run --example aurora`

use numverse_themes::{Canvas, ThemeSpec};

fn main() -> std::io::Result<()> {
    let wall = Canvas::blank()
        .vgradient(0x0E041C, 0x4A1A72)
        .h_lines(0x22E6FF, 11, 1)
        .noise(0x1A0A2E, 0x241244, 7);

    let accent = Canvas::blank()
        .checker(0xFF3CAC, 0x2A0C34, 4)
        .border(0xFFD84A, 1);

    let floor = Canvas::blank()
        .vgradient(0x04010A, 0x1E0838)
        .noise(0x04010A, 0x120428, 99);

    let ceiling = Canvas::blank().fill(0x08020F);

    let theme = ThemeSpec::new("Aurora")
        .wall(wall)
        .accent(accent)
        .floor(floor)
        .ceiling(ceiling)
        .sky(0x07021A, 0xFF6A3D)
        .fog(0x1E0830, 0.7)
        .max_colors(48);

    let built = theme.build();

    std::fs::create_dir_all("out")?;
    built.wall_image(8).save("out/aurora_wall.png").expect("wall png");
    built.accent_image(8).save("out/aurora_accent.png").expect("accent png");
    built.floor_image(8).save("out/aurora_floor.png").expect("floor png");
    built.ceiling_image(8).save("out/aurora_ceiling.png").expect("ceiling png");
    built.mockup(256, 192).save("out/aurora_mockup.png").expect("mockup png");
    std::fs::write("out/aurora.cpp", built.to_cpp("Aurora"))?;

    println!(
        "Theme '{}' genere : {} couleurs dans la palette partagee.",
        built.name,
        built.palette.len()
    );
    println!("Apercus PNG + bloc C++ ecrits dans out/");
    println!();
    println!("Pour l'integrer a NUMVERSE :");
    println!("1. Ajoutez `Aurora,` dans `enum class Theme` (avant NumberOfThemes).");
    println!("2. Collez le contenu de out/aurora.cpp dans Engine::generateTextures(),");
    println!("   juste avant le `default:` existant.");

    Ok(())
}
