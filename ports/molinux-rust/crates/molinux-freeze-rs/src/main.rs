//! GTK 4 Administrator UI for Molinux 2026 Modo Protegido (Optional Amnesic System Protection).

use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar, ViewStack, ViewSwitcher};
use gtk4::glib;
use gtk4::{
    Align, Box as GtkBox, Button, DropDown, Entry, Label, Orientation, PasswordEntry,
    ScrolledWindow, SpinButton, StringList, TextView,
};
use molinux_core::apply_molinux_css;
use molinux_freeze_rs::{
    DEFAULT_AUTH_PATH, DEFAULT_CONFIG_PATH, DEFAULT_INITRAMFS_HOOK, EphemeralBacking, FreezeMode,
    PersistentPartition, create_auth_record, discover_partitions, is_currently_frozen_session,
    load_auth, load_config, render_initramfs_script, save_auth, save_config, verify_password,
};
use molinux_ui::show_molinux_about;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

fn local_test_paths() -> (PathBuf, PathBuf) {
    if PathBuf::from(DEFAULT_CONFIG_PATH)
        .parent()
        .map(|p| p.exists())
        .unwrap_or(false)
        && fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open("/etc/molinux-freeze/.rw_check")
            .and_then(|_| fs::remove_file("/etc/molinux-freeze/.rw_check"))
            .is_ok()
    {
        (
            PathBuf::from(DEFAULT_CONFIG_PATH),
            PathBuf::from(DEFAULT_AUTH_PATH),
        )
    } else {
        let dir = molinux_core::ensure_config_dir("molinux-freeze")
            .unwrap_or_else(|_| PathBuf::from("/tmp/molinux-freeze"));
        (dir.join("config.json"), dir.join("auth.json"))
    }
}

