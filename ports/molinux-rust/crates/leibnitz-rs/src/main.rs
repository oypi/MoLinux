//! Rust + GTK4 port of `Leibnitz 1.2.0`:
//! 1. Expression evaluator with editable tape, complex numbers, `|` parallel op, & THXKeyPad
//! 2. Named Constants editor with cyclic-dependency safety
//! 3. 2D Multi-Curve Plotter with Dual Cursors, Cursor Marks Table, & SVG/PDF/EPS/PNG export
//! 4. Synchronized Base 2 (8-bit padded) / Base 8 / Base 10 / Base 16 (2-hex padded) converter.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, DropDown, Entry, Grid,
    HeaderBar, Label, ListBox, Notebook, Orientation, ScrolledWindow, StringList, TextView,
    ToggleButton,
};
use molinux_core::{apply_molinux_css, ensure_config_dir, home_dir};
use molinux_math::{
    AngleMode, EvalContext, eval_complex, eval_real, format_base_padded, format_complex,
    format_float,
};
use molinux_ui::{DEFAULT_CURVE_COLORS, PlotCanvas, PlotCurve, show_molinux_about};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::rc::Rc;

fn constants_path() -> Option<std::path::PathBuf> {
    ensure_config_dir("leibnitz").ok().map(|d| d.join("constants.txt"))
}

fn load_constants() -> HashMap<String, String> {
    let mut map = HashMap::new();
    map.insert("g".into(), "9.80665".into());
    map.insert("c".into(), "299792458".into());
    if let Some(p) = constants_path() {
        if let Ok(txt) = fs::read_to_string(p) {
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let k = k.trim();
                    let v = v.trim();
                    if !k.is_empty() && !v.is_empty() {
                        map.insert(k.to_string(), v.to_string());
                    }
                }
            }
        }
    }
    map
}

fn save_constants(map: &HashMap<String, String>) {
    if let Some(p) = constants_path() {
        let mut keys: Vec<_> = map.keys().collect();
        keys.sort();
        let body: String = keys.into_iter().map(|k| format!("{k} = {}\n", map[k])).collect();
        let _ = fs::write(p, body);
    }
}

