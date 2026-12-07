//! GTK4 + GStreamer port of `uda-welcome`: parses `configuration.xml` slides,
//! renders 370x280 image/video + 355x280 text, and manages `~/.config/autostart/uda-welcome.desktop`.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, HeaderBar, Label,
    Orientation, Picture, ScrolledWindow, Video,
};
use molinux_core::{apply_molinux_css, ensure_config_dir, resolve_asset};
use molinux_ui::show_molinux_about;
use quick_xml::Reader;
use quick_xml::events::Event;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct WelcomePage {
    pub paragraphs: Vec<String>,
    pub media: String,
}

/// Parse `<configuration><page><text><paragraph>...</paragraph></text><data>...</data></page></configuration>`.
pub fn parse_configuration_xml(xml: &str) -> Vec<WelcomePage> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut pages = Vec::new();
    let mut cur_paras: Vec<String> = Vec::new();
    let mut cur_media = String::new();
    let mut in_paragraph = false;
    let mut in_data = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"page" => {
                    cur_paras.clear();
                    cur_media.clear();
                }
                b"paragraph" => in_paragraph = true,
                b"data" => in_data = true,
                _ => {}
            },
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                b"page" => {
                    if !cur_paras.is_empty() || !cur_media.is_empty() {
                        pages.push(WelcomePage {
                            paragraphs: cur_paras.clone(),
                            media: cur_media.clone(),
                        });
                    }
                }
                b"paragraph" => in_paragraph = false,
                b"data" => in_data = false,
                _ => {}
            },
            Ok(Event::Text(ref e)) => {
                if let Ok(txt) = e.decode() {
                    let t = txt.trim().to_string();
                    if !t.is_empty() {
                        if in_paragraph {
                            cur_paras.push(t);
                        } else if in_data {
                            cur_media = t;
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    pages
}

fn load_welcome_pages() -> Vec<WelcomePage> {
    if let Some(p) = resolve_asset(&[
        "/usr/share/uda-welcome/data/configuration.xml",
        "packaging/molinux-artwork-2026/welcome-slides/configuration.xml",
        "assets/uda-welcome/data/configuration.xml",
    ]) {
        if let Ok(xml) = fs::read_to_string(&p) {
            let parsed = parse_configuration_xml(&xml);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    vec![WelcomePage {
        paragraphs: vec!["Bienvenido a Molinux 7.0 «Cervantes» — Edición Comunitaria Educativa (GPL-3.0).".to_string()],
        media: String::new(),
    }]
}

fn resolve_media(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let sys_img = format!("/usr/share/uda-welcome/images/{name}");
    let dev_2026 = format!("packaging/molinux-artwork-2026/welcome-slides/images/{name}");
    let dev_img = format!("assets/uda-welcome/images/{name}");
    let sys_vid = format!("/usr/share/uda-welcome/video/{name}");
    let dev_vid = format!("assets/uda-welcome/video/{name}");
    let sys_data = format!("/usr/share/uda-welcome/data/{name}");
    let dev_data = format!("assets/uda-welcome/data/{name}");
    let sys_logo = format!("/usr/share/molinux-artwork/home/{name}");
    let dev_logo = "assets/molinux-artwork/home/logo_molinux.png";
    let fallback_img = "/usr/share/uda-welcome/images/slide_01_intro.png";
    resolve_asset(&[
        &sys_img,
        &dev_2026,
        &dev_img,
        &sys_vid,
        &dev_vid,
        &sys_data,
        &dev_data,
        &sys_logo,
        fallback_img,
        dev_logo,
    ])
}

fn autostart_file() -> Option<PathBuf> {
    ensure_config_dir("autostart")
        .ok()
        .map(|d| d.join("uda-welcome.desktop"))
}

fn build_ui(app: &Application) {
    let _ = gstreamer::init();
    apply_molinux_css();

    let pages = Rc::new(load_welcome_pages());
    let index = Rc::new(RefCell::new(0_usize));

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Bienvenido a Molinux 7.0 «Cervantes»")
        .default_width(800)
        .default_height(460)
        .resizable(false)
        .build();

    let header = HeaderBar::new();
    let about_btn = Button::with_label("Créditos");
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 10);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_margin_start(14);
    root.set_margin_end(14);

    // Top banner / logo matching `uda-welcome.glade`
    let banner = GtkBox::new(Orientation::Horizontal, 12);
    banner.add_css_class("molinux-banner");
    if let Some(logo) = resolve_asset(&[
        "/usr/share/pixmaps/distributor-logo.png",
        "/usr/share/icons/hicolor/256x256/apps/distributor-logo.png",
        "/usr/share/uda-welcome/images/logo.png",
        "assets/uda-welcome/images/logo.png",
    ]) {
        let pic = Picture::for_file(&gtk4::gio::File::for_path(logo));
        pic.set_size_request(44, 44);
        pic.set_can_shrink(true);
        banner.append(&pic);
    }
    let banner_lbl = Label::new(Some(
        "Molinux 7.0 «Cervantes» · Edición Comunitaria (Castilla-La Mancha)",
    ));
    banner_lbl.set_hexpand(true);
    banner_lbl.set_halign(Align::Start);
    banner.append(&banner_lbl);
    root.append(&banner);

    // Main split matching 370x280 media + 355x280 scrolled text
    let content = GtkBox::new(Orientation::Horizontal, 12);
    content.set_vexpand(true);

    let media_holder = GtkBox::new(Orientation::Vertical, 0);
    media_holder.set_size_request(370, 280);
    media_holder.add_css_class("molinux-card");

    let text_lbl = Label::new(None);
    text_lbl.set_wrap(true);
    text_lbl.set_halign(Align::Start);
    text_lbl.set_valign(Align::Start);
    let text_sw = ScrolledWindow::builder()
        .child(&text_lbl)
        .min_content_width(355)
        .min_content_height(280)
        .hexpand(true)
        .vexpand(true)
        .build();
    text_sw.add_css_class("molinux-card");

    content.append(&media_holder);
    content.append(&text_sw);
    root.append(&content);

    // Footer controls matching checkbutton1 + Atrás / Adelante
    let footer = GtkBox::new(Orientation::Horizontal, 8);
    let show_again_cb = CheckButton::with_label("Volver a mostrar este mensaje");
    let has_autostart = autostart_file().map(|p| p.exists()).unwrap_or(true);
    show_again_cb.set_active(has_autostart);
    let page_lbl = Label::new(None);
    page_lbl.set_hexpand(true);
    page_lbl.set_halign(Align::Center);
    let back_btn = Button::with_label("Atrás");
    let next_btn = Button::with_label("Adelante");
    next_btn.add_css_class("molinux-accent");
    let edu_btn = Button::with_label("Abrir EducamosCLM");
    let docs_btn = Button::with_label("Manuales");

    footer.append(&show_again_cb);
    footer.append(&page_lbl);
    footer.append(&docs_btn);
    footer.append(&edu_btn);
    footer.append(&back_btn);
    footer.append(&next_btn);
    root.append(&footer);

    win.set_child(Some(&root));

    let render_slide = {
        let pages = pages.clone();
        let index = index.clone();
        let media_holder = media_holder.clone();
        let text_lbl = text_lbl.clone();
        let page_lbl = page_lbl.clone();
        let back_btn = back_btn.clone();
        let next_btn = next_btn.clone();
        Rc::new(move || {
            let idx = *index.borrow();
            let page = &pages[idx];
            text_lbl.set_text(&page.paragraphs.join("\n\n"));
            page_lbl.set_text(&format!("Página {} de {}", idx + 1, pages.len()));
            back_btn.set_sensitive(idx > 0);
            next_btn.set_label(if idx + 1 >= pages.len() {
                "Cerrar"
            } else {
                "Adelante"
            });

            while let Some(c) = media_holder.first_child() {
                media_holder.remove(&c);
            }
            if let Some(mpath) = resolve_media(&page.media) {
                let ext = Path::new(&mpath)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if matches!(ext.as_str(), "ogg" | "ogv" | "mp4" | "webm" | "avi") {
                    let vid = Video::for_file(Some(&gtk4::gio::File::for_path(&mpath)));
                    vid.set_autoplay(true);
                    vid.set_loop(true);
                    vid.set_vexpand(true);
                    media_holder.append(&vid);
                } else {
                    let pic = Picture::for_file(&gtk4::gio::File::for_path(&mpath));
                    pic.set_can_shrink(true);
                    pic.set_vexpand(true);
                    media_holder.append(&pic);
                }
            } else {
                let l = Label::new(Some("Molinux Edu 2026"));
                l.set_vexpand(true);
                media_holder.append(&l);
            }
        })
    };
    render_slide();

    {
        let index = index.clone();
        let render = render_slide.clone();
        back_btn.connect_clicked(move |_| {
            let mut i = index.borrow_mut();
            if *i > 0 {
                *i -= 1;
            }
            drop(i);
            render();
        });
    }
    {
        let index = index.clone();
        let pages = pages.clone();
        let render = render_slide.clone();
        let w = win.clone();
        next_btn.connect_clicked(move |_| {
            let mut i = index.borrow_mut();
            if *i + 1 >= pages.len() {
                w.close();
                return;
            }
            *i += 1;
            drop(i);
            render();
        });
    }
    {
        let cb = show_again_cb.clone();
        win.connect_close_request(move |_| {
            if !cb.is_active() {
                if let Some(p) = autostart_file() {
                    let _ = fs::remove_file(p);
                }
            }
            glib::Propagation::Proceed
        });
    }
    docs_btn.connect_clicked(|_| {
        let target = "file:///usr/share/molinux-artwork/home/index.html";
        let _ = std::process::Command::new("firefox")
            .args(["--new-tab", target])
            .spawn()
            .or_else(|_| std::process::Command::new("xdg-open").arg(target).spawn());
    });
    edu_btn.connect_clicked(|_| {
        let url = "https://educacion.castillalamancha.es/educamosclm";
        let _ = std::process::Command::new("firefox")
            .args(["--new-tab", url])
            .spawn()
            .or_else(|_| std::process::Command::new("xdg-open").arg(url).spawn());
    });
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Bienvenida Molinux 7.0 «Cervantes»",
                "7.0 «Cervantes»",
                "Asistente interactivo de bienvenida de Molinux Educación Comunitario (Ubuntu 26.04 LTS · GNOME 50).",
                &[
                    "Edición Comunitaria GPL-3.0: oneypi (oypi)",
                    "Homenaje a Proyecto UDA y Molinux histórico (1.0–6.2)",
                ],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.uda-welcome")
        .build();
    app.connect_activate(build_ui);
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_configuration_xml() {
        let pages = load_welcome_pages();
        assert!(
            pages.len() >= 10,
            "Expected >=10 welcome slides, got {}",
            pages.len()
        );
    }
}
