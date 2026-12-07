//! GTK4 port of `gtkgraph 0.6.2`: up to 10 plotted functions, Zoom slider,
//! manual X/Y range controls, least-squares polynomial Curve Fit with MSE,
//! PostScript/PDF/SVG/PNG export, `~/.gtkgraphrc` persistence, and arithmetic calculator.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Adjustment, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Frame, HeaderBar,
    Label, Orientation, Scale, ScrolledWindow, SpinButton, TextView,
};
use molinux_core::{apply_molinux_css, home_dir};
use molinux_math::{
    AngleMode, EvalContext, eval_complex, eval_real, format_complex, format_float, polynomial_fit,
};
use molinux_ui::{DEFAULT_CURVE_COLORS, PlotCanvas, PlotCurve, show_molinux_about};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

fn rc_path() -> PathBuf {
    home_dir().join(".gtkgraphrc")
}

fn load_rc_functions() -> Vec<String> {
    let Ok(text) = fs::read_to_string(rc_path()) else {
        return vec!["sin(x)".to_string(), "0.1*x^2 - 2".to_string()];
    };
    let funcs: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("func "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(10)
        .collect();
    if funcs.is_empty() {
        vec!["sin(x)".to_string()]
    } else {
        funcs
    }
}

fn save_rc_functions(curves: &[PlotCurve]) {
    let mut out = String::from("# This is the GtkGraph initialization file.\n");
    for c in curves.iter().take(10) {
        out.push_str(&format!("func {}\n", c.expr));
    }
    out.push_str("# End of GtkGraph initialization file.\n");
    let _ = fs::write(rc_path(), out);
}

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("GtkGraph — Calculadora Gráfica (Molinux)")
        .default_width(1000)
        .default_height(640)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let export_ps = Button::with_label("Exportar PS");
    let export_svg = Button::with_label("Exportar SVG");
    let about_btn = Button::with_label("Acerca de");
    header.pack_end(&about_btn);
    header.pack_end(&export_svg);
    header.pack_end(&export_ps);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Horizontal, 10);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(10);
    root.set_margin_end(10);

    // Left controls column (Functions <= 10, Range, Curve Fit)
    let left = GtkBox::new(Orientation::Vertical, 8);
    left.set_size_request(310, -1);

    // Functions frame
    let fn_box = GtkBox::new(Orientation::Vertical, 6);
    fn_box.add_css_class("molinux-card");
    fn_box.append(&Label::new(Some("Funciones (máx. 10)")));
    let fn_list_box = GtkBox::new(Orientation::Vertical, 4);
    let fn_scroll = ScrolledWindow::builder()
        .child(&fn_list_box)
        .min_content_height(130)
        .build();
    fn_box.append(&fn_scroll);

    let add_row = GtkBox::new(Orientation::Horizontal, 4);
    let fn_entry = Entry::builder()
        .placeholder_text("Nueva función de x")
        .hexpand(true)
        .build();
    let add_fn_btn = Button::with_label("+");
    add_fn_btn.add_css_class("molinux-accent");
    add_row.append(&fn_entry);
    add_row.append(&add_fn_btn);
    fn_box.append(&add_row);
    left.append(&fn_box);

    // Range selection frame
    let rng_box = GtkBox::new(Orientation::Vertical, 4);
    rng_box.add_css_class("molinux-card");
    rng_box.append(&Label::new(Some("Rango X / Y y Zoom")));
    let xmin_e = Entry::builder().text("-10").width_chars(6).build();
    let xmax_e = Entry::builder().text("10").width_chars(6).build();
    let ymin_e = Entry::builder().text("-10").width_chars(6).build();
    let ymax_e = Entry::builder().text("10").width_chars(6).build();
    let r1 = GtkBox::new(Orientation::Horizontal, 4);
    r1.append(&Label::new(Some("X:")));
    r1.append(&xmin_e);
    r1.append(&Label::new(Some("a")));
    r1.append(&xmax_e);
    let r2 = GtkBox::new(Orientation::Horizontal, 4);
    r2.append(&Label::new(Some("Y:")));
    r2.append(&ymin_e);
    r2.append(&Label::new(Some("a")));
    r2.append(&ymax_e);
    let apply_rng_btn = Button::with_label("Aplicar rango");
    let zoom_adj = Adjustment::new(1.0, 0.2, 5.0, 0.1, 0.5, 0.0);
    let zoom_slider = Scale::new(Orientation::Horizontal, Some(&zoom_adj));
    zoom_slider.set_draw_value(true);
    rng_box.append(&r1);
    rng_box.append(&r2);
    rng_box.append(&apply_rng_btn);
    rng_box.append(&Label::new(Some("Factor de escala (Zoom slider):")));
    rng_box.append(&zoom_slider);
    left.append(&rng_box);

    // Curve Fit frame ("Curve fit" + Mean squared error from gtkgraph.c)
    let fit_box = GtkBox::new(Orientation::Vertical, 4);
    fit_box.add_css_class("molinux-card");
    fit_box.append(&Label::new(Some("Ajuste de Curva (Mínimos Cuadrados)")));
    let pts_entry = Entry::builder()
        .text("-2,4; -1,1; 0,0; 1,1; 2,4")
        .placeholder_text("x,y; x,y; ...")
        .build();
    let deg_row = GtkBox::new(Orientation::Horizontal, 6);
    deg_row.append(&Label::new(Some("Grado:")));
    let deg_spin = SpinButton::with_range(1.0, 6.0, 1.0);
    deg_spin.set_value(2.0);
    let fit_btn = Button::with_label("Ajustar y Trazar");
    fit_btn.add_css_class("molinux-accent");
    deg_row.append(&deg_spin);
    deg_row.append(&fit_btn);
    let mse_lbl = Label::new(Some("MSE: —"));
    mse_lbl.set_wrap(true);
    fit_box.append(&pts_entry);
    fit_box.append(&deg_row);
    fit_box.append(&mse_lbl);
    left.append(&fit_box);

    // Arithmetic Calculator Window embedded/toggleable ("GtkGraph Arithmatic Window")
    let calc_frame = Frame::new(Some("Calculadora Aritmética"));
    let calc_box = GtkBox::new(Orientation::Vertical, 4);
    calc_box.set_margin_top(6);
    calc_box.set_margin_bottom(6);
    calc_box.set_margin_start(6);
    calc_box.set_margin_end(6);
    let calc_history = TextView::builder()
        .editable(false)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .build();
    calc_history.add_css_class("molinux-tape");
    let calc_scroll = ScrolledWindow::builder()
        .child(&calc_history)
        .min_content_height(100)
        .vexpand(true)
        .build();
    let calc_row = GtkBox::new(Orientation::Horizontal, 4);
    let calc_entry = Entry::builder()
        .placeholder_text("ej. 2*pi*sqrt(16)")
        .hexpand(true)
        .build();
    let calc_eval_btn = Button::with_label("=");
    calc_row.append(&calc_entry);
    calc_row.append(&calc_eval_btn);
    calc_box.append(&calc_scroll);
    calc_box.append(&calc_row);
    calc_frame.set_child(Some(&calc_box));
    left.append(&calc_frame);

    let canvas = Rc::new(PlotCanvas::new(640, 560));
    canvas.config.borrow_mut().title = "GtkGraph".to_string();
    for (i, expr) in load_rc_functions().into_iter().enumerate() {
        let col = DEFAULT_CURVE_COLORS[i % DEFAULT_CURVE_COLORS.len()];
        canvas.curves.borrow_mut().push(PlotCurve::new(expr, col));
    }

    let status_lbl = Label::new(None);
    let right = GtkBox::new(Orientation::Vertical, 6);
    right.set_hexpand(true);
    right.append(&canvas.area);
    right.append(&status_lbl);

    root.append(&left);
    root.append(&right);
    win.set_child(Some(&root));

    let rebuild_fn_list: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let rebuild_impl: Rc<dyn Fn()> = {
        let canvas = canvas.clone();
        let fn_list_box = fn_list_box.clone();
        let rebuild_ref = rebuild_fn_list.clone();
        Rc::new(move || {
            while let Some(c) = fn_list_box.first_child() {
                fn_list_box.remove(&c);
            }
            let curves = canvas.curves.borrow().clone();
            for (idx, curve) in curves.iter().enumerate() {
                let row = GtkBox::new(Orientation::Horizontal, 4);
                let lbl = Label::new(None);
                lbl.set_hexpand(true);
                lbl.set_halign(gtk4::Align::Start);
                lbl.set_markup(&format!(
                    "<span foreground='#{:02x}{:02x}{:02x}'>●</span> <b>f{}</b> = {}",
                    (curve.color.0 * 255.0) as u8,
                    (curve.color.1 * 255.0) as u8,
                    (curve.color.2 * 255.0) as u8,
                    idx + 1,
                    glib::markup_escape_text(&curve.expr)
                ));
                let del = Button::with_label("Borrar");
                let c = canvas.clone();
                let rr = rebuild_ref.clone();
                del.connect_clicked(move |_| {
                    let mut cvs = c.curves.borrow_mut();
                    if idx < cvs.len() {
                        cvs.remove(idx);
                    }
                    save_rc_functions(&cvs);
                    drop(cvs);
                    c.queue_draw();
                    if let Some(ref f) = *rr.borrow() {
                        f();
                    }
                });
                row.append(&lbl);
                row.append(&del);
                fn_list_box.append(&row);
            }
            save_rc_functions(&curves);
            canvas.queue_draw();
        })
    };
    *rebuild_fn_list.borrow_mut() = Some(rebuild_impl.clone());
    rebuild_impl();

    let on_add_fn = {
        let canvas = canvas.clone();
        let fn_entry = fn_entry.clone();
        let status_lbl = status_lbl.clone();
        let rebuild = rebuild_impl.clone();
        Rc::new(move || {
            let expr = fn_entry.text().trim().to_string();
            if expr.is_empty() {
                return;
            }
            if canvas.curves.borrow().len() >= 10 {
                status_lbl.set_text("Límite original de GtkGraph alcanzado (10 funciones).");
                return;
            }
            let ctx = EvalContext {
                x: Some(1.0),
                angle_mode: AngleMode::Radians,
                constants: Default::default(),
            };
            if let Err(e) = eval_real(&expr, &ctx) {
                status_lbl.set_text(&format!("Error de sintaxis: {}", e.message));
                return;
            }
            let idx = canvas.curves.borrow().len();
            let col = DEFAULT_CURVE_COLORS[idx % DEFAULT_CURVE_COLORS.len()];
            canvas.curves.borrow_mut().push(PlotCurve::new(&expr, col));
            fn_entry.set_text("");
            status_lbl.set_text("");
            rebuild();
        })
    };

    {
        let f = on_add_fn.clone();
        add_fn_btn.connect_clicked(move |_| f());
    }
    {
        let f = on_add_fn.clone();
        fn_entry.connect_activate(move |_| f());
    }

    {
        let c = canvas.clone();
        apply_rng_btn.connect_clicked(move |_| {
            let mut cfg = c.config.borrow_mut();
            if let (Ok(x0), Ok(x1), Ok(y0), Ok(y1)) = (
                xmin_e.text().trim().parse::<f64>(),
                xmax_e.text().trim().parse::<f64>(),
                ymin_e.text().trim().parse::<f64>(),
                ymax_e.text().trim().parse::<f64>(),
            ) {
                if x1 > x0 && y1 > y0 {
                    cfg.x_min = x0;
                    cfg.x_max = x1;
                    cfg.y_min = y0;
                    cfg.y_max = y1;
                }
            }
            drop(cfg);
            c.queue_draw();
        });
    }
    {
        let c = canvas.clone();
        zoom_adj.connect_value_changed(move |adj| {
            let s = 10.0 / adj.value();
            let mut cfg = c.config.borrow_mut();
            let cx = 0.5 * (cfg.x_min + cfg.x_max);
            let cy = 0.5 * (cfg.y_min + cfg.y_max);
            cfg.x_min = cx - s;
            cfg.x_max = cx + s;
            cfg.y_min = cy - s;
            cfg.y_max = cy + s;
            drop(cfg);
            c.queue_draw();
        });
    }

    {
        let c = canvas.clone();
        let rebuild = rebuild_impl.clone();
        fit_btn.connect_clicked(move |_| {
            let mut pts = Vec::new();
            for pair in pts_entry.text().split(';') {
                if let Some((xs, ys)) = pair.split_once(',') {
                    if let (Ok(x), Ok(y)) = (xs.trim().parse::<f64>(), ys.trim().parse::<f64>()) {
                        pts.push((x, y));
                    }
                }
            }
            let deg = deg_spin.value() as usize;
            match polynomial_fit(&pts, deg) {
                Ok((coeffs, mse)) => {
                    let terms: Vec<String> = coeffs
                        .iter()
                        .enumerate()
                        .map(|(p, &coef)| match p {
                            0 => format_float(coef),
                            1 => format!("({})*x", format_float(coef)),
                            k => format!("({})*x^{k}", format_float(coef)),
                        })
                        .collect();
                    let poly_expr = terms.join(" + ");
                    let idx = c.curves.borrow().len();
                    if idx < 10 {
                        let col = DEFAULT_CURVE_COLORS[idx % DEFAULT_CURVE_COLORS.len()];
                        let mut crv = PlotCurve::new(&poly_expr, col);
                        crv.label = format!("Ajuste gr.{deg}");
                        c.curves.borrow_mut().push(crv);
                    }
                    mse_lbl.set_text(&format!("Mean squared error: {mse:.6e}\n{poly_expr}"));
                    rebuild();
                }
                Err(e) => mse_lbl.set_text(&format!("Error ajuste: {}", e.message)),
            }
        });
    }

    let eval_calc = {
        let calc_entry = calc_entry.clone();
        let calc_history = calc_history.clone();
        Rc::new(move || {
            let expr = calc_entry.text().trim().to_string();
            if expr.is_empty() {
                return;
            }
            let ctx = EvalContext::default();
            let line = match eval_complex(&expr, &ctx) {
                Ok(v) => format!("{expr} = {}\n", format_complex(v)),
                Err(e) => format!("{expr} -> Error: {}\n", e.message),
            };
            let buf = calc_history.buffer();
            let mut end = buf.end_iter();
            buf.insert(&mut end, &line);
            calc_entry.set_text("");
        })
    };
    {
        let f = eval_calc.clone();
        calc_eval_btn.connect_clicked(move |_| f());
    }
    {
        let f = eval_calc.clone();
        calc_entry.connect_activate(move |_| f());
    }

    {
        let c = canvas.clone();
        let sl = status_lbl.clone();
        export_ps.connect_clicked(move |_| {
            let p = home_dir().join("gtkgraph-export.ps");
            match c.export_file(&p, 800.0, 600.0) {
                Ok(()) => sl.set_text(&format!("PostScript guardado en {}", p.display())),
                Err(e) => sl.set_text(&e),
            }
        });
    }
    {
        let c = canvas.clone();
        let sl = status_lbl.clone();
        export_svg.connect_clicked(move |_| {
            let p = home_dir().join("gtkgraph-export.svg");
            match c.export_file(&p, 800.0, 600.0) {
                Ok(()) => sl.set_text(&format!("SVG guardado en {}", p.display())),
                Err(e) => sl.set_text(&e),
            }
        });
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "GtkGraph",
                "0.6.2 (Revival Rust 2026)",
                "Calculadora gráfica con ajuste polinómico de curvas y cinta aritmética.",
                &[
                    "Aaron Lehmann <aaronl@vitelus.com>",
                    "Tony Mancill <tmancill@debian.org>",
                    "David Gil & Rodrigo García de Blas Díaz (Molinux)",
                ],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.gtkgraph")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
