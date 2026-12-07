//! Libadwaita + GTK4 institutional "Acerca de Molinux" window honoring `about-molinux.xml`
//! with JCCM narrative, historical team credits, and verified EducamosCLM / local doc links.

use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar, ViewStack, ViewSwitcherBar};
use gtk4::glib;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, Picture, ScrolledWindow};
use molinux_core::{EDUCAMOS_PORTALS, apply_molinux_css, resolve_asset};
use molinux_ui::build_credits_scroller;

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Acerca de Molinux 7.0 «Cervantes»")
        .default_width(760)
        .default_height(620)
        .build();

    let header = HeaderBar::new();
    let stack = ViewStack::new();
    let switcher = ViewSwitcherBar::new();
    switcher.set_stack(Some(&stack));
    switcher.set_reveal(true);

    // Page 1: Molinux Story
    let intro_box = GtkBox::new(Orientation::Vertical, 12);
    intro_box.set_margin_top(16);
    intro_box.set_margin_bottom(16);
    intro_box.set_margin_start(18);
    intro_box.set_margin_end(18);

    let hero = GtkBox::new(Orientation::Horizontal, 14);
    hero.add_css_class("molinux-banner");
    if let Some(logo) = resolve_asset(&[
        "/usr/share/molinux-artwork/home/logo_molinux.png",
        "assets/molinux-artwork/home/logo_molinux.png",
    ]) {
        let pic = Picture::for_file(&gtk4::gio::File::for_path(logo));
        pic.set_size_request(130, 56);
        hero.append(&pic);
    }
    let hero_txt = Label::new(None);
    hero_txt.set_markup(
        "<big><b>Molinux 7.0 «Cervantes» — Edición Comunitaria Educativa</b></big>\nBase Ubuntu 26.04 LTS (GNOME 50 · amd64) · Licencia GPL-3.0 · oneypi (oypi)",
    );
    hero_txt.set_wrap(true);
    hero_txt.set_halign(Align::Start);
    hero.append(&hero_txt);
    intro_box.append(&hero);

    let about_prose = [
        "Bienvenido a Molinux 7.0 «Cervantes»: un proyecto comunitario independiente de código abierto (GPL-3.0), mantenido por oneypi (oypi) en homenaje educativo al histórico Molinux de Castilla-La Mancha (sin afiliación oficial ni respaldo de la JCCM).",
        "Ofrece un escritorio GNOME 50 moderno, endurecimiento de seguridad escolar anti-malware, despliegue masivo de aulas y portátiles (molinux-fleet), herramientas docentes (OpenBoard, VokoscreenNG, TCOS NG) y compatibilidad con EducamosCLM y DNIe.",
        "Se preservan íntegros todos los autores, créditos históricos y recursos clásicos (2005–2011) junto con aplicaciones nativas reescritas en Rust.",
    ];
    for p in about_prose {
        let card = GtkBox::new(Orientation::Vertical, 4);
        card.add_css_class("molinux-card");
        let lbl = Label::new(Some(p));
        lbl.set_wrap(true);
        lbl.set_halign(Align::Start);
        card.append(&lbl);
        intro_box.append(&card);
    }

    let intro_sw = ScrolledWindow::builder()
        .child(&intro_box)
        .vexpand(true)
        .build();
    stack.add_titled_with_icon(&intro_sw, Some("about"), "Molinux", "computer-symbolic");

    // Page 2: Historical Credits & Authors
    let credits_sw = build_credits_scroller();
    stack.add_titled_with_icon(&credits_sw, Some("credits"), "Créditos y Autores", "system-help-symbolic");

    // Page 3: EducamosCLM Direct Access
    let clm_box = GtkBox::new(Orientation::Vertical, 10);
    clm_box.set_margin_top(14);
    clm_box.set_margin_bottom(14);
    clm_box.set_margin_start(16);
    clm_box.set_margin_end(16);
    for portal in EDUCAMOS_PORTALS {
        let card = GtkBox::new(Orientation::Horizontal, 10);
        card.add_css_class("molinux-card");
        let tbox = GtkBox::new(Orientation::Vertical, 2);
        tbox.set_hexpand(true);
        let t = Label::new(None);
        t.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(portal.title)));
        t.set_halign(Align::Start);
        let sub = Label::new(Some(portal.subtitle));
        sub.set_halign(Align::Start);
        sub.set_wrap(true);
        tbox.append(&t);
        tbox.append(&sub);
        let open_btn = Button::with_label("Abrir");
        open_btn.add_css_class("molinux-accent");
        let url = portal.url;
        let id = portal.id;
        open_btn.connect_clicked(move |_| {
            let _ = std::process::Command::new("molinux-webapp")
                .args(["--portal", id])
                .spawn()
                .or_else(|_| std::process::Command::new("xdg-open").arg(url).spawn());
        });
        card.append(&tbox);
        card.append(&open_btn);
        clm_box.append(&card);
    }
    let clm_sw = ScrolledWindow::builder()
        .child(&clm_box)
        .vexpand(true)
        .build();
    stack.add_titled_with_icon(&clm_sw, Some("educamos"), "EducamosCLM", "view-grid-symbolic");

    let layout = GtkBox::new(Orientation::Vertical, 0);
    layout.append(&header);
    layout.append(&stack);
    layout.append(&switcher);
    win.set_content(Some(&layout));

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.about")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
