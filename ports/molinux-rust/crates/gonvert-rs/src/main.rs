//! GTK4 port of `gonvert 0.2.25`: instant multi-unit conversion across all 51 categories.

use gonvert_rs::{CategorySpec, from_base, load_catalog, to_base};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, HeaderBar, Label,
    ListBox, Orientation, Paned, ScrolledWindow, SearchEntry,
};
use molinux_core::apply_molinux_css;
use molinux_ui::show_molinux_about;
use std::cell::RefCell;
use std::rc::Rc;

fn build_ui(app: &Application) {
    apply_molinux_css();
    let catalog = Rc::new(load_catalog());

    let win = ApplicationWindow::builder()
        .application(app)
        .title("gonvert — Conversor de Unidades (51 categorías / 981 unidades)")
        .default_width(960)
        .default_height(620)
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

    // Search + direct converter pair at top
    let top = GtkBox::new(Orientation::Horizontal, 8);
    let search_entry = SearchEntry::builder()
        .placeholder_text("Filtrar categoría o unidad (ej. celsius, kilometer, ohm)...")
        .hexpand(true)
        .build();
    let val_entry = Entry::builder()
        .text("1")
        .placeholder_text("Valor a convertir")
        .width_chars(14)
        .build();
    let active_unit_lbl = Label::new(Some("Unidad origen:"));
    top.append(&search_entry);
    top.append(&active_unit_lbl);
    top.append(&val_entry);
    root.append(&top);

    let cat_list = ListBox::new();
    let unit_list = ListBox::new();
    let desc_lbl = Label::new(Some("Seleccione una unidad para ver su definición."));
    desc_lbl.set_wrap(true);
    desc_lbl.set_halign(Align::Start);

    let left_sw = ScrolledWindow::builder()
        .child(&cat_list)
        .min_content_width(220)
        .vexpand(true)
        .build();
    let right_sw = ScrolledWindow::builder()
        .child(&unit_list)
        .vexpand(true)
        .build();

    let paned = Paned::new(Orientation::Horizontal);
    paned.set_start_child(Some(&left_sw));
    paned.set_end_child(Some(&right_sw));
    paned.set_position(240);
    paned.set_vexpand(true);

    let desc_card = GtkBox::new(Orientation::Vertical, 4);
    desc_card.add_css_class("molinux-card");
    desc_card.append(&desc_lbl);

    root.append(&paned);
    root.append(&desc_card);
    win.set_child(Some(&root));

    let selected_cat: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    let selected_unit: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    let filtered_cats: Rc<RefCell<Vec<usize>>> =
        Rc::new(RefCell::new((0..catalog.categories.len()).collect()));
    let suppress: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));

    let render_units: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let render_impl: Rc<dyn Fn()> = {
        let catalog = catalog.clone();
        let selected_cat = selected_cat.clone();
        let selected_unit = selected_unit.clone();
        let unit_list = unit_list.clone();
        let val_entry = val_entry.clone();
        let active_unit_lbl = active_unit_lbl.clone();
        let desc_lbl = desc_lbl.clone();
        let search_entry = search_entry.clone();
        Rc::new(move || {
            while let Some(c) = unit_list.first_child() {
                unit_list.remove(&c);
            }
            let cidx = *selected_cat.borrow();
            let Some(cat): Option<&CategorySpec> = catalog.categories.get(cidx) else {
                return;
            };
            let uidx = (*selected_unit.borrow()).min(cat.units.len().saturating_sub(1));
            let base_val = cat
                .units
                .get(uidx)
                .and_then(|u| to_base(u, &val_entry.text()).ok());

            if let Some(u) = cat.units.get(uidx) {
                active_unit_lbl.set_text(&format!("{} ({}):", u.name, u.symbol));
                desc_lbl.set_text(if u.description.is_empty() {
                    &u.name
                } else {
                    &u.description
                });
            }

            let filter = search_entry.text().to_ascii_lowercase();
            let cat_matches = filter.is_empty()
                || cat.category.to_ascii_lowercase().contains(&filter);
            for (i, u) in cat.units.iter().enumerate() {
                if !cat_matches
                    && !u.name.to_ascii_lowercase().contains(&filter)
                    && !u.symbol.to_ascii_lowercase().contains(&filter)
                {
                    continue;
                }
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.set_margin_top(4);
                row.set_margin_bottom(4);
                row.set_margin_start(6);
                row.set_margin_end(6);

                let name_lbl = Label::new(Some(&u.name));
                name_lbl.set_hexpand(true);
                name_lbl.set_halign(Align::Start);

                let conv = base_val
                    .map(|bv| from_base(u, bv))
                    .unwrap_or_else(|| "—".to_string());
                let val_lbl = Label::new(None);
                val_lbl.set_markup(&format!(
                    "<b>{}</b> <span alpha='70%'>{}</span>",
                    glib::markup_escape_text(&conv),
                    glib::markup_escape_text(&u.symbol)
                ));
                row.append(&name_lbl);
                row.append(&val_lbl);

                let lr = gtk4::ListBoxRow::new();
                lr.set_child(Some(&row));
                // Encode original unit index inside widget name so row lookup works even when filtered
                lr.set_widget_name(&i.to_string());
                unit_list.append(&lr);
            }
        })
    };
    *render_units.borrow_mut() = Some(render_impl.clone());

    let populate_cats = {
        let catalog = catalog.clone();
        let cat_list = cat_list.clone();
        let filtered_cats = filtered_cats.clone();
        let search_entry = search_entry.clone();
        Rc::new(move || {
            while let Some(c) = cat_list.first_child() {
                cat_list.remove(&c);
            }
            let filter = search_entry.text().to_ascii_lowercase();
            let mut fvec = Vec::new();
            for (idx, c) in catalog.categories.iter().enumerate() {
                let matches = filter.is_empty()
                    || c.category.to_ascii_lowercase().contains(&filter)
                    || c.units.iter().any(|u| {
                        u.name.to_ascii_lowercase().contains(&filter)
                            || u.symbol.to_ascii_lowercase().contains(&filter)
                    });
                if matches {
                    fvec.push(idx);
                    let lbl = Label::new(Some(&c.category));
                    lbl.set_halign(Align::Start);
                    lbl.set_margin_top(4);
                    lbl.set_margin_bottom(4);
                    lbl.set_margin_start(6);
                    cat_list.append(&lbl);
                }
            }
            *filtered_cats.borrow_mut() = fvec;
        })
    };
    populate_cats();
    render_impl();

    {
        let selected_cat = selected_cat.clone();
        let selected_unit = selected_unit.clone();
        let filtered_cats = filtered_cats.clone();
        let render = render_impl.clone();
        cat_list.connect_row_selected(move |_, row| {
            if let Some(r) = row {
                let ridx = r.index() as usize;
                if let Some(&cidx) = filtered_cats.borrow().get(ridx) {
                    *selected_cat.borrow_mut() = cidx;
                    *selected_unit.borrow_mut() = 0;
                    render();
                }
            }
        });
    }

    {
        let selected_unit = selected_unit.clone();
        let suppress = suppress.clone();
        let render = render_impl.clone();
        unit_list.connect_row_selected(move |_, row| {
            if *suppress.borrow() {
                return;
            }
            if let Some(r) = row {
                if let Ok(uidx) = r.widget_name().as_str().parse::<usize>() {
                    *selected_unit.borrow_mut() = uidx;
                    *suppress.borrow_mut() = true;
                    render();
                    *suppress.borrow_mut() = false;
                }
            }
        });
    }

    {
        let render = render_impl.clone();
        val_entry.connect_changed(move |_| render());
    }
    {
        let populate = populate_cats.clone();
        let filtered_cats = filtered_cats.clone();
        let selected_cat = selected_cat.clone();
        let render = render_impl.clone();
        search_entry.connect_search_changed(move |_| {
            populate();
            if let Some(&first) = filtered_cats.borrow().first() {
                *selected_cat.borrow_mut() = first;
            }
            render();
        });
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "gonvert",
                "0.2.25 (Revival Rust 2026)",
                "Conversor rápido con 51 categorías y 981 unidades físicas, químicas e informáticas.",
                &[
                    "Phillip Compton <pcompton@proteinmedia.com>",
                    "educa, David Gil & Rodrigo García de Blas Díaz (Molinux)",
                ],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.gonvert")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
