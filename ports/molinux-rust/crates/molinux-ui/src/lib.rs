//! Shared GTK4 + Cairo 2D mathematical plotting widget and institutional About dialog.

use gtk4::cairo::{self, Context, Format, ImageSurface, PdfSurface, PsSurface, SvgSurface};
use gtk4::prelude::*;
use gtk4::{
    AboutDialog, Align, Box as GtkBox, DrawingArea, EventControllerMotion, GestureClick,
    GestureDrag, Label, Orientation, ScrolledWindow, Window,
};
use molinux_core::{
    INSTITUTIONAL_CREDITS, ORIGINAL_TEAM_MERLIN, PREVIOUS_DEVELOPERS, resolve_asset,
};
use molinux_math::{AngleMode, EvalContext, eval_real};
use std::cell::RefCell;
use std::f64::consts::PI;
use std::path::Path;
use std::rc::Rc;

/// A single curve rendered by [`PlotCanvas`].
#[derive(Debug, Clone)]
pub struct PlotCurve {
    pub expr: String,
    pub label: String,
    pub color: (f64, f64, f64),
    pub visible: bool,
    pub line_width: f64,
    pub show_points: bool,
}

impl PlotCurve {
    pub fn new(expr: impl Into<String>, color: (f64, f64, f64)) -> Self {
        let e = expr.into();
        Self {
            label: e.clone(),
            expr: e,
            color,
            visible: true,
            line_width: 2.0,
            show_points: false,
        }
    }
}

/// Canonical palette matching traditional geg / gtkgraph / Leibnitz trace colors.
pub const DEFAULT_CURVE_COLORS: &[(f64, f64, f64)] = &[
    (0.75, 0.09, 0.24), // Molinux crimson
    (0.11, 0.37, 0.72), // Cobalt blue
    (0.11, 0.56, 0.24), // Emerald green
    (0.74, 0.42, 0.05), // Amber
    (0.49, 0.17, 0.65), // Plum
    (0.05, 0.55, 0.60), // Teal
    (0.55, 0.19, 0.12), // Rust
    (0.20, 0.20, 0.20), // Charcoal
    (0.84, 0.17, 0.54), // Magenta
    (0.32, 0.50, 0.08), // Olive
];

/// Coordinate range and axis tick configuration for [`PlotCanvas`].
#[derive(Debug, Clone)]
pub struct PlotConfig {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub radian_x_ticks: bool,
    pub show_grid: bool,
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub angle_mode: AngleMode,
    pub dual_cursors: bool,
    pub cursor1_x: f64,
    pub cursor2_x: f64,
}

impl Default for PlotConfig {
    fn default() -> Self {
        Self {
            x_min: -10.0,
            x_max: 10.0,
            y_min: -10.0,
            y_max: 10.0,
            radian_x_ticks: false,
            show_grid: true,
            title: String::new(),
            x_label: "x".to_string(),
            y_label: "y".to_string(),
            angle_mode: AngleMode::Radians,
            dual_cursors: false,
            cursor1_x: -2.0,
            cursor2_x: 2.0,
        }
    }
}

/// Interactive Cairo 2D plot widget supporting drag box-zoom, hover tracking, dual cursors,
/// and SVG/PDF/PS/PNG export.
pub struct PlotCanvas {
    pub area: DrawingArea,
    pub config: Rc<RefCell<PlotConfig>>,
    pub curves: Rc<RefCell<Vec<PlotCurve>>>,
    pub constants: Rc<RefCell<std::collections::HashMap<String, String>>>,
#[allow(dead_code)]
    drag_box: Rc<RefCell<Option<(f64, f64, f64, f64)>>>,
    on_cursor_move: Rc<RefCell<Option<Box<dyn Fn(f64, f64)>>>>,
}

