//! Site-Specific Browser (SSB) in Rust + GTK4 + WebKitGTK 6 for EducamosCLM portals,
//! local Molinux Documentation Hub, and CrosswordBuilder offline web app.

use clap::Parser;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, DropDown, Entry, HeaderBar, Label,
    Orientation, StringList,
};
use molinux_core::{EDUCAMOS_PORTALS, apply_molinux_css, resolve_asset};
use molinux_ui::show_molinux_about;
use std::path::PathBuf;
use webkit6::prelude::*;
use webkit6::{NetworkSession, Settings, WebView};

#[derive(Parser, Debug, Clone)]
#[command(name = "molinux-webapp", about = "Lanzador Web Integrado EducamosCLM y Molinux")]
struct Cli {
    #[arg(long, help = "ID del portal (educamosclm, educacion-clm, jccm, guia-estudiante, recetas, crossword, home)")]
    portal: Option<String>,
    #[arg(long, help = "URL directa a abrir")]
    url: Option<String>,
    #[arg(long, help = "Título de la ventana")]
    title: Option<String>,
    #[arg(long, default_value = "educamosclm", help = "Perfil de cookies/sesión")]
    profile: String,
}

fn resolve_initial_target(cli: &Cli) -> (String, String) {
    if let Some(u) = &cli.url {
        return (
            cli.title
                .clone()
                .unwrap_or_else(|| "Molinux WebApp".to_string()),
            u.clone(),
        );
    }
    if let Some(pid) = &cli.portal {
        if pid == "crossword" {
            if let Some(xw) = resolve_asset(&[
                "/usr/share/molinux/crosswordbuilder/xw.html",
                "/usr/games/crosswordbuilder/xw.html",
                "ports/crosswordbuilder-web/xw.html",
            ]) {
                return (
                    "CrosswordBuilder — Molinux Edu".to_string(),
                    format!("file://{}", xw.display()),
                );
            }
        }
        if pid == "home" {
            if let Some(idx) = resolve_asset(&[
                "/usr/share/molinux-artwork/home/index.html",
                "assets/molinux-artwork/home/index.html",
            ]) {
                return (
                    "Inicio Molinux — Castilla-La Mancha".to_string(),
                    format!("file://{}", idx.display()),
                );
            }
        }
        if pid == "guia-estudiante" {
            if let Some(doc) = resolve_asset(&[
                "/usr/share/molinux-artwork/home/docs/guia-estudiante.html",
                "/usr/share/molinux-docs/html/guia-estudiante.html",
                "assets/molinux-docs/html/guia-estudiante.html",
            ]) {
                return (
                    "Guía del Estudiante — Molinux 7.0".to_string(),
                    format!("file://{}", doc.display()),
                );
            }
        }
        if pid == "manual-profesorado" {
            if let Some(doc) = resolve_asset(&[
                "/usr/share/molinux-artwork/home/docs/manual-profesorado.html",
                "/usr/share/molinux-docs/html/manual-profesorado.html",
            ]) {
                return (
                    "Manual del Profesorado — Molinux 7.0".to_string(),
                    format!("file://{}", doc.display()),
                );
            }
        }
        if pid == "manual-direccion" {
            if let Some(doc) = resolve_asset(&[
                "/usr/share/molinux-artwork/home/docs/manual-direccion-tic.html",
                "/usr/share/molinux-docs/html/manual-direccion-tic.html",
            ]) {
                return (
                    "Manual de Dirección y TIC — Molinux 7.0".to_string(),
                    format!("file://{}", doc.display()),
                );
            }
        }
        if let Some(found) = EDUCAMOS_PORTALS.iter().find(|p| p.id == pid) {
            return (found.title.to_string(), found.url.to_string());
        }
    }
    (
        EDUCAMOS_PORTALS[0].title.to_string(),
        EDUCAMOS_PORTALS[0].url.to_string(),
    )
}

fn session_dirs(profile: &str) -> (String, String) {
    let base = molinux_core::home_dir()
        .join(".local/share/molinux-webapps")
        .join(profile.replace(['/', '\\', '.'], "_"));
    let data = base.join("data");
    let cache = base.join("cache");
    let _ = std::fs::create_dir_all(&data);
    let _ = std::fs::create_dir_all(&cache);
    (
        data.to_string_lossy().to_string(),
        cache.to_string_lossy().to_string(),
    )
}

