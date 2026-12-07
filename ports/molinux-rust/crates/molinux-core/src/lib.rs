//! Institutional identity, shared paths, credits registry, EducamosCLM URLs,
//! and GTK4 Merlín theming shared across all MoLinux 2026 Rust applications.

use std::path::{Path, PathBuf};

/// Official institutional EducamosCLM / JCCM portal destinations.
pub struct PortalLink {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

/// Verified live EducamosCLM, JCCM educational portals, and local offline student documentation.
pub const EDUCAMOS_PORTALS: &[PortalLink] = &[
    PortalLink {
        id: "educamosclm",
        title: "EducamosCLM — Portal Educativo Unificado",
        subtitle: "Acceso directo al portal público de la JCCM para familias, alumnado y docentes (Cl@ve, DNIe y credenciales)",
        url: "https://educacion.castillalamancha.es/educamosclm",
    },
    PortalLink {
        id: "educacion-clm",
        title: "Portal de Educación de Castilla-La Mancha",
        subtitle: "Consejería de Educación, Cultura y Deportes (JCCM)",
        url: "https://educacion.castillalamancha.es/",
    },
    PortalLink {
        id: "jccm",
        title: "Junta de Comunidades de Castilla-La Mancha",
        subtitle: "Sede y servicios públicos de Castilla-La Mancha",
        url: "https://www.castillalamancha.es/",
    },
    PortalLink {
        id: "guia-estudiante",
        title: "Guía del Alumnado (Offline)",
        subtitle: "EducamosCLM, robótica, programación, diseño gráfico y ciberseguridad básica",
        url: "file:///usr/share/molinux-docs/html/guia-estudiante.html",
    },
    PortalLink {
        id: "manual-profesorado",
        title: "Manual del Profesorado (Offline)",
        subtitle: "Pizarra OpenBoard, VokoscreenNG, TCOS NG, DNIe, certificados FNMT y AutoFirma",
        url: "file:///usr/share/molinux-docs/html/manual-profesorado.html",
    },
    PortalLink {
        id: "manual-direccion",
        title: "Manual de Dirección y Responsables TIC (Offline)",
        subtitle: "Molinux Fleet (clonado/MAC/Wi-Fi), seguridad escolar, cortafuegos y modo protegido",
        url: "file:///usr/share/molinux-docs/html/manual-direccion-tic.html",
    },
    PortalLink {
        id: "recetas",
        title: "Manual y Recetas Clásicas de Molinux",
        subtitle: "Documentación histórica adaptada y guías prácticas locales",
        url: "file:///usr/share/molinux-docs/html/recipes.html",
    },
];

/// Historical Molinux development team from `about-molinux.xml` and ISO changelogs.
pub const ORIGINAL_TEAM_MERLIN: &[&str] = &[
    "David Gil (dgil@molinux.info)",
    "Miguel Ángel Durán (maduran@molinux.info)",
    "José Emiliano Gómez (jegomez@molinux.info)",
    "Rodrigo García de Blas Díaz (rgarcia@molinux.info)",
];

/// Previous core Molinux developers preserved in `about-molinux.xml`.
pub const PREVIOUS_DEVELOPERS: &[&str] = &[
    "Julio Gómez Belmonte (julio@molinux.info)",
    "Emilio Jiménez (ejimenez@molinux.info)",
    "Ángel Alonso (aalonso@molinux.info)",
    "Fernando Sancho (fsancho@molinux.info)",
    "Álvaro Sánchez (asanchez@molinux.info)",
];

/// Institutional and upstream credits preserved from the ISO.
pub const INSTITUTIONAL_CREDITS: &[(&str, &str)] = &[
    (
        "oneypi (oypi · github.com/oypi/MoLinux) — Renovación Comunitaria 2026 (GPL-3.0)",
        "Mantenimiento independiente de Molinux 7.0 «Cervantes» sobre Ubuntu 26.04 LTS sin afiliación oficial con la JCCM.",
    ),
    (
        "Junta de Comunidades de Castilla-La Mancha (JCCM)",
        "Impulso institucional del Proyecto Molinux histórico (2004–2011) y actual portal público EducamosCLM.",
    ),
    (
        "Colaboración histórica regional (documentación original preservada)",
        "Autores y coordinadores originales de guías, traducciones y herramientas base.",
    ),
    (
        "Proyecto UDA / Junta de Andalucía (Guadalinex)",
        "Componentes compartidos: uda-welcome, mount-systray, nanny y base instalador.",
    ),
    (
        "Mario Izquierdo (mariodebian) — Proyecto TCOS / MaX",
        "Suite de aula TCOS (tcosmonitor, tcosconfig, tcos-configurator, initramfs-tools-tcos).",
    ),
    (
        "Equipo técnico Hispafuentes y Comunidad Molinux",
        "Pruebas beta, empaquetado de aplicaciones y soporte comunitario.",
    ),
    (
        "Autores upstream de software educativo",
        "Alfredo Casademunt (i2e), David Bryant (geg), Aaron Lehmann (gtkgraph), Phillip Compton (gonvert), John Lindal (Leibnitz), Hilaire Fernandes (Dr. Geo), Michael J. Gourlay & A. C. G. Mennucci (Xmorph/GtkMorph), Jean-Pierre Demailly & John Mackin (Sunclock), Immanuel Halupczok & Mark Weyer (Cuyo), zylk.net (Sinadura), Charles B. Cossé (CrosswordBuilder), Half-Baked Software (Hot Potatoes).",
    ),
];

/// Clean 2026 Molinux CSS accent classes designed to harmonize cleanly with GNOME Libadwaita & Yaru.
pub const MOLINO_GTK4_CSS: &str = r#"
.molinux-card {
    background-color: @card_bg_color;
    border: 1px solid alpha(@borders, 0.75);
    border-radius: 12px;
    padding: 14px;
}
.molinux-accent {
    background-image: none;
    background-color: #8f1a33;
    color: #ffffff;
    border-radius: 8px;
    padding: 7px 14px;
    font-weight: 600;
}
.molinux-accent:hover {
    background-color: #741227;
}
.molinux-banner {
    background: linear-gradient(135deg, #4f0c1a 0%, #8f1a33 65%, #b53f2f 100%);
    color: #ffffff;
    border-radius: 14px;
    padding: 18px 22px;
}
.molinux-banner label {
    color: #ffffff;
}
.molinux-badge-ok {
    background-color: #dcfce7;
    color: #166534;
    border-radius: 99px;
    padding: 3px 10px;
    font-weight: 700;
}
.molinux-badge-warn {
    background-color: #fef3c7;
    color: #92400e;
    border-radius: 99px;
    padding: 3px 10px;
    font-weight: 700;
}
.molinux-tape {
    font-family: monospace;
    font-size: 13px;
}
"#;

/// Install the MoLinux Merlín CSS provider on the default GDK display (idempotent for UI apps).
pub fn apply_molinux_css() {
    if let Some(display) = gtk4::gdk::Display::default() {
        let provider = gtk4::CssProvider::new();
        provider.load_from_string(MOLINO_GTK4_CSS);
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// Return the current user's home directory.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Return `$XDG_CONFIG_HOME/<app>` (or `~/.config/<app>`), creating it if needed.
pub fn ensure_config_dir(app: &str) -> std::io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"));
    let dir = base.join(app);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Resolve an asset across installed `/usr/share/...` paths and workspace `assets/...` paths.
pub fn resolve_asset(candidates: &[&str]) -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![PathBuf::new()];
    if let Ok(root) = std::env::var("MOLINUX_ASSETS_DIR") {
        roots.push(PathBuf::from(root));
    }
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(5) {
            roots.push(anc.to_path_buf());
            roots.push(anc.join("assets"));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for anc in dir.ancestors().take(5) {
                roots.push(anc.to_path_buf());
                roots.push(anc.join("assets"));
            }
        }
    }

    for rel in candidates {
        let p = Path::new(rel);
        if p.is_absolute() && p.exists() {
            return Some(p.to_path_buf());
        }
        let clean = rel.trim_start_matches('/');
        for r in &roots {
            let cand = r.join(clean);
            if cand.exists() {
                return Some(cand);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn educamos_urls_use_official_clm_domains() {
        assert!(!EDUCAMOS_PORTALS.is_empty());
        for p in EDUCAMOS_PORTALS {
            assert!(
                (p.url.starts_with("https://") && p.url.contains(".castillalamancha.es"))
                    || p.url.starts_with("file:///usr/share/molinux-docs/"),
                "Unexpected portal URL: {}",
                p.url
            );
        }
    }

    #[test]
    fn credits_include_jccm_and_merlin_authors() {
        assert_eq!(ORIGINAL_TEAM_MERLIN.len(), 4);
        assert!(INSTITUTIONAL_CREDITS.iter().any(|(k, _)| k.contains("JCCM")));
        assert!(INSTITUTIONAL_CREDITS.iter().any(|(k, _)| k.contains("histórica")));
        assert!(INSTITUTIONAL_CREDITS.iter().any(|(k, _)| k.contains("TCOS")));
    }

    #[test]
    fn resolve_asset_finds_existing_file() {
        let found = resolve_asset(&["Cargo.toml", "assets/apps/gonvert/gonvert_units.json"]);
        assert!(found.is_some());
    }
}
