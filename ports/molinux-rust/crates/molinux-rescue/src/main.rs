//! Modern Rust + GTK4 restoration utility honoring the original Molinux `initramfs.rescate`
//! workflow (`/bin/inicio`): safety passphrase `"Estoy seguro de lo que voy a hacer"`,
//! choice to preserve `/home` (`cpshome`) or perform full factory restore (`cpchome`),
//! plus safe system snapshot planning without destructive unintended writes.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Entry, HeaderBar,
    Label, Orientation, ScrolledWindow, TextView,
};
use molinux_core::apply_molinux_css;
use molinux_ui::show_molinux_about;

/// Canonical verbatim confirmation phrase preserved from `/tmp/rescate_inspect/bin/inicio`.
pub const RESCUE_PASSPHRASE: &str = "Estoy seguro de lo que voy a hacer";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePlan {
    pub keep_home: bool,
    pub reinstall_grub: bool,
    pub dry_run: bool,
    pub source_image: String,
    pub commands: Vec<String>,
}

/// Build an explicit auditable restore plan honoring `/bin/inicio` semantics.
pub fn build_restore_plan(keep_home: bool, reinstall_grub: bool, dry_run: bool, source: &str) -> RestorePlan {
    let mut cmds = Vec::new();
    cmds.push(format!("# Origen de rescate: {source}"));
    if keep_home {
        cmds.push("cpshome: Sincronizar directorios del sistema excluyendo /home".to_string());
    } else {
        cmds.push("cpchome: Restauración íntegra incluyendo recreación desde /etc/skel".to_string());
    }
    cmds.push("info: Verificar /etc/fstab, /etc/hosts, locales es_ES.UTF-8".to_string());
    if reinstall_grub {
        cmds.push("update-grub && grub-install (si procede en sistema real)".to_string());
    }
    RestorePlan {
        keep_home,
        reinstall_grub,
        dry_run,
        source_image: source.to_string(),
        commands: cmds,
    }
}

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Programa de Rescate y Restauración Molinux (2026)")
        .default_width(680)
        .default_height(520)
        .build();
    win.add_css_class("molinux-app");

    let header = HeaderBar::new();
    let about_btn = Button::with_label("Acerca de");
    header.pack_end(&about_btn);
    win.set_titlebar(Some(&header));

    let root = GtkBox::new(Orientation::Vertical, 10);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_margin_start(14);
    root.set_margin_end(14);

    let warn = GtkBox::new(Orientation::Vertical, 6);
    warn.add_css_class("molinux-banner");
    let title = Label::new(None);
    title.set_markup("<b>Sistema de Rescate Molinux Merlín / Revival 2026</b>");
    title.set_halign(Align::Start);
    let desc = Label::new(Some(
        "Inspirado directamente en el entorno clásico de partición de rescate (initramfs.rescate).\nPermite restaurar el sistema base conservando sus configuraciones y archivos de usuario o crear una copia limpia.",
    ));
    desc.set_halign(Align::Start);
    desc.set_wrap(true);
    warn.append(&title);
    warn.append(&desc);
    root.append(&warn);

    let opts = GtkBox::new(Orientation::Vertical, 6);
    opts.add_css_class("molinux-card");
    let keep_home_cb =
        CheckButton::with_label("¿Quiere mantener su antigua configuración y datos de usuario (/home)?");
    keep_home_cb.set_active(true);
    let grub_cb = CheckButton::with_label("Reinstalar arranque GRUB y regenerar locale es_ES.UTF-8");
    grub_cb.set_active(true);
    let dry_run_cb = CheckButton::with_label("Modo simulación segura (solo mostrar plan de rescate)");
    dry_run_cb.set_active(true);

    let src_entry = Entry::builder()
        .text("/rescue/squash/rescate.squashfs")
        .placeholder_text("Ruta a imagen SquashFS de rescate o instantánea del sistema")
        .build();

    opts.append(&keep_home_cb);
    opts.append(&grub_cb);
    opts.append(&dry_run_cb);
    opts.append(&Label::new(Some("Imagen o punto de restauración:")));
    opts.append(&src_entry);
    root.append(&opts);

    // Classic Molinux rescue confirmation phrase gate
    let confirm_card = GtkBox::new(Orientation::Vertical, 6);
    confirm_card.add_css_class("molinux-card");
    let prompt_lbl = Label::new(None);
    prompt_lbl.set_markup(&format!(
        "Para desbloquear la ejecución, escriba exactamente:\n<b>{}</b>",
        RESCUE_PASSPHRASE
    ));
    prompt_lbl.set_halign(Align::Start);
    let phrase_entry = Entry::builder()
        .placeholder_text(RESCUE_PASSPHRASE)
        .build();
    let run_btn = Button::with_label("Generar Plan / Ejecutar Rescate");
    run_btn.add_css_class("molinux-accent");
    run_btn.set_sensitive(false);
    confirm_card.append(&prompt_lbl);
    confirm_card.append(&phrase_entry);
    confirm_card.append(&run_btn);
    root.append(&confirm_card);

    let log_view = TextView::builder()
        .editable(false)
        .wrap_mode(gtk4::WrapMode::WordChar)
        .build();
    log_view.add_css_class("molinux-tape");
    let log_sw = ScrolledWindow::builder()
        .child(&log_view)
        .vexpand(true)
        .build();
    root.append(&log_sw);

    win.set_child(Some(&root));

    {
        let rb = run_btn.clone();
        phrase_entry.connect_changed(move |e| {
            rb.set_sensitive(e.text().trim() == RESCUE_PASSPHRASE);
        });
    }

    {
        let lv = log_view.clone();
        run_btn.connect_clicked(move |_| {
            let plan = build_restore_plan(
                keep_home_cb.is_active(),
                grub_cb.is_active(),
                dry_run_cb.is_active(),
                src_entry.text().trim(),
            );
            let mut msg = String::new();
            msg.push_str(if plan.dry_run {
                "=== SIMULACIÓN SEGURA COMPLETADA ===\n"
            } else {
                "=== COMPROBACIÓN PREVIA DE RESTAURACIÓN ===\n"
            });
            for step in &plan.commands {
                msg.push_str(&format!("• {step}\n"));
            }
            if !plan.dry_run && !std::path::Path::new(&plan.source_image).exists() {
                msg.push_str(&format!(
                    "\n[AVISO] No existe '{}' en este equipo; ejecútese desde Live/Rescate con la partición /rescue montada.\n",
                    plan.source_image
                ));
            }
            lv.buffer().set_text(&msg);
        });
    }

    {
        let w = win.clone();
        about_btn.connect_clicked(move |_| {
            show_molinux_about(
                Some(w.upcast_ref()),
                "Rescate Molinux",
                "2026.6.2",
                "Utilidad gráfica de restauración inspirada en el sistema de rescate de Molinux.",
                &["Equipo Molinux / Hispafuentes", "MoLinux Revival 2026"],
            );
        });
    }

    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.rescue")
        .build();
    app.connect_activate(build_ui);
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passphrase_and_plan_preserve_home_choice() {
        assert_eq!(RESCUE_PASSPHRASE, "Estoy seguro de lo que voy a hacer");
        let p_keep = build_restore_plan(true, true, true, "/rescue/squash/rescate.squashfs");
        assert!(p_keep.commands.iter().any(|c| c.starts_with("cpshome:")));
        let p_wipe = build_restore_plan(false, true, true, "/rescue/squash/rescate.squashfs");
        assert!(p_wipe.commands.iter().any(|c| c.starts_with("cpchome:")));
    }
}