fn build_ui(app: &Application) {
    apply_molinux_css();

    let (cfg_path, auth_path) = local_test_paths();
    let state = Rc::new(RefCell::new(load_config(&cfg_path)));
    let partitions = Rc::new(discover_partitions());

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Modo Protegido (Instantánea del Sistema — Opcional)")
        .default_width(840)
        .default_height(640)
        .build();

    let nb = ViewStack::new();
    let switcher = ViewSwitcher::builder()
        .stack(&nb)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();

    let header = HeaderBar::new();
    header.set_title_widget(Some(&switcher));
    let about_btn = Button::with_label("Acerca de");
    about_btn.connect_clicked({
        let w = win.clone();
        move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Modo Protegido Molinux",
                "7.0.2604",
                "Gestión opcional de restauración amnésica por reinicio, particiones persistentes y mantenimiento protegido con contraseña.",
                &["Molinux 7.0 «Cervantes»"],
            )
        }
    });
    header.pack_end(&about_btn);

    let root = GtkBox::new(Orientation::Vertical, 12);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_margin_start(16);
    root.set_margin_end(16);

    // Hero status card
    let banner = GtkBox::new(Orientation::Horizontal, 14);
    banner.add_css_class("molinux-banner");
    let status_lbl = Label::new(None);
    status_lbl.set_hexpand(true);
    status_lbl.set_halign(Align::Start);
    status_lbl.set_wrap(true);
    let active_now = is_currently_frozen_session();
    let cur_mode = state.borrow().mode;
    status_lbl.set_markup(&format!(
        "<big><b>Modo Protegido de Aulas y Equipos Públicos</b></big>\nEstado de sesión: <b>{}</b> · Próximo arranque: <b>{:?}</b> (Función opcional, desactivada por defecto)",
        if active_now { "ACTIVO (Capa Amnésica OverlayFS)" } else { "Normal (Escritura directa en disco)" },
        cur_mode
    ));
    banner.append(&status_lbl);
    root.append(&banner);

    // Authentication / Admin Barrier Strip
    let auth_card = GtkBox::new(Orientation::Horizontal, 10);
    auth_card.add_css_class("molinux-card");
    let pw_entry = PasswordEntry::new();
    pw_entry.set_show_peek_icon(true);
    pw_entry.set_hexpand(true);
    pw_entry.set_placeholder_text(Some(if load_auth(&auth_path).is_some() {
        "Contraseña actual de administrador..."
    } else {
        "Defina la nueva contraseña maestra para habilitar cambios..."
    }));
    let set_pw_btn = Button::with_label(if load_auth(&auth_path).is_some() {
        "Cambiar Contraseña"
    } else {
        "Guardar Contraseña Maestra"
    });
    let auth_status = Label::new(Some(if load_auth(&auth_path).is_some() {
        "Protegido por PBKDF2-SHA256"
    } else {
        "Sin contraseña aún"
    }));
    auth_card.append(&Label::new(Some("Clave Admin:")));
    auth_card.append(&pw_entry);
    auth_card.append(&set_pw_btn);
    auth_card.append(&auth_status);
    root.append(&auth_card);

    let nb = nb;

    // Tab 1: Protection Mode & Backing Layer
    let mode_tab = GtkBox::new(Orientation::Vertical, 12);
    mode_tab.set_margin_top(12);
    mode_tab.set_margin_start(12);
    mode_tab.set_margin_end(12);

    let mode_names = StringList::new(&[
        "Desactivado (Sistema normal — sin molestias)",
        "Congelado / Protegido (Amnésico al reiniciar)",
        "Mantenimiento Temporal (Desbloquear N reinicios)",
        "Descongelado Permanente (Mantener configuración)",
    ]);
    let mode_dd = DropDown::new(Some(mode_names), Option::<gtk4::Expression>::None);
    mode_dd.set_selected(match state.borrow().mode {
        FreezeMode::Disabled => 0,
        FreezeMode::Frozen => 1,
        FreezeMode::ThawedReboots => 2,
        FreezeMode::ThawedPersistent => 3,
    });

    let reboots_spin = SpinButton::with_range(1.0, 20.0, 1.0);
    reboots_spin.set_value((state.borrow().thawed_reboots_left.max(1)) as f64);

    let tmpfs_entry = Entry::builder()
        .text(match &state.borrow().backing {
            EphemeralBacking::Tmpfs { tmpfs_size } => tmpfs_size.clone(),
            _ => "2048M".to_string(),
        })
        .width_chars(12)
        .build();

    let card1 = GtkBox::new(Orientation::Vertical, 10);
    card1.add_css_class("molinux-card");
    card1.append(&Label::builder().label("Estado al próximo reinicio:").halign(Align::Start).build());
    card1.append(&mode_dd);

    let row_maint = GtkBox::new(Orientation::Horizontal, 10);
    row_maint.append(&Label::new(Some("Reinicios en mantenimiento temporal:")));
    row_maint.append(&reboots_spin);
    row_maint.append(&Label::new(Some("   Tamaño capa RAM (tmpfs):")));
    row_maint.append(&tmpfs_entry);
    card1.append(&row_maint);

    let explain = Label::new(Some(
        "• En modo Congelado, la raíz se monta en solo lectura con capa temporal OverlayFS; cualquier archivo borrado, ajuste o cambio fuera de particiones persistentes vuelve a su estado exacto al reiniciar.\n• Si el usuario no necesita esta protección, déjelo en «Desactivado».",
    ));
    explain.set_wrap(true);
    explain.set_halign(Align::Start);
    card1.append(&explain);
    mode_tab.append(&card1);
    nb.add_titled_with_icon(&mode_tab, Some("state"), "Estado y Protección", "security-high-symbolic");

    // Tab 2: Persistent Partitions & Excluded Folders
    let persist_tab = GtkBox::new(Orientation::Vertical, 10);
    persist_tab.set_margin_top(12);
    persist_tab.set_margin_start(12);
    persist_tab.set_margin_end(12);

    let part_card = GtkBox::new(Orientation::Vertical, 8);
    part_card.add_css_class("molinux-card");
    part_card.append(&Label::builder().label("Particiones detectadas para asignar espacio persistente (no se borran al reiniciar):").halign(Align::Start).build());

    let mut part_labels: Vec<String> = vec!["(Solo usar carpetas persistentes sobre backing UUID)".to_string()];
    for p in partitions.iter() {
        part_labels.push(format!("{} · {} ({}) — {} [UUID: {}]", p.path, p.label, p.fstype, p.size_human, p.uuid));
    }
    let part_str_refs: Vec<&str> = part_labels.iter().map(String::as_str).collect();
    let part_dd = DropDown::new(Some(StringList::new(&part_str_refs)), Option::<gtk4::Expression>::None);
    let mp_entry = Entry::builder().placeholder_text("/datos o /home/compartido").text("/datos").build();
    let add_part_btn = Button::with_label("Asignar Partición Persistente");

    let part_row = GtkBox::new(Orientation::Horizontal, 8);
    part_dd.set_hexpand(true);
    part_row.append(&part_dd);
    part_row.append(&mp_entry);
    part_row.append(&add_part_btn);
    part_card.append(&part_row);

    let paths_card = GtkBox::new(Orientation::Vertical, 8);
    paths_card.add_css_class("molinux-card");
    paths_card.append(&Label::builder().label("Rutas y carpetas excluidas del reinicio (una por línea):").halign(Align::Start).build());
    let paths_tv = TextView::new();
    paths_tv.set_vexpand(true);
    paths_tv.buffer().set_text(&state.borrow().persistent_paths.join("\n"));
    let sw_paths = ScrolledWindow::builder().child(&paths_tv).min_content_height(130).build();
    paths_card.append(&sw_paths);

    persist_tab.append(&part_card);
    persist_tab.append(&paths_card);
    nb.add_titled_with_icon(&persist_tab, Some("persist"), "Particiones y Rutas", "drive-harddisk-symbolic");

    // Tab 3: Preview Generated Hook
    let preview_tv = TextView::builder().editable(false).monospace(true).build();
    preview_tv.buffer().set_text(&render_initramfs_script(&state.borrow()));
    let preview_sw = ScrolledWindow::builder().child(&preview_tv).vexpand(true).build();
    nb.add_titled_with_icon(&preview_sw, Some("hook"), "Script Initramfs", "applications-system-symbolic");

    nb.set_vexpand(true);
    root.append(&nb);

    // Bottom Action Bar
    let action_bar = GtkBox::new(Orientation::Horizontal, 10);
    let msg_lbl = Label::builder().label("Listo.").hexpand(true).halign(Align::Start).build();
    let apply_btn = Button::with_label("Guardar y Aplicar Política");
    apply_btn.add_css_class("molinux-accent");
    action_bar.append(&msg_lbl);
    action_bar.append(&apply_btn);
    root.append(&action_bar);

    // Wire password button
    {
        let auth_p = auth_path.clone();
        let pw_e = pw_entry.clone();
        let auth_s = auth_status.clone();
        let msg_l = msg_lbl.clone();
        let btn_lbl = set_pw_btn.clone();
        set_pw_btn.connect_clicked(move |_| {
            let txt = pw_e.text().to_string();
            if txt.trim().len() < 4 {
                msg_l.set_text("La contraseña debe tener al menos 4 caracteres.");
                return;
            }
            let rec = create_auth_record(&txt);
            if save_auth(&auth_p, &rec).is_ok() {
                auth_s.set_text("Contraseña guardada (PBKDF2-SHA256)");
                btn_lbl.set_label("Actualizar Contraseña");
                msg_l.set_text("Contraseña maestra registrada.");
            } else {
                msg_l.set_text("Permiso denegado: ejecute como administrador (pkexec).");
            }
        });
    }

    // Wire add persistent partition button
    {
        let st = Rc::clone(&state);
        let parts = Rc::clone(&partitions);
        let p_dd = part_dd.clone();
        let mp_e = mp_entry.clone();
        let pv = preview_tv.clone();
        let ml = msg_lbl.clone();
        add_part_btn.connect_clicked(move |_| {
            let idx = p_dd.selected() as usize;
            if idx == 0 || idx > parts.len() {
                ml.set_text("Seleccione una partición real de la lista.");
                return;
            }
            let sel = &parts[idx - 1];
            let mp = mp_e.text().trim().to_string();
            if !mp.starts_with('/') {
                ml.set_text("El punto de montaje debe empezar por /.");
                return;
            }
            let mut s = st.borrow_mut();
            if s.persistent_backing_uuid.is_none() {
                s.persistent_backing_uuid = Some(sel.uuid.clone());
            }
            s.persistent_partitions.retain(|x| x.uuid != sel.uuid);
            s.persistent_partitions.push(PersistentPartition {
                uuid: sel.uuid.clone(),
                label: sel.label.clone(),
                mount_point: mp.clone(),
                fstype: sel.fstype.clone(),
                read_write: true,
            });
            pv.buffer().set_text(&render_initramfs_script(&s));
            ml.set_text(&format!("Partición {} asignada a {mp} (persistente).", sel.path));
        });
    }

    // Wire Apply & Save
    {
        let st = Rc::clone(&state);
        let auth_p = auth_path.clone();
        let cfg_p = cfg_path.clone();
        let pw_e = pw_entry.clone();
        let m_dd = mode_dd.clone();
        let r_sp = reboots_spin.clone();
        let tmp_e = tmpfs_entry.clone();
        let p_tv = paths_tv.clone();
        let pv = preview_tv.clone();
        let ml = msg_lbl.clone();
        apply_btn.connect_clicked(move |_| {
            let Some(rec) = load_auth(&auth_p) else {
                ml.set_text("Defina y guarde primero la contraseña maestra arriba.");
                return;
            };
            if !verify_password(&rec, &pw_e.text()) {
                ml.set_text("Contraseña incorrecta: no se aplicaron cambios.");
                return;
            }
            let mut s = st.borrow_mut();
            s.mode = match m_dd.selected() {
                1 => FreezeMode::Frozen,
                2 => FreezeMode::ThawedReboots,
                3 => FreezeMode::ThawedPersistent,
                _ => FreezeMode::Disabled,
            };
            s.thawed_reboots_left = if s.mode == FreezeMode::ThawedReboots {
                r_sp.value() as u32
            } else {
                0
            };
            let tsz = tmp_e.text().trim().to_string();
            s.backing = EphemeralBacking::Tmpfs {
                tmpfs_size: if tsz.is_empty() { "2048M".to_string() } else { tsz },
            };
            let buf = p_tv.buffer();
            let raw_paths = buf.text(&buf.start_iter(), &buf.end_iter(), false);
            s.persistent_paths = raw_paths
                .lines()
                .map(str::trim)
                .filter(|l| l.starts_with('/'))
                .map(ToString::to_string)
                .collect();

            let script = render_initramfs_script(&s);
            pv.buffer().set_text(&script);
            if let Err(e) = save_config(&cfg_p, &s) {
                ml.set_text(&format!("Error al guardar configuración: {e}"));
                return;
            }
            let mut note = format!("Guardado en {}.", cfg_p.display());
            if cfg_p == PathBuf::from(DEFAULT_CONFIG_PATH) {
                if fs::write(DEFAULT_INITRAMFS_HOOK, &script).is_ok() {
                    let _ = Command::new("update-initramfs").arg("-u").spawn();
                    note.push_str(" Hook initramfs actualizado; tendrá efecto tras reiniciar.");
                }
            }
            ml.set_text(&note);
        });
    }

    let outer = GtkBox::new(Orientation::Vertical, 0);
    outer.append(&header);
    outer.append(&root);
    win.set_content(Some(&outer));
    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.freeze")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