fn build_ui(app: &Application, cli: Cli) {
    apply_molinux_css();
    let (init_title, init_url) = resolve_initial_target(&cli);

    let win = ApplicationWindow::builder()
        .application(app)
        .title(&init_title)
        .default_width(1140)
        .default_height(740)
        .build();
    win.add_css_class("molinux-app");

    let (data_dir, cache_dir) = session_dirs(&cli.profile);
    let net_session = NetworkSession::new(Some(&data_dir), Some(&cache_dir));
    let settings = Settings::builder()
        .enable_javascript(true)
        .enable_smooth_scrolling(true)
        .allow_file_access_from_file_urls(true)
        .allow_universal_access_from_file_urls(false)
        .build();

    let webview = WebView::builder()
        .network_session(&net_session)
        .settings(&settings)
        .hexpand(true)
        .vexpand(true)
        .build();

    // Header & quick portal switcher
    let header = HeaderBar::new();
    let back_btn = Button::from_icon_name("go-previous-symbolic");
    let fwd_btn = Button::from_icon_name("go-next-symbolic");
    let reload_btn = Button::from_icon_name("view-refresh-symbolic");
    let home_btn = Button::from_icon_name("go-home-symbolic");

    let mut portal_labels: Vec<&str> = EDUCAMOS_PORTALS.iter().map(|p| p.title).collect();
    portal_labels.push("Página de Inicio Molinux (Local)");
    let portal_dd = DropDown::new(
        Some(StringList::new(&portal_labels)),
        None::<gtk4::Expression>,
    );

    let url_bar = Entry::builder().text(&init_url).hexpand(true).build();
    let ext_btn = Button::with_label("Abrir en Firefox");
    let about_btn = Button::with_label("Acerca de");

    header.pack_start(&back_btn);
    header.pack_start(&fwd_btn);
    header.pack_start(&reload_btn);
    header.pack_start(&home_btn);
    header.pack_start(&portal_dd);
    header.pack_end(&about_btn);
    header.pack_end(&ext_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 0);
    let nav_strip = GtkBox::new(Orientation::Horizontal, 6);
    nav_strip.set_margin_top(4);
    nav_strip.set_margin_bottom(4);
    nav_strip.set_margin_start(8);
    nav_strip.set_margin_end(8);
    let sec_lbl = Label::new(Some("Sesión aislada JCCM / EducamosCLM"));
    nav_strip.append(&sec_lbl);
    nav_strip.append(&url_bar);

    root.append(&nav_strip);
    root.append(&webview);
    win.set_child(Some(&root));

    webview.load_uri(&init_url);

    {
        let wv = webview.clone();
        back_btn.connect_clicked(move |_| wv.go_back());
    }
    {
        let wv = webview.clone();
        fwd_btn.connect_clicked(move |_| wv.go_forward());
    }
    {
        let wv = webview.clone();
        reload_btn.connect_clicked(move |_| wv.reload());
    }
    {
        let wv = webview.clone();
        let u = init_url.clone();
        home_btn.connect_clicked(move |_| wv.load_uri(&u));
    }
    {
        let wv = webview.clone();
        url_bar.connect_activate(move |e| {
            let mut u = e.text().trim().to_string();
            if !u.contains("://") {
                u = format!("https://{u}");
            }
            wv.load_uri(&u);
        });
    }
    {
        let wv = webview.clone();
        let win_c = win.clone();
        portal_dd.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(p) = EDUCAMOS_PORTALS.get(idx) {
                win_c.set_title(Some(p.title));
                wv.load_uri(p.url);
            } else if let Some(local) = resolve_asset(&[
                "/usr/share/molinux-artwork/home/index.html",
                "assets/molinux-artwork/home/index.html",
            ]) {
                let path: PathBuf = local;
                wv.load_uri(&format!("file://{}", path.display()));
            }
        });
    }
    {
        let ub = url_bar.clone();
        webview.connect_uri_notify(move |wv| {
            if let Some(uri) = wv.uri() {
                ub.set_text(&uri);
            }
        });
    }
    {
        let ub = url_bar.clone();
        ext_btn.connect_clicked(move |_| {
            let _ = std::process::Command::new("xdg-open")
                .arg(ub.text().as_str())
                .spawn();
        });
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Integración EducamosCLM — Molinux",
                "2026.6.2",
                "Navegador dedicado WebKitGTK6 para EducamosCLM, Secretaría Virtual, Aulas Virtuales y documentación.",
                &["Proyecto Molinux Revival 2026 (JCCM / Castilla-La Mancha)"],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    unsafe {
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
    let cli = Cli::parse();
    let app = Application::builder()
        .application_id("org.molinux.webapp")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let c = cli.clone();
    app.connect_activate(move |a| build_ui(a, c.clone()));
    // Run empty args so GTK Application doesn't reject our clap flags
    let empty: [&str; 0] = [];
    app.run_with_args(&empty)
}
