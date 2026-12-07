//! GTK4 + GIO/UDisks2 port of `mount-systray` (originally Junta de Andalucía / Molinux):
//! monitors mounted removable volumes, allows opening in file manager or safely unmounting,
//! and mirrors the classic tray menu actions.

use gtk4::gio;
use gtk4::gio::prelude::*;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, HeaderBar, Label,
    ListBox, Orientation, ScrolledWindow,
};
use molinux_core::apply_molinux_css;
use molinux_ui::show_molinux_about;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct MountedMedia {
    pub name: String,
    pub root_path: String,
    pub can_unmount: bool,
    pub is_removable: bool,
}

fn collect_mounts(monitor: &gio::VolumeMonitor) -> Vec<(MountedMedia, Option<gio::Mount>)> {
    let mut out = Vec::new();
    for m in monitor.mounts() {
        let can_unmount = m.can_unmount() || m.can_eject();
        if !can_unmount {
            continue;
        }
        let root_path = m
            .root()
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| m.root().uri().to_string());
        out.push((
            MountedMedia {
                name: m.name().to_string(),
                root_path,
                can_unmount,
                is_removable: true,
            },
            Some(m),
        ));
    }
    if out.is_empty() {
        // Fallback scan of /proc/mounts for removable/media mount points
        if let Ok(text) = std::fs::read_to_string("/proc/mounts") {
            for line in text.lines() {
                let mut cols = line.split_whitespace();
                let _dev = cols.next();
                if let Some(mp) = cols.next() {
                    if mp.starts_with("/media/") || mp.starts_with("/run/media/") {
                        out.push((
                            MountedMedia {
                                name: mp.rsplit('/').next().unwrap_or(mp).to_string(),
                                root_path: mp.to_string(),
                                can_unmount: true,
                                is_removable: true,
                            },
                            None,
                        ));
                    }
                }
            }
        }
    }
    out
}

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("mount-systray — Gestor de Medios Extraíbles (Molinux)")
        .default_width(540)
        .default_height(380)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let refresh_btn = Button::with_label("Actualizar");
    let about_btn = Button::with_label("Acerca de");
    header.pack_start(&refresh_btn);
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 10);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_margin_start(12);
    root.set_margin_end(12);

    let list = ListBox::new();
    let sw = ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .build();
    sw.add_css_class("molinux-card");

    let auto_open_cb = CheckButton::with_label("Abrir carpeta automáticamente al conectar");
    let status_lbl = Label::new(Some("Supervisando unidades extraíbles vía GIO / UDisks2."));
    status_lbl.set_halign(Align::Start);

    root.append(&auto_open_cb);
    root.append(&sw);
    root.append(&status_lbl);
    win.set_child(Some(&root));

    let monitor = Rc::new(gio::VolumeMonitor::get());
    let populate: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let populate_impl: Rc<dyn Fn()> = {
        let monitor = monitor.clone();
        let list = list.clone();
        let status_lbl = status_lbl.clone();
        let populate_ref = populate.clone();
        Rc::new(move || {
            while let Some(c) = list.first_child() {
                list.remove(&c);
            }
            let mounts = collect_mounts(&monitor);
            if mounts.is_empty() {
                let empty = Label::new(Some("No hay dispositivos extraíbles montados."));
                empty.set_margin_top(24);
                empty.set_margin_bottom(24);
                list.append(&empty);
                return;
            }
            for (info, gio_mount) in mounts {
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.set_margin_top(8);
                row.set_margin_bottom(8);
                row.set_margin_start(8);
                row.set_margin_end(8);

                let text_col = GtkBox::new(Orientation::Vertical, 2);
                text_col.set_hexpand(true);
                let title = Label::new(None);
                title.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(&info.name)));
                title.set_halign(Align::Start);
                let sub = Label::new(Some(&info.root_path));
                sub.set_halign(Align::Start);
                text_col.append(&title);
                text_col.append(&sub);

                let open_btn = Button::with_label("Abrir");
                let path_open = info.root_path.clone();
                open_btn.connect_clicked(move |_| {
                    let _ = std::process::Command::new("xdg-open").arg(&path_open).spawn();
                });

                let umount_btn = Button::with_label("Desmontar");
                umount_btn.add_css_class("molinux-accent");
                let st = status_lbl.clone();
                let pr = populate_ref.clone();
                let path_um = info.root_path.clone();
                umount_btn.connect_clicked(move |_| {
                    if let Some(ref m) = gio_mount {
                        let st2 = st.clone();
                        let pr2 = pr.clone();
                        m.unmount_with_operation(
                            gio::MountUnmountFlags::NONE,
                            gio::MountOperation::NONE,
                            gio::Cancellable::NONE,
                            move |res| {
                                match res {
                                    Ok(()) => st2.set_text("Dispositivo desmontado con seguridad."),
                                    Err(e) => st2.set_text(&format!("Error al desmontar: {e}")),
                                }
                                if let Some(ref f) = *pr2.borrow() {
                                    f();
                                }
                            },
                        );
                    } else {
                        match std::process::Command::new("udisksctl")
                            .args(["unmount", "-b", &path_um])
                            .status()
                        {
                            Ok(_) => st.set_text("Solicitud de desmontaje enviada."),
                            Err(e) => st.set_text(&format!("Error: {e}")),
                        }
                        if let Some(ref f) = *pr.borrow() {
                            f();
                        }
                    }
                });

                row.append(&text_col);
                row.append(&open_btn);
                row.append(&umount_btn);
                list.append(&row);
            }
        })
    };
    *populate.borrow_mut() = Some(populate_impl.clone());
    populate_impl();

    {
        let p = populate_impl.clone();
        refresh_btn.connect_clicked(move |_| p());
    }
    {
        let p = populate_impl.clone();
        monitor.connect_mount_added(move |_, m| {
            if auto_open_cb.is_active() {
                if let Some(path) = m.root().path() {
                    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
                }
            }
            p();
        });
    }
    {
        let p = populate_impl.clone();
        monitor.connect_mount_removed(move |_, _| p());
    }
    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "mount-systray",
                "0.4 (Revival Rust 2026)",
                "Gestor y supervisor seguro de dispositivos extraíbles para Molinux Edu.",
                &[
                    "Roberto Majadas <telemaco@openshine.com>",
                    "Álvaro Peña <apg@openshine.com>",
                    "Alfredo Matas <amatas@emergya.es> (Guadalinex)",
                ],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.mount_systray")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
