//! Pure Rust + GTK4 port of KDE3 `Kard` (`kard.c`), preserving `theme1` (House)
//! and `theme2` (Shapes/Colors), 4..24 cards, 1s/2s reveal timer, and move tracking.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, DropDown, Grid, HeaderBar, Label,
    Orientation, Picture, Stack, StringList, ToggleButton,
};
use molinux_core::{apply_molinux_css, resolve_asset};
use molinux_ui::show_molinux_about;
use rand::seq::SliceRandom;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeKind {
    House,
    Shapes,
}

#[derive(Clone)]
struct CardSpec {
    pair_id: usize,
    image_path: Option<PathBuf>,
    fallback_label: String,
}

#[derive(Clone)]
struct CardSlot {
    spec: CardSpec,
    revealed: bool,
    matched: bool,
}

struct GameState {
    cards: Vec<CardSlot>,
    first_pick: Option<usize>,
    locked: bool,
    moves: u32,
    matched_pairs: usize,
    total_pairs: usize,
    delay_ms: u64,
    sound_enabled: bool,
    theme: ThemeKind,
}

const HOUSE_ITEMS: &[(&str, &str)] = &[
    ("ampoule.jpg", "Bombilla"),
    ("argent.jpg", "Dinero"),
    ("bague.jpg", "Anillo"),
    ("bol.jpg", "Cuenco"),
    ("cd.jpg", "Disco"),
    ("livre.jpg", "Libro"),
    ("montre.jpg", "Reloj"),
    ("mug.jpg", "Taza"),
    ("poste.jpg", "Radio"),
    ("table.jpg", "Mesa"),
    ("telephone.jpg", "Teléfono"),
    ("tv.jpg", "Televisor"),
];

const SHAPE_ITEMS: &[(&str, &str, &str)] = &[
    ("bluehex.png", "bluehex2.png", "Hexágono Azul"),
    ("cyancircle.png", "cyancircle2.png", "Círculo Cian"),
    ("greenhex.png", "greenhex2.png", "Hexágono Verde"),
    ("greenstar.png", "greenstar2.png", "Estrella Verde"),
    ("orangecircle.png", "orangecircle2.png", "Círculo Naranja"),
    ("oval.png", "oval2.png", "Óvalo"),
    ("redsquare.png", "redsquare2.png", "Cuadrado Rojo"),
    ("rhombus.png", "rhombus2.png", "Rombo"),
    ("star.png", "star2.png", "Estrella"),
    ("trapez.png", "trapez2.png", "Trapecio"),
    ("triangle.png", "triangle2.png", "Triángulo"),
    ("violetsquare.png", "violetsquare2.png", "Cuadrado Violeta"),
];

fn find_pic(rel: &str) -> Option<PathBuf> {
    let sys = format!("/usr/share/apps/kard/pics/{rel}");
    let sys_alt = format!("/usr/share/molinux/kard/pics/{rel}");
    let asset = format!("assets/apps/kard/pics/{rel}");
    resolve_asset(&[&sys, &sys_alt, &asset])
}

fn generate_deck(total_cards: usize, theme: ThemeKind) -> Vec<CardSlot> {
    let pairs = (total_cards / 2).min(12).max(2);
    let mut specs = Vec::with_capacity(pairs * 2);

    match theme {
        ThemeKind::House => {
            for (pid, (file, name)) in HOUSE_ITEMS.iter().take(pairs).enumerate() {
                let path = find_pic(&format!("theme1/{file}"));
                for _ in 0..2 {
                    specs.push(CardSpec {
                        pair_id: pid,
                        image_path: path.clone(),
                        fallback_label: (*name).to_string(),
                    });
                }
            }
        }
        ThemeKind::Shapes => {
            for (pid, (f1, f2, name)) in SHAPE_ITEMS.iter().take(pairs).enumerate() {
                specs.push(CardSpec {
                    pair_id: pid,
                    image_path: find_pic(&format!("theme2/{f1}")),
                    fallback_label: (*name).to_string(),
                });
                specs.push(CardSpec {
                    pair_id: pid,
                    image_path: find_pic(&format!("theme2/{f2}")),
                    fallback_label: (*name).to_string(),
                });
            }
        }
    }

    let mut rng = rand::rng();
    specs.shuffle(&mut rng);
    specs
        .into_iter()
        .map(|spec| CardSlot {
            spec,
            revealed: false,
            matched: false,
        })
        .collect()
}

