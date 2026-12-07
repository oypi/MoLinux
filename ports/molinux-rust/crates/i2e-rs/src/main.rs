//! GTK4 port of `i2e` preserving original layout, `~/.i2erc`, `~/.i2e.dict`,
//! Learn dialog, and 500ms optional primary-selection lookup.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Entry, HeaderBar,
    Label, Orientation, ScrolledWindow, TextView, ToggleButton, Window,
};
use i2e_rs::{Dictionary, Direction, MatchMode, load_rc, save_rc};
use molinux_core::apply_molinux_css;
use molinux_ui::show_molinux_about;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

fn build_ui(app: &Application) {
    apply_molinux_css();
    let (init_dir, init_mode) = load_rc();
    let dict = Rc::new(RefCell::new(Dictionary::load_default()));
    let dir = Rc::new(RefCell::new(init_dir));
    let mode = Rc::new(RefCell::new(init_mode));

    let win = ApplicationWindow::builder()
        .application(app)
        .title("i2e — Diccionario Inglés↔Español (Molinux)")
        .default_width(580)
        .default_height(460)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let about_btn = Button::with_label("Acerca de");
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 8);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(10);
    root.set_margin_end(10);

    // Top control bar: Direction toggle, Exact/Raw toggle, Selection monitor
    let top = GtkBox::new(Orientation::Horizontal, 8);
    let dir_btn = ToggleButton::with_label(init_dir.label());
    dir_btn.set_active(init_dir == Direction::EnglishToSpanish);
    let exact_btn = ToggleButton::with_label(init_mode.label());
    exact_btn.set_active(init_mode == MatchMode::Exact);
    let monitor_cb = CheckButton::with_label("Vigilar selección (500 ms)");
    let count_lbl = Label::new(Some(&format!("{} entradas", dict.borrow().entries.len())));
    count_lbl.set_hexpand(true);
    count_lbl.set_halign(Align::End);

    top.append(&dir_btn);
    top.append(&exact_btn);
    top.append(&monitor_cb);
    top.append(&count_lbl);
    root.append(&top);

    // Results view
    let text_view = TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .build();
    text_view.add_css_class("molinux-tape");
    let scroller = ScrolledWindow::builder()
        .child(&text_view)
        .vexpand(true)
        .build();
    root.append(&scroller);

    // Entry + Action buttons (Translate, Learn, Quit)
    let entry_row = GtkBox::new(Orientation::Horizontal, 8);
    let query_entry = Entry::builder()
        .placeholder_text("Escriba una palabra o expresión (ej. house, corazón)...")
        .hexpand(true)
        .build();
    let translate_btn = Button::with_label("Traducir");
    translate_btn.add_css_class("molinux-accent");
    let learn_btn = Button::with_label("Aprender...");
    let quit_btn = Button::with_label("Salir");
    entry_row.append(&query_entry);
    entry_row.append(&translate_btn);
    entry_row.append(&learn_btn);
    entry_row.append(&quit_btn);
    root.append(&entry_row);

    win.set_child(Some(&root));

    let run_search = {
        let dict = dict.clone();
        let dir = dir.clone();
        let mode = mode.clone();
        let query_entry = query_entry.clone();
        let tv = text_view.clone();
        let count_lbl = count_lbl.clone();
        Rc::new(move || {
            let q = query_entry.text();
            let d = *dir.borrow();
            let m = *mode.borrow();
            let borrow = dict.borrow();
            let hits = borrow.search(&q, d, m);
            let mut buf_text = String::new();
            for e in hits.iter().take(300) {
                let line = match d {
                    Direction::EnglishToSpanish => format!("{}  :  {}\n", e.english, e.spanish),
                    Direction::SpanishToEnglish => format!("{}  :  {}\n", e.spanish, e.english),
                };
                buf_text.push_str(&line);
            }
            if hits.is_empty() && !q.trim().is_empty() {
                buf_text = format!("No se encontraron traducciones para '{}'.\n", q.trim());
            }
            tv.buffer().set_text(&buf_text);
            count_lbl.set_text(&format!(
                "{} / {} entradas",
                hits.len(),
                borrow.entries.len()
            ));
        })
    };

    {
        let dir = dir.clone();
        let mode = mode.clone();
        let run = run_search.clone();
        dir_btn.connect_toggled(move |btn| {
            let new_dir = dir.borrow().flip();
            *dir.borrow_mut() = new_dir;
            btn.set_label(new_dir.label());
            save_rc(new_dir, *mode.borrow());
            run();
        });
    }
    {
        let dir = dir.clone();
        let mode = mode.clone();
        let run = run_search.clone();
        exact_btn.connect_toggled(move |btn| {
            let new_mode = mode.borrow().flip();
            *mode.borrow_mut() = new_mode;
            btn.set_label(new_mode.label());
            save_rc(*dir.borrow(), new_mode);
            run();
        });
    }
    {
        let run = run_search.clone();
        translate_btn.connect_clicked(move |_| run());
    }
    {
        let run = run_search.clone();
        query_entry.connect_activate(move |_| run());
    }
    {
        let w = win.clone();
        quit_btn.connect_clicked(move |_| w.close());
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "i2e — Diccionario Inglés↔Español",
                "0.5.1 (Revival Rust 2026)",
                "Traductor rápido bilingüe inglés-español con aprendizaje de vocabulario.",
                &[
                    "Alfredo Casademunt <darkd@nexo.es>",
                    "Javier Fernández-Sanguino Peña <jfs@computer.org>",
                    "David Gil & Rodrigo García de Blas Díaz (Molinux)",
                ],
            );
        });
    }

    // Learn dialog matching original i2e Learn modal
    {
        let dict = dict.clone();
        let run = run_search.clone();
        let parent = win.clone();
        learn_btn.connect_clicked(move |_| {
            let dlg = Window::builder()
                .transient_for(&parent)
                .modal(true)
                .title("Aprender nueva entrada (~/.i2e.dict)")
                .default_width(380)
                .build();
            let vbox = GtkBox::new(Orientation::Vertical, 8);
            vbox.set_margin_top(12);
            vbox.set_margin_bottom(12);
            vbox.set_margin_start(12);
            vbox.set_margin_end(12);
            let en_entry = Entry::builder().placeholder_text("Inglés (English)").build();
            let es_entry = Entry::builder().placeholder_text("Español (Spanish)").build();
            let status_lbl = Label::new(None);
            let btn_row = GtkBox::new(Orientation::Horizontal, 8);
            let cancel = Button::with_label("Cancelar");
            let save = Button::with_label("Guardar");
            save.add_css_class("molinux-accent");
            btn_row.append(&cancel);
            btn_row.append(&save);
            vbox.append(&Label::new(Some("English:")));
            vbox.append(&en_entry);
            vbox.append(&Label::new(Some("Español:")));
            vbox.append(&es_entry);
            vbox.append(&status_lbl);
            vbox.append(&btn_row);
            dlg.set_child(Some(&vbox));

            let d_cancel = dlg.clone();
            cancel.connect_clicked(move |_| d_cancel.close());
            let d_save = dlg.clone();
            let dict = dict.clone();
            let run = run.clone();
            save.connect_clicked(move |_| {
                match dict.borrow_mut().learn(&en_entry.text(), &es_entry.text()) {
                    Ok(true) => {
                        run();
                        d_save.close();
                    }
                    Ok(false) => status_lbl.set_text("La entrada ya existe en el diccionario."),
                    Err(e) => status_lbl.set_text(&e),
                }
            });
            dlg.present();
        });
    }

    // Optional 500 ms primary selection watcher (like gtk_timeout_add(500, ...))
    let last_sel = Rc::new(RefCell::new(String::new()));
    {
        let monitor_cb = monitor_cb.clone();
        let query_entry = query_entry.clone();
        let run = run_search.clone();
        let last_sel = last_sel.clone();
        glib::timeout_add_local(Duration::from_millis(500), move || {
            if !monitor_cb.is_active() {
                return glib::ControlFlow::Continue;
            }
            if let Some(display) = gtk4::gdk::Display::default() {
                let primary = display.primary_clipboard();
                let query_entry = query_entry.clone();
                let run = run.clone();
                let last_sel = last_sel.clone();
                primary.read_text_async(gtk4::gio::Cancellable::NONE, move |res| {
                    if let Ok(Some(txt)) = res {
                        let s = txt.trim().to_string();
                        if !s.is_empty() && s.len() <= 48 && s != *last_sel.borrow() {
                            *last_sel.borrow_mut() = s.clone();
                            query_entry.set_text(&s);
                            run();
                        }
                    }
                });
            }
            glib::ControlFlow::Continue
        });
    }

    win.present();
    query_entry.grab_focus();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.i2e")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
