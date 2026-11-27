//! Traduit un `BuiltTheme` en bloc de code C++ prêt à coller dans
//! `Engine::generateTextures()` du patch `numverse-epsilon.patch`.
//!
//! Le bloc généré suit exactement la structure déjà utilisée par les
//! thèmes d'origine (Synthwave, Matrix, etc.) : remplissage de `p[]`
//! (palette), puis des tableaux `wall`/`accent`/`m_floor`/`m_ceiling`,
//! puis du dégradé de ciel `m_skyRows`.

use crate::canvas::TEX;
use crate::theme::BuiltTheme;

impl BuiltTheme {
    /// Génère le `case Theme::<theme_enum_name>: { ... }` à coller dans
    /// `Engine::generateTextures()`, juste avant le `default:` existant.
    ///
    /// `theme_enum_name` doit être le nom que vous ajoutez à l'enum
    /// `Theme` (par exemple `"Aurora"`), avant `NumberOfThemes`.
    pub fn to_cpp(&self, theme_enum_name: &str) -> String {
        let n = theme_enum_name;
        let mut s = String::new();

        s += &format!("    case Theme::{n}: {{\n");
        s += "      // Genere par numverse-themes (Rust) - voir https://github.com/Antitic/numverse-themes\n";

        for (i, c) in self.palette.iter().enumerate() {
            s += &format!(
                "      p[{i}] = KDColor::RGB888({}, {}, {});\n",
                c.r, c.g, c.b
            );
        }

        s += &format!(
            "      m_fog = rgb(0x{:02X}{:02X}{:02X});\n",
            self.fog.r, self.fog.g, self.fog.b
        );
        s += &format!("      m_fogK = {:.2}f;\n", self.fog_density);
        if self.has_ceiling {
            s += "      m_hasCeiling = true;\n";
        }

        s += &format!(
            "      static constexpr uint8_t k_{n}Wall[{sz}] = {{{v}}};\n",
            sz = TEX * TEX,
            v = fmt_bytes(&self.wall_idx)
        );
        s += &format!(
            "      static constexpr uint8_t k_{n}Accent[{sz}] = {{{v}}};\n",
            sz = TEX * TEX,
            v = fmt_bytes(&self.accent_idx)
        );
        s += &format!(
            "      static constexpr uint8_t k_{n}Floor[{sz}] = {{{v}}};\n",
            sz = TEX * TEX,
            v = fmt_bytes(&self.floor_idx)
        );
        if self.has_ceiling {
            s += &format!(
                "      static constexpr uint8_t k_{n}Ceiling[{sz}] = {{{v}}};\n",
                sz = TEX * TEX,
                v = fmt_bytes(&self.ceiling_idx)
            );
        }

        s += "      for (int i = 0; i < k_tex * k_tex; i++) {\n";
        s += &format!("        wall[i] = k_{n}Wall[i];\n");
        s += &format!("        accent[i] = k_{n}Accent[i];\n");
        s += &format!("        m_floor[i] = k_{n}Floor[i];\n");
        if self.has_ceiling {
            s += &format!("        m_ceiling[i] = k_{n}Ceiling[i];\n");
        }
        s += "      }\n";

        s += "      for (int y = 0; y < k_screenHeight; y++) {\n";
        s += &format!(
            "        m_skyRows[y] = lerp(0x{:02X}{:02X}{:02X}, 0x{:02X}{:02X}{:02X}, y, k_screenHeight);\n",
            self.sky_top.r, self.sky_top.g, self.sky_top.b,
            self.sky_bottom.r, self.sky_bottom.g, self.sky_bottom.b
        );
        s += "      }\n";
        s += "      break;\n";
        s += "    }\n";
        s
    }

    /// La ligne à ajouter dans `enum class Theme { ... }`, juste avant
    /// `NumberOfThemes`.
    pub fn enum_entry(theme_enum_name: &str) -> String {
        format!("  {theme_enum_name},\n")
    }
}

fn fmt_bytes(v: &[u8]) -> String {
    v.iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use crate::theme::ThemeSpec;

    #[test]
    fn generates_a_case_block() {
        let built = ThemeSpec::new("Aurora").build();
        let cpp = built.to_cpp("Aurora");
        assert!(cpp.contains("case Theme::Aurora"));
        assert!(cpp.contains("k_AuroraWall"));
        assert!(cpp.contains("break;"));
    }

    #[test]
    fn omits_ceiling_when_absent() {
        let built = ThemeSpec::new("Flat").build();
        let cpp = built.to_cpp("Flat");
        assert!(!cpp.contains("m_hasCeiling"));
        assert!(!cpp.contains("k_FlatCeiling"));
    }
}
