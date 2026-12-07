//! GTK4 port of `geg` (GTK Equation Grapher), preserving original menus,
//! multi-formula color plotting, box zoom, Decimal vs Radian axis spacing, and SVG/PNG export.

use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Entry, HeaderBar, Label,
    ListBox, Orientation, PopoverMenu, ScrolledWindow, ToggleButton,
};
use molinux_core::apply_molinux_css;
use molinux_math::{AngleMode, EvalContext, eval_real};
use molinux_ui::{DEFAULT_CURVE_COLORS, PlotCanvas, PlotCurve, show_molinux_about};
use std::path::PathBuf;
use std::rc::Rc;

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("geg — Trazador de Ecuaciones Matemáticas (Molinux)")
        .default_width(880)
        .default_height(600)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let menu = gio::Menu::new();
    let file_menu = gio::Menu::new();
    file_menu.append(Some("Nuevo todo (limpiar)"), Some("win.new-all"));
    file_menu.append(Some("Exportar SVG (~/.geg-export.svg)"), Some("win.export-svg"));
    file_menu.append(Some("Exportar PNG (~/.geg-export.png)"), Some("win.export-png"));
    file_menu.append(Some("Salir"), Some("win.quit"));
    menu.append_submenu(Some("Archivo"), &file_menu);

    let graph_menu = gio::Menu::new();
    graph_menu.append(Some("Borrar fórmulas"), Some("win.erase-formulas"));
    graph_menu.append(Some("Restablecer zoom"), Some("win.reset-zoom"));
    menu.append_submenu(Some("Gráfica"), &graph_menu);

    let help_menu = gio::Menu::new();
    help_menu.append(Some("Acerca de geg..."), Some("win.about"));
    menu.append_submenu(Some("Ayuda"), &help_menu);

    let menu_btn = gtk4::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();
    header.pack_end(&menu_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 6);
    root.set_margin_top(8);
    root.set_margin_bottom(8);
    root.set_margin_start(8);
    root.set_margin_end(8);

    // Top controls: Radian vs Decimal spacing (from geg.c), Deg/Rad, Zoom +, -, Reset
    let bar = GtkBox::new(Orientation::Horizontal, 8);
    let spacing_btn = ToggleButton::with_label("Espaciado en Radianes (π)");
    let deg_cb = CheckButton::with_label("Grados (deg)");
    let zoom_in = Button::with_label("Zoom +");
    let zoom_out = Button::with_label("Zoom −");
    let reset_btn = Button::with_label("Reset Zoom");
    let coords_lbl = Label::new(Some("Arrastra con el ratón para acercar; clic derecho restablece"));
    coords_lbl.set_hexpand(true);
    coords_lbl.set_halign(gtk4::Align::End);

    bar.append(&spacing_btn);
    bar.append(&deg_cb);
    bar.append(&zoom_in);
    bar.append(&zoom_out);
    bar.append(&reset_btn);
    bar.append(&coords_lbl);
    root.append(&bar);

    // Main split: left formula list, right Cairo plot canvas
    let body = GtkBox::new(Orientation::Horizontal, 8);
    body.set_vexpand(true);

    let sidebar = GtkBox::new(Orientation::Vertical, 6);
    sidebar.set_size_request(250, -1);
    sidebar.add_css_class("molinux-card");
    sidebar.append(&Label::new(Some("Fórmulas f(x)")));

    let formula_list = ListBox::new();
    let list_scroll = ScrolledWindow::builder()
        .child(&formula_list)
        .vexpand(true)
        .build();
    sidebar.append(&list_scroll);

    let entry_box = GtkBox::new(Orientation::Horizontal, 4);
    let expr_entry = Entry::builder()
        .placeholder_text("ej. sin(x), x^2/4 - 2")
        .hexpand(true)
        .build();
    let add_btn = Button::with_label("Añadir");
    add_btn.add_css_class("molinux-accent");
    entry_box.append(&expr_entry);
    entry_box.append(&add_btn);
    sidebar.append(&entry_box);

    let status_lbl = Label::new(None);
    status_lbl.set_wrap(true);
    sidebar.append(&status_lbl);

    let canvas = Rc::new(PlotCanvas::new(560, 460));
    {
        let mut cfg = canvas.config.borrow_mut();
        cfg.title = "geg — f(x)".to_string();
    }
    canvas.curves.borrow_mut().push(PlotCurve::new(
        "sin(x) + 0.3*cos(3*x)",
        DEFAULT_CURVE_COLORS[0],
    ));

    body.append(&sidebar);
    body.append(&canvas.area);
    root.append(&body);
    win.set_child(Some(&root));

    let refresh_list = {
        let canvas = canvas.clone();
        let formula_list = formula_list.clone();
        Rc::new(move || {
            while let Some(child) = formula_list.first_child() {
                formula_list.remove(&child);
            }
            let count = canvas.curves.borrow().len();
            for idx in 0..count {
                let row = GtkBox::new(Orientation::Horizontal, 6);
                row.set_margin_top(4);
                row.set_margin_bottom(4);
                let label_text = canvas.curves.borrow()[idx].expr.clone();
                let color = canvas.curves.borrow()[idx].color;
                let lbl = Label::new(Some(&label_text));
                lbl.set_hexpand(true);
                lbl.set_halign(gtk4::Align::Start);
                lbl.set_markup(&format!(
                    "<span foreground='#{:02x}{:02x}{:02x}'>■</span> {}",
                    (color.0 * 255.0) as u8,
                    (color.1 * 255.0) as u8,
                    (color.2 * 255.0) as u8,
                    glib::markup_escape_text(&label_text)
                ));
                let del = Button::with_label("✕");
                let c_del = canvas.clone();
                let fl = formula_list.clone();
                del.connect_clicked(move |_| {
                    let mut cvs = c_del.curves.borrow_mut();
                    if idx < cvs.len() {
                        cvs.remove(idx);
                    }
                    drop(cvs);
                    if let Some(r) = fl.row_at_index(idx as i32) {
                        fl.remove(&r);
                    }
                    c_del.queue_draw();
                });
                row.append(&lbl);
                row.append(&del);
                formula_list.append(&row);
            }
            canvas.queue_draw();
        })
    };
    refresh_list();

    let add_formula = {
        let canvas = canvas.clone();
        let expr_entry = expr_entry.clone();
        let status_lbl = status_lbl.clone();
        let refresh = refresh_list.clone();
        Rc::new(move || {
            let expr = expr_entry.text().trim().to_string();
            if expr.is_empty() {
                return;
            }
            let ctx = EvalContext {
                x: Some(1.0),
                angle_mode: canvas.config.borrow().angle_mode,
                constants: Default::default(),
            };
            if let Err(e) = eval_real(&expr, &ctx) {
                status_lbl.set_text(&format!("Error sintáctico: {}", e.message));
                return;
            }
            status_lbl.set_text("");
            let idx = canvas.curves.borrow().len();
            let col = DEFAULT_CURVE_COLORS[idx % DEFAULT_CURVE_COLORS.len()];
            canvas.curves.borrow_mut().push(PlotCurve::new(&expr, col));
            expr_entry.set_text("");
            refresh();
        })
    };

    {
        let af = add_formula.clone();
        add_btn.connect_clicked(move |_| af());
    }
    {
        let af = add_formula.clone();
        expr_entry.connect_activate(move |_| af());
    }
    {
        let canvas = canvas.clone();
        spacing_btn.connect_toggled(move |btn| {
            canvas.config.borrow_mut().radian_x_ticks = btn.is_active();
            canvas.queue_draw();
        });
    }
    {
        let canvas = canvas.clone();
        deg_cb.connect_toggled(move |cb| {
            canvas.config.borrow_mut().angle_mode = if cb.is_active() {
                AngleMode::Degrees
            } else {
                AngleMode::Radians
            };
            canvas.queue_draw();
        });
    }
    {
        let c = canvas.clone();
        zoom_in.connect_clicked(move |_| c.zoom_by(0.65));
    }
    {
        let c = canvas.clone();
        zoom_out.connect_clicked(move |_| c.zoom_by(1.5));
    }
    {
        let c = canvas.clone();
        reset_btn.connect_clicked(move |_| {
            let mut cfg = c.config.borrow_mut();
            cfg.x_min = -10.0;
            cfg.x_max = 10.0;
            cfg.y_min = -10.0;
            cfg.y_max = 10.0;
            drop(cfg);
            c.queue_draw();
        });
    }
    {
        let lbl = coords_lbl.clone();
        canvas.set_cursor_callback(move |x, y| {
            lbl.set_text(&format!("x = {x:.3},  y = {y:.3}"));
        });
    }

    // GActions matching original menu
    let add_action = |name: &str, f: Box<dyn Fn()>| {
        let act = gio::SimpleAction::new(name, None);
        act.connect_activate(move |_, _| f());
        win.add_action(&act);
    };

    {
        let c = canvas.clone();
        let ref_l = refresh_list.clone();
        add_action(
            "erase-formulas",
            Box::new(move || {
                c.curves.borrow_mut().clear();
                ref_l();
            }),
        );
    }
    {
        let c = canvas.clone();
        let ref_l = refresh_list.clone();
        add_action(
            "new-all",
            Box::new(move || {
                c.curves.borrow_mut().clear();
                let mut cfg = c.config.borrow_mut();
                cfg.x_min = -10.0;
                cfg.x_max = 10.0;
                cfg.y_min = -10.0;
                cfg.y_max = 10.0;
                drop(cfg);
                ref_l();
            }),
        );
    }
    {
        let c = canvas.clone();
        add_action(
            "reset-zoom",
            Box::new(move || {
                let mut cfg = c.config.borrow_mut();
                cfg.x_min = -10.0;
                cfg.x_max = 10.0;
                cfg.y_min = -10.0;
                cfg.y_max = 10.0;
                drop(cfg);
                c.queue_draw();
            }),
        );
    }
    {
        let c = canvas.clone();
        let sl = status_lbl.clone();
        add_action(
            "export-svg",
            Box::new(move || {
                let p = PathBuf::from(molinux_core::home_dir()).join(".geg-export.svg");
                match c.export_file(&p, 900.0, 650.0) {
                    Ok(()) => sl.set_text(&format!("Exportado a {}", p.display())),
                    Err(e) => sl.set_text(&e),
                }
            }),
        );
    }
    {
        let c = canvas.clone();
        let sl = status_lbl.clone();
        add_action(
            "export-png",
            Box::new(move || {
                let p = PathBuf::from(molinux_core::home_dir()).join(".geg-export.png");
                match c.export_file(&p, 900.0, 650.0) {
                    Ok(()) => sl.set_text(&format!("Exportado a {}", p.display())),
                    Err(e) => sl.set_text(&e),
                }
            }),
        );
    }
    {
        let w = win.clone();
        add_action("quit", Box::new(move || w.close()));
    }
    {
        let w = win.clone();
        add_action(
            "about",
            Box::new(move || {
                show_molinux_about(
                    Some(w.upcast_ref()),
                    "geg — GTK Equation Grapher",
                    "1.0.2 (Revival Rust 2026)",
                    "Trazador interactivo de ecuaciones matemáticas de Molinux Edu.",
                    &[
                        "David Bryant (autor original)",
                        "Frederic Peters <fpeters@debian.org>",
                        "Rodrigo García de Blas Díaz (Molinux)",
                    ],
                );
            }),
        );
    }

    let _ = PopoverMenu::from_model(Some(&menu));
    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.geg")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