impl PlotCanvas {
    pub fn new(width: i32, height: i32) -> Self {
        let area = DrawingArea::new();
        area.set_content_width(width);
        area.set_content_height(height);
        area.set_hexpand(true);
        area.set_vexpand(true);

        let config = Rc::new(RefCell::new(PlotConfig::default()));
        let curves: Rc<RefCell<Vec<PlotCurve>>> = Rc::new(RefCell::new(Vec::new()));
        let constants = Rc::new(RefCell::new(std::collections::HashMap::new()));
        let drag_box: Rc<RefCell<Option<(f64, f64, f64, f64)>>> = Rc::new(RefCell::new(None));
        let on_cursor_move: Rc<RefCell<Option<Box<dyn Fn(f64, f64)>>>> = Rc::new(RefCell::new(None));

        {
            let cfg = config.clone();
            let cvs = curves.clone();
            let cns = constants.clone();
            let dbox = drag_box.clone();
            area.set_draw_func(move |_, cr, w, h| {
                let c = cfg.borrow();
                let crv = cvs.borrow();
                let vars = cns.borrow();
                render_plot(cr, w as f64, h as f64, &c, &crv, &vars, *dbox.borrow());
            });
        }

        // Mouse drag zoom rectangle (geg / Leibnitz style)
        let drag = GestureDrag::new();
        {
            let dbox = drag_box.clone();
            let a = area.clone();
            drag.connect_drag_begin(move |_, x, y| {
                *dbox.borrow_mut() = Some((x, y, x, y));
                a.queue_draw();
            });
        }
        {
            let dbox = drag_box.clone();
            let a = area.clone();
            drag.connect_drag_update(move |gesture, dx, dy| {
                if let Some((sx, sy)) = gesture.start_point() {
                    *dbox.borrow_mut() = Some((sx, sy, sx + dx, sy + dy));
                    a.queue_draw();
                }
            });
        }
        {
            let dbox = drag_box.clone();
            let cfg = config.clone();
            let a = area.clone();
            drag.connect_drag_end(move |_, _, _| {
                if let Some((x0, y0, x1, y1)) = dbox.borrow_mut().take() {
                    if (x1 - x0).abs() > 14.0 && (y1 - y0).abs() > 14.0 {
                        let w = a.width() as f64;
                        let h = a.height() as f64;
                        let mut c = cfg.borrow_mut();
                        let (wx0, wy0) = screen_to_world(x0.min(x1), y0.max(y1), w, h, &c);
                        let (wx1, wy1) = screen_to_world(x0.max(x1), y0.min(y1), w, h, &c);
                        if wx1 > wx0 && wy1 > wy0 {
                            c.x_min = wx0;
                            c.x_max = wx1;
                            c.y_min = wy0;
                            c.y_max = wy1;
                        }
                    }
                    a.queue_draw();
                }
            });
        }
        area.add_controller(drag);

        // Hover / dual-cursor motion readout
        let motion = EventControllerMotion::new();
        {
            let cfg = config.clone();
            let cb = on_cursor_move.clone();
            motion.connect_motion(move |ctrl, x, y| {
                if let Some(widget) = ctrl.widget() {
                    let c = cfg.borrow();
                    let (wx, wy) =
                        screen_to_world(x, y, widget.width() as f64, widget.height() as f64, &c);
                    if let Some(ref f) = *cb.borrow() {
                        f(wx, wy);
                    }
                }
            });
        }
        area.add_controller(motion);

        // Right-click resets zoom cleanly
        let rclick = GestureClick::new();
        rclick.set_button(3);
        {
            let cfg = config.clone();
            let a = area.clone();
            rclick.connect_pressed(move |_, _, _, _| {
                let mut c = cfg.borrow_mut();
                c.x_min = -10.0;
                c.x_max = 10.0;
                c.y_min = -10.0;
                c.y_max = 10.0;
                a.queue_draw();
            });
        }
        area.add_controller(rclick);

        Self {
            area,
            config,
            curves,
            constants,
            drag_box,
            on_cursor_move,
        }
    }

