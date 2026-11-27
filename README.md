# numverse-themes

Librairie Rust pour créer **facilement** des thèmes ("réalités") pour
[NUMVERSE](https://github.com/derim00/numverse), le mod qui remplace l'écran
d'accueil des calculatrices NumWorks (n0110 / n0115 / n0120) par un monde en
3D façon raycasting.

NUMVERSE ne propose pas de système de thèmes personnalisés : ses 6 "réalités"
(Synthwave, Liminal, Matrix, Abysse, Cahier, Arc-en-ciel) sont générées texel
par texel directement dans le C++ du moteur, avec des modulos et du bruit
écrits à la main. Cette librairie ne modifie pas NUMVERSE : elle vous permet
de **dessiner votre propre thème en Rust**, avec une API bien plus simple,
puis génère le code C++ à coller dans le patch.

## Installation

```toml
[dependencies]
numverse-themes = "0.1"
```

## Utilisation

Une texture, c'est une grille de 32x32 texels. On la construit en chaînant
des motifs sur un `Canvas` :

```rust
use numverse_themes::{Canvas, ThemeSpec};

let wall = Canvas::blank()
    .vgradient(0x0E041C, 0x4A1A72) // dégradé violet nuit -> mauve
    .h_lines(0x22E6FF, 11, 1)       // néon cyan toutes les 11 lignes
    .noise(0x1A0A2E, 0x241244, 7)  // grain pour casser la platitude
    .border(0x09090F, 1);           // contour sombre

let floor = Canvas::blank().vgradient(0x04010A, 0x1E0838);

let theme = ThemeSpec::new("Aurora")
    .wall(wall)
    .floor(floor)
    .sky(0x07021A, 0xFF6A3D)   // ciel : nuit en haut, orange à l'horizon
    .fog(0x1E0830, 0.7);        // couleur + densité du brouillard

let built = theme.build(); // quantifie tout sur une palette commune (<=64 couleurs)

// Aperçu PNG (nécessite la crate `image`, déjà incluse) :
built.wall_image(8).save("wall.png")?;
built.mockup(256, 192).save("mockup.png")?;

// Code C++ prêt à coller dans Engine::generateTextures() :
let cpp = built.to_cpp("Aurora");
```

Lancez un exemple complet :

```sh
cargo run --example aurora   # néon synthwave
cargo run --example neko     # chats chibi kawaii, DA rose pastel
```

Chaque exemple écrit dans `out/` : les 4 textures en PNG (mur, accent, sol,
plafond), un aperçu combiné `*_mockup.png`, et un `*.cpp` (le code à coller).

`examples/neko.rs` montre aussi comment dessiner une forme précise (tête de
chat, coeurs) avec `Canvas::paint`, au lieu des seuls motifs tout faits.

## Motifs disponibles sur `Canvas`

| Méthode | Effet |
|---|---|
| `fill(couleur)` | Couleur unie |
| `vgradient(haut, bas)` / `hgradient(gauche, droite)` | Dégradé linéaire |
| `checker(a, b, taille)` | Damier |
| `noise(a, b, seed)` | Bruit déterministe (même hash que le moteur d'origine) |
| `border(couleur, épaisseur)` | Bordure sur le contour |
| `h_lines` / `v_lines(couleur, période, largeur)` | Lignes répétées |
| `radial(cx, cy, rayon, couleur)` | Tache ronde |
| `waves(a, b, freq_u, freq_v)` | Ondulations sinusoïdales |
| `set(u, v, couleur)` | Un texel précis |
| `paint(\|u, v, couleur\| ...)` | Transformation libre, texel par texel |

Les méthodes se chaînent et s'appliquent dans l'ordre : chaque appel repeint
par-dessus le résultat précédent.

## Intégrer un thème dans NUMVERSE

1. Clonez `numverse` et ouvrez `patches/numverse-epsilon.patch`.
2. Ajoutez votre thème dans `enum class Theme { ... }`, juste avant
   `NumberOfThemes` — `BuiltTheme::enum_entry("Aurora")` vous donne la ligne
   exacte.
3. Collez le contenu de `out/aurora.cpp` dans `Engine::generateTextures()`,
   juste avant le `default:` existant.
4. Recompilez via le workflow `Build NUMVERSE` du dépôt NUMVERSE.

Cette librairie ne touche jamais au dépôt NUMVERSE lui-même : elle ne fait que
produire le fragment de code à coller à la main (le patch reste un travail
C++ volontaire, voir la discussion dans le README de NUMVERSE).

## Licence

MIT
