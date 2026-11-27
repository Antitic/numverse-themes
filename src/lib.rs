//! `numverse-themes` : crée facilement des thèmes ("réalités") pour
//! [NUMVERSE](https://github.com/derim00/numverse), le mod 3D pour
//! calculatrices NumWorks.
//!
//! Le moteur d'origine génère ses textures 32x32 à la main, texel par
//! texel, en C++, avec des modulos et des hash. Cette librairie fait la
//! même chose mais via une API déclarative en Rust :
//!
//! ```
//! use numverse_themes::{Canvas, ThemeSpec};
//!
//! let wall = Canvas::blank()
//!     .vgradient(0x0E041C, 0x4A1A72)
//!     .noise(0x1A0A2E, 0x241244, 7)
//!     .border(0x09090F, 1);
//!
//! let theme = ThemeSpec::new("Aurora")
//!     .wall(wall)
//!     .floor(Canvas::blank().vgradient(0x04010A, 0x1E0838))
//!     .sky(0x07021A, 0xFF6A3D)
//!     .fog(0x1E0830, 0.7);
//!
//! let built = theme.build();
//! assert!(!built.palette.is_empty());
//!
//! // Bloc de code C++ prêt à coller dans Engine::generateTextures() :
//! let _cpp = built.to_cpp("Aurora");
//! ```
//!
//! Activez les aperçus PNG via [`BuiltTheme::wall_image`],
//! [`BuiltTheme::mockup`], etc. (module [`preview`]).

pub mod canvas;
pub mod codegen;
pub mod color;
pub mod noise;
pub mod preview;
pub mod quantize;
pub mod theme;

pub use canvas::{Canvas, TEX};
pub use color::Color;
pub use quantize::{quantize, Quantized};
pub use theme::{BuiltTheme, ThemeSpec};