    pub fn set_cursor_callback<F: Fn(f64, f64) + 'static>(&self, f: F) {
        *self.on_cursor_move.borrow_mut() = Some(Box::new(f));
    }

    pub fn queue_draw(&self) {
        self.area.queue_draw();
    }

    pub fn zoom_by(&self, factor: f64) {
        let mut c = self.config.borrow_mut();
        let cx = 0.5 * (c.x_min + c.x_max);
        let cy = 0.5 * (c.y_min + c.y_max);
        let hx = 0.5 * (c.x_max - c.x_min) * factor;
        let hy = 0.5 * (c.y_max - c.y_min) * factor;
        if hx > 1e-9 && hx < 1e9 && hy > 1e-9 && hy < 1e9 {
            c.x_min = cx - hx;
            c.x_max = cx + hx;
            c.y_min = cy - hy;
            c.y_max = cy + hy;
        }
        drop(c);
        self.queue_draw();
    }

    /// Export current graph cleanly to SVG, PDF, PostScript, or PNG determined by extension.
    pub fn export_file(&self, path: &Path, width: f64, height: f64) -> Result<(), String> {
        let c = self.config.borrow();
        let cvs = self.curves.borrow();
        let vars = self.constants.borrow();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();

        match ext.as_str() {
            "svg" => {
                let surf = SvgSurface::new(width, height, Some(path)).map_err(|e| e.to_string())?;
                let cr = Context::new(&surf).map_err(|e| e.to_string())?;
                render_plot(&cr, width, height, &c, &cvs, &vars, None);
                surf.finish();
            }
            "pdf" => {
                let surf = PdfSurface::new(width, height, path).map_err(|e| e.to_string())?;
                let cr = Context::new(&surf).map_err(|e| e.to_string())?;
                render_plot(&cr, width, height, &c, &cvs, &vars, None);
                surf.finish();
            }
            "ps" | "eps" => {
                let surf = PsSurface::new(width, height, path).map_err(|e| e.to_string())?;
                let cr = Context::new(&surf).map_err(|e| e.to_string())?;
                render_plot(&cr, width, height, &c, &cvs, &vars, None);
                surf.finish();
            }
            _ => {
                let surf = ImageSurface::create(Format::ARgb32, width as i32, height as i32)
                    .map_err(|e| e.to_string())?;
                let cr = Context::new(&surf).map_err(|e| e.to_string())?;
                render_plot(&cr, width, height, &c, &cvs, &vars, None);
                let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
                surf.write_to_png(&mut f).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

const PAD_L: f64 = 52.0;
const PAD_R: f64 = 20.0;
const PAD_T: f64 = 32.0;
const PAD_B: f64 = 38.0;

fn plot_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
    (
        PAD_L,
        PAD_T,
        (w - PAD_L - PAD_R).max(40.0),
        (h - PAD_T - PAD_B).max(40.0),
    )
}

fn world_to_screen(wx: f64, wy: f64, w: f64, h: f64, c: &PlotConfig) -> (f64, f64) {
    let (pl, pt, pw, ph) = plot_rect(w, h);
    let sx = pl + (wx - c.x_min) / (c.x_max - c.x_min).max(1e-12) * pw;
    let sy = pt + ph - (wy - c.y_min) / (c.y_max - c.y_min).max(1e-12) * ph;
    (sx, sy)
}

fn screen_to_world(sx: f64, sy: f64, w: f64, h: f64, c: &PlotConfig) -> (f64, f64) {
    let (pl, pt, pw, ph) = plot_rect(w, h);
    let wx = c.x_min + (sx - pl) / pw * (c.x_max - c.x_min);
    let wy = c.y_min + (pt + ph - sy) / ph * (c.y_max - c.y_min);
    (wx, wy)
}

fn nice_step(span: f64, target_ticks: f64) -> f64 {
    let raw = (span.abs() / target_ticks).max(1e-12);
    let pow10 = 10_f64.powf(raw.log10().floor());
    let frac = raw / pow10;
    let nice = if frac < 1.5 {
        1.0
    } else if frac < 3.5 {
        2.0
    } else if frac < 7.5 {
        5.0
    } else {
        10.0
    };
    nice * pow10
}

pub fn render_plot(
    cr: &Context,
    w: f64,
    h: f64,
    cfg: &PlotConfig,
    curves: &[PlotCurve],
    constants: &std::collections::HashMap<String, String>,
    drag_box: Option<(f64, f64, f64, f64)>,
) {
    let (pl, pt, pw, ph) = plot_rect(w, h);
    cr.set_source_rgb(0.99, 0.99, 0.985);
    let _ = cr.paint();

    // Frame background
    cr.rectangle(pl, pt, pw, ph);
    cr.set_source_rgb(1.0, 1.0, 1.0);
    let _ = cr.fill_preserve();
    cr.set_source_rgb(0.55, 0.55, 0.58);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Title and axis labels
    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(13.0);
    cr.set_source_rgb(0.25, 0.08, 0.12);
    if !cfg.title.is_empty() {
        cr.move_to(pl, 20.0);
        let _ = cr.show_text(&cfg.title);
    }

    // Clip to plot frame for grid, axes, and curves
    let _ = cr.save();
    cr.rectangle(pl, pt, pw, ph);
    cr.clip();

    // Ticks & grid
    let x_step = if cfg.radian_x_ticks {
        nice_step((cfg.x_max - cfg.x_min) / PI, 8.0) * PI
    } else {
        nice_step(cfg.x_max - cfg.x_min, 8.0)
    };
    let y_step = nice_step(cfg.y_max - cfg.y_min, 7.0);

    if cfg.show_grid {
        cr.set_source_rgb(0.91, 0.91, 0.93);
        cr.set_line_width(0.8);
        let start_x = (cfg.x_min / x_step).floor() * x_step;
        let mut x = start_x;
        while x <= cfg.x_max {
            let (sx, _) = world_to_screen(x, 0.0, w, h, cfg);
            cr.move_to(sx, pt);
            cr.line_to(sx, pt + ph);
            let _ = cr.stroke();
            x += x_step;
        }
        let start_y = (cfg.y_min / y_step).floor() * y_step;
        let mut y = start_y;
        while y <= cfg.y_max {
            let (_, sy) = world_to_screen(0.0, y, w, h, cfg);
            cr.move_to(pl, sy);
            cr.line_to(pl + pw, sy);
            let _ = cr.stroke();
            y += y_step;
        }
    }

    // Axes lines
    cr.set_source_rgb(0.32, 0.32, 0.35);
    cr.set_line_width(1.2);
    if cfg.x_min <= 0.0 && cfg.x_max >= 0.0 {
        let (sx, _) = world_to_screen(0.0, 0.0, w, h, cfg);
        cr.move_to(sx, pt);
        cr.line_to(sx, pt + ph);
        let _ = cr.stroke();
    }
    if cfg.y_min <= 0.0 && cfg.y_max >= 0.0 {
        let (_, sy) = world_to_screen(0.0, 0.0, w, h, cfg);
        cr.move_to(pl, sy);
        cr.line_to(pl + pw, sy);
        let _ = cr.stroke();
    }

    // Curves
    let samples = (pw.ceil() as usize).clamp(180, 1200);
    let mut ctx = EvalContext {
        x: None,
        angle_mode: cfg.angle_mode,
        constants: constants.clone(),
    };

    for curve in curves.iter().filter(|c| c.visible && !c.expr.trim().is_empty()) {
        cr.set_source_rgb(curve.color.0, curve.color.1, curve.color.2);
        cr.set_line_width(curve.line_width);

        let mut prev: Option<(f64, f64, f64)> = None;
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let wx = cfg.x_min + t * (cfg.x_max - cfg.x_min);
            ctx.x = Some(wx);
            match eval_real(&curve.expr, &ctx) {
                Ok(wy) => {
                    let (sx, sy) = world_to_screen(wx, wy, w, h, cfg);
                    if curve.show_points {
                        cr.arc(sx, sy, 2.2, 0.0, 2.0 * PI);
                        let _ = cr.fill();
                    } else if let Some((px, py, prev_wy)) = prev {
                        // Break asymptote jumps spanning > 2x viewport height
                        if (wy - prev_wy).abs() < (cfg.y_max - cfg.y_min) * 1.8 {
                            cr.move_to(px, py);
                            cr.line_to(sx, sy);
                            let _ = cr.stroke();
                        }
                    }
                    prev = Some((sx, sy, wy));
                }
                Err(_) => prev = None,
            }
        }
    }

    // Dual cursors for Leibnitz plot mode
    if cfg.dual_cursors {
        for &(cx, col) in &[
            (cfg.cursor1_x, (0.55, 0.08, 0.22)),
            (cfg.cursor2_x, (0.08, 0.35, 0.65)),
        ] {
            let (sx, _) = world_to_screen(cx, 0.0, w, h, cfg);
            cr.set_source_rgb(col.0, col.1, col.2);
            cr.set_line_width(1.2);
            cr.set_dash(&[4.0, 4.0], 0.0);
            cr.move_to(sx, pt);
            cr.line_to(sx, pt + ph);
            let _ = cr.stroke();
            cr.set_dash(&[], 0.0);
        }
    }

    // Interactive zoom box
    if let Some((x0, y0, x1, y1)) = drag_box {
        cr.rectangle(x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
        cr.set_source_rgba(0.56, 0.10, 0.20, 0.15);
        let _ = cr.fill_preserve();
        cr.set_source_rgba(0.56, 0.10, 0.20, 0.85);
        cr.set_line_width(1.3);
        let _ = cr.stroke();
    }

    let _ = cr.restore();

    // Tick numbers outside clip
    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    cr.set_font_size(10.5);
    cr.set_source_rgb(0.25, 0.25, 0.28);

    let mut x = (cfg.x_min / x_step).floor() * x_step;
    while x <= cfg.x_max + x_step * 0.01 {
        if x >= cfg.x_min - x_step * 0.01 {
            let (sx, _) = world_to_screen(x, 0.0, w, h, cfg);
            let lbl = if cfg.radian_x_ticks {
                format_pi_tick(x)
            } else {
                format_tick(x)
            };
            cr.move_to(sx - 12.0, pt + ph + 15.0);
            let _ = cr.show_text(&lbl);
        }
        x += x_step;
    }

    let mut y = (cfg.y_min / y_step).floor() * y_step;
    while y <= cfg.y_max + y_step * 0.01 {
        if y >= cfg.y_min - y_step * 0.01 {
            let (_, sy) = world_to_screen(0.0, y, w, h, cfg);
            cr.move_to(6.0, sy + 4.0);
            let _ = cr.show_text(&format_tick(y));
        }
        y += y_step;
    }

    // Legend box top-right
    let visible_curves: Vec<_> = curves
        .iter()
        .filter(|c| c.visible && !c.label.is_empty())
        .collect();
    if !visible_curves.is_empty() {
        let mut ly = pt + 18.0;
        let lx = pl + pw - 160.0;
        for c in visible_curves.iter().take(6) {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
            cr.rectangle(lx - 8.0, ly - 11.0, 162.0, 16.0);
            let _ = cr.fill();
            cr.set_source_rgb(c.color.0, c.color.1, c.color.2);
            cr.set_line_width(2.5);
            cr.move_to(lx, ly - 4.0);
            cr.line_to(lx + 16.0, ly - 4.0);
            let _ = cr.stroke();
            cr.set_source_rgb(0.15, 0.15, 0.15);
            cr.move_to(lx + 22.0, ly);
            let _ = cr.show_text(&c.label.chars().take(18).collect::<String>());
            ly += 17.0;
        }
    }
}

fn format_tick(v: f64) -> String {
    if v.abs() < 1e-10 {
        "0".to_string()
    } else if v.abs() >= 1e4 || v.abs() < 1e-2 {
        format!("{v:.1e}")
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_pi_tick(v: f64) -> String {
    let ratio = v / PI;
    if ratio.abs() < 1e-6 {
        "0".to_string()
    } else if (ratio - 1.0).abs() < 1e-6 {
        "π".to_string()
    } else if (ratio + 1.0).abs() < 1e-6 {
        "-π".to_string()
    } else {
        format!("{}π", format_tick(ratio))
    }
}

/// Show a standardized Molinux About dialog preserving original & Revival credits.
pub fn show_molinux_about(
    parent: Option<&Window>,
    program_name: &str,
    version: &str,
    comments: &str,
    original_credits: &[&str],
) {
    let dialog = AboutDialog::builder()
        .program_name(program_name)
        .version(version)
        .comments(comments)
        .website("https://educacion.castillalamancha.es/educamosclm")
        .website_label("Proyecto Molinux (JCCM) — EducamosCLM")
        .license_type(gtk4::License::Gpl20)
        .authors(
            ORIGINAL_TEAM_MERLIN
                .iter()
                .chain(PREVIOUS_DEVELOPERS.iter())
                .copied()
                .collect::<Vec<&str>>(),
        )
        .build();
    dialog.add_credit_section("Autores Originales del Programa", original_credits);
    dialog.add_credit_section(
        "Créditos Institucionales",
        &INSTITUTIONAL_CREDITS
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<&str>>(),
    );
    if let Some(p) = parent {
        dialog.set_transient_for(Some(p));
        dialog.set_modal(true);
    }
    if resolve_asset(&[
        "/usr/share/icons/Molino/scalable/places/start-here.svg",
        "assets/icons/Molino/scalable/places/start-here.svg",
    ])
    .is_some()
    {
        dialog.set_logo_icon_name(Some("start-here"));
    }
    dialog.present();
}

/// Build a scrollable institutional credit panel for standalone documentation/about windows.
pub fn build_credits_scroller() -> ScrolledWindow {
    let outer = GtkBox::new(Orientation::Vertical, 10);
    outer.set_margin_top(12);
    outer.set_margin_bottom(12);
    outer.set_margin_start(14);
    outer.set_margin_end(14);

    let add_section = |title: &str, lines: &[String]| {
        let card = GtkBox::new(Orientation::Vertical, 4);
        card.add_css_class("molinux-card");
        let h = Label::new(Some(title));
        h.set_halign(Align::Start);
        h.set_markup(&format!("<b>{}</b>", gtk4::glib::markup_escape_text(title)));
        card.append(&h);
        for line in lines {
            let l = Label::new(Some(line));
            l.set_halign(Align::Start);
            l.set_wrap(true);
            card.append(&l);
        }
        outer.append(&card);
    };

    add_section(
        "Equipo Original Molinux 6.2 Edu («Merlín»)",
        &ORIGINAL_TEAM_MERLIN
            .iter()
            .map(|s| format!("• {s}"))
            .collect::<Vec<_>>(),
    );
    add_section(
        "Desarrolladores Históricos de Molinux",
        &PREVIOUS_DEVELOPERS
            .iter()
            .map(|s| format!("• {s}"))
            .collect::<Vec<_>>(),
    );
    add_section(
        "Instituciones y Proyectos Base",
        &INSTITUTIONAL_CREDITS
            .iter()
            .map(|(k, v)| format!("• {k}: {v}"))
            .collect::<Vec<_>>(),
    );

    let sw = ScrolledWindow::new();
    sw.set_child(Some(&outer));
    sw.set_vexpand(true);
    sw
}