fn build_ui(app: &Application) {
    apply_molinux_css();
    let constants = Rc::new(RefCell::new(load_constants()));
    let angle_mode = Rc::new(RefCell::new(AngleMode::Radians));

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Leibnitz — Cuaderno Matemático Electrónico (Molinux)")
        .default_width(1020)
        .default_height(680)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let angle_dd = DropDown::new(
        Some(StringList::new(&["Radianes", "Grados", "Gradianes"])),
        None::<gtk4::Expression>,
    );
    let about_btn = Button::with_label("Acerca de");
    header.pack_start(&angle_dd);
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let notebook = Notebook::new();
    notebook.set_vexpand(true);

    // ===== TAB 1: EXPRESSION + EDITABLE TAPE + THXKEYPAD =====
    let expr_tab = GtkBox::new(Orientation::Horizontal, 10);
    expr_tab.set_margin_top(10);
    expr_tab.set_margin_bottom(10);
    expr_tab.set_margin_start(10);
    expr_tab.set_margin_end(10);

    let expr_left = GtkBox::new(Orientation::Vertical, 8);
    expr_left.set_hexpand(true);
    let expr_entry = Entry::builder()
        .placeholder_text("Expresión (ej. parallel(100,220), rotate(1+2i, 45), log(2, 1024), 0xFF)")
        .build();
    let eval_row = GtkBox::new(Orientation::Horizontal, 6);
    let eval_btn = Button::with_label("Evaluar (=)");
    eval_btn.add_css_class("molinux-accent");
    let clear_tape_btn = Button::with_label("Limpiar cinta");
    let save_tape_btn = Button::with_label("Guardar cinta...");
    let keypad_toggle = ToggleButton::with_label("Mostrar teclado");
    keypad_toggle.set_active(true);
    eval_row.append(&eval_btn);
    eval_row.append(&clear_tape_btn);
    eval_row.append(&save_tape_btn);
    eval_row.append(&keypad_toggle);

    // Editable tape per Leibnitz 1.2.0 changelog ("The calculator's tape is now editable.")
    let tape_view = TextView::builder()
        .editable(true)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .build();
    tape_view.add_css_class("molinux-tape");
    tape_view.buffer().set_text(
        "# Cinta de Leibnitz (editable)\n# Operadores: + - * / ^ | (paralelo), complejos i/j, hex 0x..\n",
    );
    let tape_sw = ScrolledWindow::builder()
        .child(&tape_view)
        .vexpand(true)
        .build();

    expr_left.append(&expr_entry);
    expr_left.append(&eval_row);
    expr_left.append(&tape_sw);

    // Classic THXKeyPad grid
    let keypad_card = GtkBox::new(Orientation::Vertical, 6);
    keypad_card.add_css_class("molinux-card");
    keypad_card.set_size_request(250, -1);
    keypad_card.append(&Label::new(Some("THXKeyPad")));
    let kgrid = Grid::builder().row_spacing(4).column_spacing(4).build();
    let keys: &[(&str, &str, i32, i32)] = &[
        ("7", "7", 0, 0), ("8", "8", 1, 0), ("9", "9", 2, 0), ("/", "/", 3, 0),
        ("4", "4", 0, 1), ("5", "5", 1, 1), ("6", "6", 2, 1), ("*", "*", 3, 1),
        ("1", "1", 0, 2), ("2", "2", 1, 2), ("3", "3", 2, 2), ("-", "-", 3, 2),
        ("0", "0", 0, 3), (".", ".", 1, 3), ("e", "e", 2, 3), ("+", "+", 3, 3),
        ("(", "(", 0, 4), (")", ")", 1, 4), ("^", "^", 2, 4), ("|", "|", 3, 4),
        ("π", "pi", 0, 5), ("i", "i", 1, 5), ("C", "CLEAR", 2, 5), ("=", "EVAL", 3, 5),
        ("sin(", "sin(", 0, 6), ("cos(", "cos(", 1, 6), ("sqrt(", "sqrt(", 2, 6), ("ln(", "ln(", 3, 6),
    ];

    let do_eval = {
        let expr_entry = expr_entry.clone();
        let tape_view = tape_view.clone();
        let constants = constants.clone();
        let angle_mode = angle_mode.clone();
        Rc::new(move || {
            let input = expr_entry.text().trim().to_string();
            if input.is_empty() {
                return;
            }
            let ctx = EvalContext {
                x: None,
                angle_mode: *angle_mode.borrow(),
                constants: constants.borrow().clone(),
            };
            let line = match eval_complex(&input, &ctx) {
                Ok(v) => format!("{input}\n    = {}\n\n", format_complex(v)),
                Err(e) => format!("{input}\n    ! Error: {}\n\n", e.message),
            };
            let buf = tape_view.buffer();
            let mut end = buf.end_iter();
            buf.insert(&mut end, &line);
            expr_entry.select_region(0, -1);
        })
    };

    for &(lbl, tok, col, row) in keys {
        let b = Button::with_label(lbl);
        if tok == "EVAL" {
            b.add_css_class("molinux-accent");
        }
        let ee = expr_entry.clone();
        let ev = do_eval.clone();
        b.connect_clicked(move |_| match tok {
            "CLEAR" => ee.set_text(""),
            "EVAL" => ev(),
            ins => {
                let mut cur = ee.text().to_string();
                cur.push_str(ins);
                ee.set_text(&cur);
                ee.set_position(-1);
                ee.grab_focus();
            }
        });
        kgrid.attach(&b, col, row, 1, 1);
    }
    keypad_card.append(&kgrid);

    expr_tab.append(&expr_left);
    expr_tab.append(&keypad_card);
    notebook.append_page(&expr_tab, Some(&Label::new(Some("Expresión y Cinta"))));

    // ===== TAB 2: CONSTANTS (THXVarList) =====
    let const_tab = GtkBox::new(Orientation::Vertical, 8);
    const_tab.set_margin_top(10);
    const_tab.set_margin_bottom(10);
    const_tab.set_margin_start(10);
    const_tab.set_margin_end(10);

    let add_const_row = GtkBox::new(Orientation::Horizontal, 6);
    let cname_e = Entry::builder().placeholder_text("Nombre (ej. m0, v_esc)").build();
    let cval_e = Entry::builder()
        .placeholder_text("Expresión (ej. 5.97e24, sqrt(2)*g)")
        .hexpand(true)
        .build();
    let add_const_btn = Button::with_label("Guardar constante");
    add_const_btn.add_css_class("molinux-accent");
    add_const_row.append(&cname_e);
    add_const_row.append(&Label::new(Some("=")));
    add_const_row.append(&cval_e);
    add_const_row.append(&add_const_btn);

    let const_list = ListBox::new();
    let const_sw = ScrolledWindow::builder()
        .child(&const_list)
        .vexpand(true)
        .build();
    const_tab.append(&add_const_row);
    const_tab.append(&const_sw);
    notebook.append_page(&const_tab, Some(&Label::new(Some("Constantes"))));

    // ===== TAB 3: PLOT + DUAL CURSORS + CURSOR MARKS TABLE =====
    let plot_tab = GtkBox::new(Orientation::Horizontal, 10);
    plot_tab.set_margin_top(10);
    plot_tab.set_margin_bottom(10);
    plot_tab.set_margin_start(10);
    plot_tab.set_margin_end(10);

    let canvas = Rc::new(PlotCanvas::new(620, 480));
    {
        let mut cfg = canvas.config.borrow_mut();
        cfg.title = "Leibnitz Plot".to_string();
        *canvas.constants.borrow_mut() = constants.borrow().clone();
    }
    canvas
        .curves
        .borrow_mut()
        .push(PlotCurve::new("sin(x)/x", DEFAULT_CURVE_COLORS[0]));

    let plot_side = GtkBox::new(Orientation::Vertical, 8);
    plot_side.set_size_request(280, -1);

    let plot_add = GtkBox::new(Orientation::Horizontal, 4);
    let p_entry = Entry::builder()
        .placeholder_text("f(x) (usa tus constantes)")
        .hexpand(true)
        .build();
    let p_btn = Button::with_label("Trazar");
    p_btn.add_css_class("molinux-accent");
    plot_add.append(&p_entry);
    plot_add.append(&p_btn);

    let dual_cb = ToggleButton::with_label("Cursores duales (Δx, Δy)");
    let c1_e = Entry::builder().text("-2").width_chars(6).build();
    let c2_e = Entry::builder().text("2").width_chars(6).build();
    let cursor_row = GtkBox::new(Orientation::Horizontal, 4);
    cursor_row.append(&Label::new(Some("c1:")));
    cursor_row.append(&c1_e);
    cursor_row.append(&Label::new(Some("c2:")));
    cursor_row.append(&c2_e);
    let mark_btn = Button::with_label("Marcar cursor en tabla");
    let export_eps_btn = Button::with_label("Exportar EPS / PDF");

    let marks_view = TextView::builder()
        .editable(false)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .build();
    marks_view.add_css_class("molinux-tape");
    marks_view
        .buffer()
        .set_text("Cursor Marks:\n");
    let marks_sw = ScrolledWindow::builder()
        .child(&marks_view)
        .vexpand(true)
        .build();

    let delta_lbl = Label::new(Some("Δx = 4.000"));
    delta_lbl.set_halign(Align::Start);
    delta_lbl.set_wrap(true);

    plot_side.append(&plot_add);
    plot_side.append(&dual_cb);
    plot_side.append(&cursor_row);
    plot_side.append(&delta_lbl);
    plot_side.append(&mark_btn);
    plot_side.append(&export_eps_btn);
    plot_side.append(&marks_sw);

    plot_tab.append(&canvas.area);
    plot_tab.append(&plot_side);
    notebook.append_page(&plot_tab, Some(&Label::new(Some("Gráficas 2D"))));

    // ===== TAB 4: BASE CONVERSION (2 / 8 / 10 / 16) =====
    let base_tab = GtkBox::new(Orientation::Vertical, 12);
    base_tab.set_margin_top(20);
    base_tab.set_margin_bottom(20);
    base_tab.set_margin_start(20);
    base_tab.set_margin_end(20);
    let base_card = GtkBox::new(Orientation::Vertical, 10);
    base_card.add_css_class("molinux-card");
    base_card.append(&Label::new(Some(
        "Conversión simultánea (Base 2 rellena en grupos de 8 bits; Base 16 en múltiplos de 2 dígitos):",
    )));

    let b2_e = Entry::builder().text("00101010").build();
    let b8_e = Entry::builder().text("52").build();
    let b10_e = Entry::builder().text("42").build();
    let b16_e = Entry::builder().text("2A").build();
    let bgrid = Grid::builder().row_spacing(8).column_spacing(10).build();
    for (r, (lbl, ent)) in [
        ("Base 2 (Binario):", &b2_e),
        ("Base 8 (Octal):", &b8_e),
        ("Base 10 (Decimal):", &b10_e),
        ("Base 16 (Hexadecimal):", &b16_e),
    ]
    .into_iter()
    .enumerate()
    {
        let l = Label::new(Some(lbl));
        l.set_halign(Align::End);
        ent.set_hexpand(true);
        bgrid.attach(&l, 0, r as i32, 1, 1);
        bgrid.attach(ent, 1, r as i32, 1, 1);
    }
    base_card.append(&bgrid);
    base_tab.append(&base_card);
    notebook.append_page(&base_tab, Some(&Label::new(Some("Conversor de Bases"))));

    win.set_child(Some(&notebook));

    // Wire Constants tab + Canvas refresh
    let refresh_consts: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let refresh_consts_impl: Rc<dyn Fn()> = {
        let constants = constants.clone();
        let angle_mode = angle_mode.clone();
        let const_list = const_list.clone();
        let canvas = canvas.clone();
        let rc_self = refresh_consts.clone();
        Rc::new(move || {
            while let Some(c) = const_list.first_child() {
                const_list.remove(&c);
            }
            let map = constants.borrow().clone();
            *canvas.constants.borrow_mut() = map.clone();
            canvas.queue_draw();

            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            let ctx = EvalContext {
                x: None,
                angle_mode: *angle_mode.borrow(),
                constants: map.clone(),
            };
            for k in keys {
                let expr = &map[&k];
                let val_str = match eval_complex(expr, &ctx) {
                    Ok(z) => format_complex(z),
                    Err(e) => format!("Err: {}", e.message),
                };
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.set_margin_top(4);
                row.set_margin_bottom(4);
                let l = Label::new(Some(&format!("{k} = {expr}   ->   {val_str}")));
                l.set_hexpand(true);
                l.set_halign(Align::Start);
                let del = Button::with_label("Eliminar");
                let c_map = constants.clone();
                let rc_s = rc_self.clone();
                let k_del = k.clone();
                del.connect_clicked(move |_| {
                    c_map.borrow_mut().remove(&k_del);
                    save_constants(&c_map.borrow());
                    if let Some(ref f) = *rc_s.borrow() {
                        f();
                    }
                });
                row.append(&l);
                row.append(&del);
                const_list.append(&row);
            }
        })
    };
    *refresh_consts.borrow_mut() = Some(refresh_consts_impl.clone());
    refresh_consts_impl();

    {
        let constants = constants.clone();
        let rf = refresh_consts_impl.clone();
        add_const_btn.connect_clicked(move |_| {
            let k = cname_e.text().trim().to_string();
            let v = cval_e.text().trim().to_string();
            if !k.is_empty() && !v.is_empty() && k != "x" {
                constants.borrow_mut().insert(k, v);
                save_constants(&constants.borrow());
                cname_e.set_text("");
                cval_e.set_text("");
                rf();
            }
        });
    }

    // Wire Expression & Keypad
    {
        let ev = do_eval.clone();
        eval_btn.connect_clicked(move |_| ev());
    }
    {
        let ev = do_eval.clone();
        expr_entry.connect_activate(move |_| ev());
    }
    {
        let tv = tape_view.clone();
        clear_tape_btn.connect_clicked(move |_| tv.buffer().set_text(""));
    }
    {
        let tv = tape_view.clone();
        save_tape_btn.connect_clicked(move |_| {
            let buf = tv.buffer();
            let txt = buf.text(&buf.start_iter(), &buf.end_iter(), false);
            let p = home_dir().join("leibnitz-tape.txt");
            let _ = fs::write(p, txt.as_str());
        });
    }
    {
        let kc = keypad_card.clone();
        keypad_toggle.connect_toggled(move |b| kc.set_visible(b.is_active()));
    }

    // Angle mode selector
    {
        let angle_mode = angle_mode.clone();
        let canvas = canvas.clone();
        let rf = refresh_consts_impl.clone();
        angle_dd.connect_selected_notify(move |dd| {
            let am = match dd.selected() {
                1 => AngleMode::Degrees,
                2 => AngleMode::Gradians,
                _ => AngleMode::Radians,
            };
            *angle_mode.borrow_mut() = am;
            canvas.config.borrow_mut().angle_mode = am;
            rf();
        });
    }

    // Plot tab wiring
    {
        let c = canvas.clone();
        p_btn.connect_clicked(move |_| {
            let ex = p_entry.text().trim().to_string();
            if !ex.is_empty() {
                let idx = c.curves.borrow().len();
                let col = DEFAULT_CURVE_COLORS[idx % DEFAULT_CURVE_COLORS.len()];
                c.curves.borrow_mut().push(PlotCurve::new(&ex, col));
                p_entry.set_text("");
                c.queue_draw();
            }
        });
    }
    let update_cursors = {
        let c = canvas.clone();
        let c1_e = c1_e.clone();
        let c2_e = c2_e.clone();
        let delta_lbl = delta_lbl.clone();
        let constants = constants.clone();
        let angle_mode = angle_mode.clone();
        Rc::new(move || {
            let x1 = c1_e.text().trim().parse::<f64>().unwrap_or(-2.0);
            let x2 = c2_e.text().trim().parse::<f64>().unwrap_or(2.0);
            {
                let mut cfg = c.config.borrow_mut();
                cfg.cursor1_x = x1;
                cfg.cursor2_x = x2;
            }
            c.queue_draw();
            let first_expr = c.curves.borrow().first().map(|cv| cv.expr.clone());
            if let Some(expr) = first_expr {
                let mut ctx = EvalContext {
                    x: Some(x1),
                    angle_mode: *angle_mode.borrow(),
                    constants: constants.borrow().clone(),
                };
                let y1 = eval_real(&expr, &ctx).unwrap_or(f64::NAN);
                ctx.x = Some(x2);
                let y2 = eval_real(&expr, &ctx).unwrap_or(f64::NAN);
                delta_lbl.set_text(&format!(
                    "c1=({x1:.3}, {y1:.4})  c2=({x2:.3}, {y2:.4})\nΔx={}  Δy={}",
                    format_float(x2 - x1),
                    format_float(y2 - y1)
                ));
            }
        })
    };
    {
        let c = canvas.clone();
        let uc = update_cursors.clone();
        dual_cb.connect_toggled(move |b| {
            c.config.borrow_mut().dual_cursors = b.is_active();
            uc();
        });
    }
    {
        let uc = update_cursors.clone();
        c1_e.connect_changed(move |_| uc());
    }
    {
        let uc = update_cursors.clone();
        c2_e.connect_changed(move |_| uc());
    }
    {
        let c = canvas.clone();
        let constants = constants.clone();
        let angle_mode = angle_mode.clone();
        let mv = marks_view.clone();
        mark_btn.connect_clicked(move |_| {
            let cfg = c.config.borrow();
            let x1 = cfg.cursor1_x;
            drop(cfg);
            if let Some(cv) = c.curves.borrow().first() {
                let ctx = EvalContext {
                    x: Some(x1),
                    angle_mode: *angle_mode.borrow(),
                    constants: constants.borrow().clone(),
                };
                let y = eval_real(&cv.expr, &ctx)
                    .map(format_float)
                    .unwrap_or_else(|_| "undef".into());
                let buf = mv.buffer();
                let mut end = buf.end_iter();
                buf.insert(&mut end, &format!("{} @ x={x1:.4} => y={y}\n", cv.expr));
            }
        });
    }
    {
        let c = canvas.clone();
        let delta_lbl = delta_lbl.clone();
        export_eps_btn.connect_clicked(move |_| {
            let p_eps = home_dir().join("leibnitz-plot.eps");
            let p_pdf = home_dir().join("leibnitz-plot.pdf");
            let r1 = c.export_file(&p_eps, 900.0, 620.0);
            let r2 = c.export_file(&p_pdf, 900.0, 620.0);
            if r1.is_ok() && r2.is_ok() {
                delta_lbl.set_text("Exportados ~/leibnitz-plot.eps y .pdf");
            }
        });
    }

    // Base conversion synchronization without feedback loops
    let lock = Rc::new(RefCell::new(false));
    let sync_bases = |src: Entry,
                      radix: u32,
                      targets: [(Entry, u32); 3],
                      lock: Rc<RefCell<bool>>| {
        src.connect_changed(move |e| {
            if *lock.borrow() {
                return;
            }
            let s = e.text().trim().to_string();
            if let Ok(val) = u64::from_str_radix(&s, radix) {
                *lock.borrow_mut() = true;
                for (t, r) in &targets {
                    t.set_text(&format_base_padded(val, *r));
                }
                *lock.borrow_mut() = false;
            }
        });
    };
    sync_bases(
        b2_e.clone(),
        2,
        [(b8_e.clone(), 8), (b10_e.clone(), 10), (b16_e.clone(), 16)],
        lock.clone(),
    );
    sync_bases(
        b8_e.clone(),
        8,
        [(b2_e.clone(), 2), (b10_e.clone(), 10), (b16_e.clone(), 16)],
        lock.clone(),
    );
    sync_bases(
        b10_e.clone(),
        10,
        [(b2_e.clone(), 2), (b8_e.clone(), 8), (b16_e.clone(), 16)],
        lock.clone(),
    );
    sync_bases(
        b16_e.clone(),
        16,
        [(b2_e.clone(), 2), (b8_e.clone(), 8), (b10_e.clone(), 10)],
        lock,
    );

    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Leibnitz",
                "1.2.0 (Revival Rust 2026)",
                "Cuaderno electrónico científico para cálculo complejo, gráficas 2D, constantes y bases.",
                &[
                    "John Lindal (New Planet Software — inspirado en Milo de Ron Avitzur)",
                    "Álvaro Alonso & Rodrigo García de Blas Díaz (Molinux)",
                ],
            );
        });
    }

    win.present();
    expr_entry.grab_focus();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.leibnitz")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