fn build_ui(app: &Application) {
    apply_molinux_css();

    let state = Rc::new(RefCell::new(GameState {
        cards: generate_deck(12, ThemeKind::House),
        first_pick: None,
        locked: false,
        moves: 0,
        matched_pairs: 0,
        total_pairs: 6,
        delay_ms: 1000,
        sound_enabled: true,
        theme: ThemeKind::House,
    }));

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Kard — Juego de Memoria (Molinux Edu)")
        .default_width(720)
        .default_height(580)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let new_btn = Button::with_label("Nueva partida");
    new_btn.add_css_class("molinux-accent");
    let about_btn = Button::with_label("Acerca de");
    header.pack_start(&new_btn);
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 10);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(10);
    root.set_margin_end(10);

    // Controls strip preserving original Kard options
    let ctrl = GtkBox::new(Orientation::Horizontal, 8);
    let count_dd = DropDown::new(
        Some(StringList::new(&[
            "4 cartas", "8 cartas", "12 cartas", "16 cartas", "20 cartas", "24 cartas",
        ])),
        None::<gtk4::Expression>,
    );
    count_dd.set_selected(2);

    let theme_dd = DropDown::new(
        Some(StringList::new(&[
            "Tema Casa (Fotos)",
            "Tema Colores y Formas",
        ])),
        None::<gtk4::Expression>,
    );
    let timer_dd = DropDown::new(
        Some(StringList::new(&["Mostrar 1 segundo", "Mostrar 2 segundos"])),
        None::<gtk4::Expression>,
    );
    let sound_btn = ToggleButton::with_label("Sonido");
    sound_btn.set_active(true);

    let status_lbl = Label::new(Some("Parejas: 0 / 6  |  Intentos: 0"));
    status_lbl.set_hexpand(true);
    status_lbl.set_halign(gtk4::Align::End);

    ctrl.append(&count_dd);
    ctrl.append(&theme_dd);
    ctrl.append(&timer_dd);
    ctrl.append(&sound_btn);
    ctrl.append(&status_lbl);
    root.append(&ctrl);

    let grid = Grid::builder()
        .row_spacing(8)
        .column_spacing(8)
        .row_homogeneous(true)
        .column_homogeneous(true)
        .hexpand(true)
        .vexpand(true)
        .build();
    root.append(&grid);
    win.set_child(Some(&root));

    let card_stacks: Rc<RefCell<Vec<Stack>>> = Rc::new(RefCell::new(Vec::new()));
    let card_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));

    let update_status = {
        let state = state.clone();
        let status_lbl = status_lbl.clone();
        Rc::new(move || {
            let st = state.borrow();
            if st.matched_pairs == st.total_pairs {
                status_lbl.set_markup(&format!(
                    "<b>¡Completado en {} intentos!</b>",
                    st.moves
                ));
            } else {
                status_lbl.set_text(&format!(
                    "Parejas: {} / {}  |  Intentos: {}",
                    st.matched_pairs, st.total_pairs, st.moves
                ));
            }
        })
    };

    let rebuild_board: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let rebuild_impl: Rc<dyn Fn()> = {
        let state = state.clone();
        let grid = grid.clone();
        let card_stacks = card_stacks.clone();
        let card_buttons = card_buttons.clone();
        let update_status = update_status.clone();
        Rc::new(move || {
            while let Some(child) = grid.first_child() {
                grid.remove(&child);
            }
            card_stacks.borrow_mut().clear();
            card_buttons.borrow_mut().clear();

            let n = state.borrow().cards.len();
            let cols = match n {
                4 => 2,
                8 | 12 | 16 => 4,
                20 => 5,
                _ => 6,
            };

            let slots = state.borrow().cards.clone();
            for (idx, slot) in slots.into_iter().enumerate() {
                let stack = Stack::new();
                stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
                stack.set_transition_duration(140);

                let back_lbl = Label::new(Some("★"));
                back_lbl.set_markup("<span size='24000' foreground='#8f1a33'>★</span>");
                stack.add_named(&back_lbl, Some("back"));

                if let Some(ref p) = slot.spec.image_path {
                    let pic = Picture::for_file(&gtk4::gio::File::for_path(p));
                    pic.set_can_shrink(true);
                    stack.add_named(&pic, Some("front"));
                } else {
                    let fl = Label::new(Some(&slot.spec.fallback_label));
                    fl.set_wrap(true);
                    stack.add_named(&fl, Some("front"));
                }
                stack.set_visible_child_name(if slot.revealed || slot.matched {
                    "front"
                } else {
                    "back"
                });

                let btn = Button::builder().child(&stack).build();
                btn.add_css_class("molinux-card");
                let r = (idx / cols) as i32;
                let c = (idx % cols) as i32;
                grid.attach(&btn, c, r, 1, 1);

                card_stacks.borrow_mut().push(stack);
                card_buttons.borrow_mut().push(btn.clone());

                let state = state.clone();
                let stacks = card_stacks.clone();
                let buttons = card_buttons.clone();
                let up_st = update_status.clone();
                btn.connect_clicked(move |b| {
                    let mut st = state.borrow_mut();
                    if st.locked || st.cards[idx].revealed || st.cards[idx].matched {
                        return;
                    }
                    st.cards[idx].revealed = true;
                    stacks.borrow()[idx].set_visible_child_name("front");

                    match st.first_pick {
                        None => {
                            st.first_pick = Some(idx);
                        }
                        Some(prev) => {
                            st.moves += 1;
                            st.first_pick = None;
                            if st.cards[prev].spec.pair_id == st.cards[idx].spec.pair_id {
                                st.cards[prev].matched = true;
                                st.cards[idx].matched = true;
                                st.matched_pairs += 1;
                                buttons.borrow()[prev].set_sensitive(false);
                                b.set_sensitive(false);
                                drop(st);
                                up_st();
                            } else {
                                if st.sound_enabled {
                                    b.error_bell();
                                }
                                st.locked = true;
                                let delay = st.delay_ms;
                                drop(st);
                                up_st();
                                let state_cb = state.clone();
                                let stacks_cb = stacks.clone();
                                glib::timeout_add_local_once(
                                    Duration::from_millis(delay),
                                    move || {
                                        let mut s = state_cb.borrow_mut();
                                        s.cards[prev].revealed = false;
                                        s.cards[idx].revealed = false;
                                        s.locked = false;
                                        let sb = stacks_cb.borrow();
                                        if prev < sb.len() && idx < sb.len() {
                                            sb[prev].set_visible_child_name("back");
                                            sb[idx].set_visible_child_name("back");
                                        }
                                    },
                                );
                            }
                        }
                    }
                });
            }
            update_status();
        })
    };
    *rebuild_board.borrow_mut() = Some(rebuild_impl.clone());
    rebuild_impl();

    let reset_game = {
        let state = state.clone();
        let count_dd = count_dd.clone();
        let theme_dd = theme_dd.clone();
        let timer_dd = timer_dd.clone();
        let rebuild = rebuild_impl.clone();
        Rc::new(move || {
            let cards_count = match count_dd.selected() {
                0 => 4,
                1 => 8,
                2 => 12,
                3 => 16,
                4 => 20,
                _ => 24,
            };
            let theme = if theme_dd.selected() == 0 {
                ThemeKind::House
            } else {
                ThemeKind::Shapes
            };
            let delay_ms = if timer_dd.selected() == 0 { 1000 } else { 2000 };
            {
                let mut st = state.borrow_mut();
                st.cards = generate_deck(cards_count, theme);
                st.first_pick = None;
                st.locked = false;
                st.moves = 0;
                st.matched_pairs = 0;
                st.total_pairs = st.cards.len() / 2;
                st.delay_ms = delay_ms;
                st.theme = theme;
            }
            rebuild();
        })
    };

    {
        let r = reset_game.clone();
        new_btn.connect_clicked(move |_| r());
    }
    {
        let r = reset_game.clone();
        count_dd.connect_selected_notify(move |_| r());
    }
    {
        let r = reset_game.clone();
        theme_dd.connect_selected_notify(move |_| r());
    }
    {
        let s = state.clone();
        timer_dd.connect_selected_notify(move |dd| {
            s.borrow_mut().delay_ms = if dd.selected() == 0 { 1000 } else { 2000 };
        });
    }
    {
        let s = state.clone();
        sound_btn.connect_toggled(move |b| {
            s.borrow_mut().sound_enabled = b.is_active();
        });
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Kard — Memoria",
                "0.1 (Revival Rust 2026)",
                "Juego educativo de memoria visual con los temas originales Casa y Formas.",
                &[
                    "Autores originales de Kard (KDE-Edu)",
                    "Fernando Sancho, David Gil, José Emiliano Gómez, Rodrigo García de Blas Díaz (Molinux)",
                ],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.kard")
        .build();
    app.connect_activate(build_ui);
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pairs_for_all_sizes() {
        for &n in &[4_usize, 8, 12, 16, 20, 24] {
            let deck = generate_deck(n, ThemeKind::House);
            assert_eq!(deck.len(), n);
            let mut counts = vec![0_usize; n / 2];
            for slot in deck {
                counts[slot.spec.pair_id] += 1;
            }
            assert!(counts.iter().all(|&c| c == 2));
        }
    }
}
