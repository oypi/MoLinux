//! Modern GNOME/Libadwaita GUI (`molinux-fleet`) for managing hundreds of school laptops:
//! Wi-Fi / 802.1X + MAC policies + automatic MAC->Hostname provisioning + Ansible inventory.

use adw::prelude::*;
use adw::{
    ActionRow, Application, ApplicationWindow, Banner, EntryRow, HeaderBar, PasswordEntryRow,
    PreferencesGroup, PreferencesPage, ViewStack, ViewSwitcher,
};
use gtk4::glib;
use gtk4::{Align, Box as GtkBox, Button, DropDown, Label, Orientation, ScrolledWindow, StringList, TextView};
use molinux_core::apply_molinux_css;
use molinux_fleet_rs::{
    DEFAULT_LOCKDOWN_DCONF_PATH, DEFAULT_MAC_MAP_PATH, DEFAULT_NM_CONN_DIR,
    DEFAULT_SYSTEMD_NET_DIR, DEFAULT_USB_LOCK_PATH, MacPolicy, SchoolRole, WifiProfile, WifiSecurity,
    apply_hostname_if_root, apply_mac_now, apply_user_role, current_hostname, diagnose_fleet,
    discover_interfaces, enable_ufw_baseline, match_local_mac_entry, parse_mac_map_csv,
    render_ansible_inventory, render_mac_inventory_csv, render_systemd_link, save_nmconnection,
    scan_path_clamav, set_student_lockdown, set_usb_storage_lock,
};
use molinux_ui::show_molinux_about;
use std::fs;
use std::path::PathBuf;

fn build_ui(app: &Application) {
    apply_molinux_css();

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Molinux Fleet — Administración Masiva de Portátiles")
        .default_width(880)
        .default_height(640)
        .build();

    let stack = ViewStack::new();
    let switcher = ViewSwitcher::builder()
        .stack(&stack)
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
                "Molinux Fleet",
                "7.0.2604",
                "Despliegue masivo de Wi-Fi 802.1X, direcciones MAC, seguridad escolar, clonado por tabla MAC e inventario Ansible para coordinadores TIC.",
                &[
                    "oneypi (oypi) — Molinux 7.0 «Cervantes» (GPL-3.0)",
                    "Proyecto comunitario independiente para centros educativos de Castilla-La Mancha",
                ],
            )
        }
    });
    header.pack_end(&about_btn);

    let status_banner = Banner::new("Listo para configurar red escolar, MAC y aprovisionamiento de flota.");
    status_banner.set_revealed(true);

    // ------------------------------------------------------------------
    // Page 1: Network & MAC Policy per interface
    // ------------------------------------------------------------------
    let p_net = PreferencesPage::new();
    let nic_grp = PreferencesGroup::builder()
        .title("Interfaces de Red y Direcciones MAC Reales")
        .description("Inspeccione las tarjetas detectadas o aplique políticas systemd.link y MAC controlada.")
        .build();
    let ifaces = discover_interfaces();
    for nic in &ifaces {
        let row = ActionRow::builder()
            .title(&format!("{} ({})", nic.name, if nic.is_wireless { "Wi-Fi" } else { "Ethernet" }))
            .subtitle(&format!("MAC: {} · Estado: {} · Driver: {}", nic.mac, nic.operstate, nic.driver))
            .build();
        nic_grp.add(&row);
    }

    let mac_grp = PreferencesGroup::builder()
        .title("Configuración de MAC de Interfaz")
        .build();
    let iface_names: Vec<String> = if ifaces.is_empty() {
        vec!["eth0".to_string()]
    } else {
        ifaces.iter().map(|i| i.name.clone()).collect()
    };
    let iface_refs: Vec<&str> = iface_names.iter().map(String::as_str).collect();
    let iface_dd = DropDown::new(Some(StringList::new(&iface_refs)), Option::<gtk4::Expression>::None);
    let iface_row = ActionRow::builder().title("Interfaz destino").build();
    iface_row.add_suffix(&iface_dd);

    let mac_pol_dd = DropDown::new(
        Some(StringList::new(&["Permanente", "Aleatoria (privacidad)", "MAC fija personalizada"])),
        Option::<gtk4::Expression>::None,
    );
    let mac_pol_row = ActionRow::builder().title("Política MAC").build();
    mac_pol_row.add_suffix(&mac_pol_dd);

    let custom_mac_row = EntryRow::builder().title("MAC fija (si aplica, ej. 02:aa:bb:cc:dd:ee)").build();
    let apply_mac_btn = Button::with_label("Aplicar y Guardar regla systemd.link");
    apply_mac_btn.add_css_class("suggested-action");
    apply_mac_btn.set_margin_top(8);

    mac_grp.add(&iface_row);
    mac_grp.add(&mac_pol_row);
    mac_grp.add(&custom_mac_row);
    p_net.add(&nic_grp);
    p_net.add(&mac_grp);

    {
        let names = iface_names.clone();
        let i_dd = iface_dd.clone();
        let p_dd = mac_pol_dd.clone();
        let cm_r = custom_mac_row.clone();
        let bn = status_banner.clone();
        apply_mac_btn.connect_clicked(move |_| {
            let iface = &names[i_dd.selected() as usize];
            let pol = match p_dd.selected() {
                1 => MacPolicy::Random,
                2 => MacPolicy::Fixed(cm_r.text().trim().to_string()),
                _ => MacPolicy::Permanent,
            };
            if let MacPolicy::Fixed(ref m) = pol {
                let _ = apply_mac_now(iface, m);
            }
            let safe_iface: String = iface
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            let content = render_systemd_link(iface, false, &pol);
            let fallback_dir = molinux_core::home_dir().join(".local/share/molinux-fleet");
            let target = if fs::metadata(DEFAULT_SYSTEMD_NET_DIR).is_ok() {
                PathBuf::from(DEFAULT_SYSTEMD_NET_DIR).join(format!("10-molinux-{safe_iface}.link"))
            } else {
                let _ = fs::create_dir_all(&fallback_dir);
                fallback_dir.join(format!("10-molinux-{safe_iface}.link"))
            };
            match fs::write(&target, &content) {
                Ok(_) => bn.set_title(&format!("Regla MAC escrita en {}", target.display())),
                Err(_) => {
                    let _ = fs::create_dir_all(&fallback_dir);
                    let fb = fallback_dir.join(format!("10-molinux-{safe_iface}.link"));
                    let _ = fs::write(&fb, &content);
                    bn.set_title(&format!("Requiere root para /etc; previsualización en {}", fb.display()));
                }
            }
        });
    }
    let net_wrap = GtkBox::new(Orientation::Vertical, 10);
    net_wrap.append(&p_net);
    let btn_box = GtkBox::new(Orientation::Horizontal, 8);
    btn_box.set_margin_start(18);
    btn_box.set_margin_end(18);
    btn_box.set_margin_bottom(14);
    btn_box.append(&apply_mac_btn);
    net_wrap.append(&btn_box);
    stack.add_titled_with_icon(&net_wrap, Some("net"), "Redes y MAC", "network-transmit-receive-symbolic");

    // ------------------------------------------------------------------
    // Page 2: School Wi-Fi / 802.1X Profile Builder
    // ------------------------------------------------------------------
    let p_wifi = PreferencesPage::new();
    let wifi_grp = PreferencesGroup::builder()
        .title("Perfil Wi-Fi Escolar (.nmconnection)")
        .description("Genere conexiones listas para distribuir en todos los portátiles del centro.")
        .build();
    let ssid_row = EntryRow::builder().title("SSID Wi-Fi del Centro").build();
    let sec_dd = DropDown::new(
        Some(StringList::new(&["WPA2/WPA3 Personal (PSK)", "WPA-Enterprise Escolar (802.1X PEAP)", "Abierta"])),
        Option::<gtk4::Expression>::None,
    );
    let sec_row = ActionRow::builder().title("Seguridad inalámbrica").build();
    sec_row.add_suffix(&sec_dd);
    let ident_row = EntryRow::builder().title("Usuario EAP (solo 802.1X)").build();
    let pass_row = PasswordEntryRow::builder().title("Contraseña / Clave Wi-Fi").build();
    let dns_row = EntryRow::builder().title("DNS educativo opcional (ej. 1.1.1.3)").build();
    wifi_grp.add(&ssid_row);
    wifi_grp.add(&sec_row);
    wifi_grp.add(&ident_row);
    wifi_grp.add(&pass_row);
    wifi_grp.add(&dns_row);
    p_wifi.add(&wifi_grp);

    let wifi_btn = Button::with_label("Guardar Perfil Wi-Fi para Flota");
    wifi_btn.add_css_class("suggested-action");
    {
        let bn = status_banner.clone();
        wifi_btn.connect_clicked(move |_| {
            let ssid = ssid_row.text().trim().to_string();
            if ssid.is_empty() {
                bn.set_title("Introduzca el SSID de la red Wi-Fi del centro.");
                return;
            }
            let sec = match sec_dd.selected() {
                1 => WifiSecurity::WpaEnterprisePeap,
                2 => WifiSecurity::Open,
                _ => WifiSecurity::WpaPsk,
            };
            let dns: Vec<String> = dns_row
                .text()
                .split([',', ';', ' '])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();
            let prof = WifiProfile {
                ssid,
                security: sec,
                psk_or_password: pass_row.text().to_string(),
                eap_identity: ident_row.text().trim().to_string(),
                dns_servers: dns,
                mac_policy: MacPolicy::Preserve,
                autoconnect_priority: 10,
            };
            let fb_wifi = molinux_core::home_dir().join(".local/share/molinux-fleet/wifi");
            let dest = save_nmconnection(&prof, PathBuf::from(DEFAULT_NM_CONN_DIR).as_path())
                .or_else(|_| save_nmconnection(&prof, &fb_wifi));
            match dest {
                Ok(p) => bn.set_title(&format!("Perfil NetworkManager generado en {}", p.display())),
                Err(e) => bn.set_title(&format!("Error guardando perfil: {e}")),
            }
        });
    }
    let wifi_wrap = GtkBox::new(Orientation::Vertical, 10);
    wifi_wrap.append(&p_wifi);
    let wb = GtkBox::new(Orientation::Horizontal, 8);
    wb.set_margin_start(18);
    wb.set_margin_bottom(14);
    wb.append(&wifi_btn);
    wifi_wrap.append(&wb);
    stack.add_titled_with_icon(&wifi_wrap, Some("wifi"), "Wi-Fi Escolar", "network-wireless-signal-excellent-symbolic");

    // ------------------------------------------------------------------
    // Page 3: Mass Provisioning CSV MAC->Hostname & Ansible Export
    // ------------------------------------------------------------------
    let prov_box = GtkBox::new(Orientation::Vertical, 12);
    prov_box.set_margin_top(14);
    prov_box.set_margin_bottom(14);
    prov_box.set_margin_start(18);
    prov_box.set_margin_end(18);

    let info_lbl = Label::builder()
        .label("Tabla de aprovisionamiento CSV (MAC;Hostname;Aula) tras clonar portátiles + inventario Ansible:")
        .halign(Align::Start)
        .wrap(true)
        .build();
    prov_box.append(&info_lbl);

    let tv = TextView::builder().monospace(true).vexpand(true).build();
    let sample_csv = fs::read_to_string(DEFAULT_MAC_MAP_PATH)
        .unwrap_or_else(|_| render_mac_inventory_csv(&ifaces, &current_hostname()));
    tv.buffer().set_text(&sample_csv);
    let sw = ScrolledWindow::builder().child(&tv).vexpand(true).build();
    prov_box.append(&sw);

    let row_btns = GtkBox::new(Orientation::Horizontal, 10);
    let apply_map_btn = Button::with_label("Identificar este Equipo por MAC");
    apply_map_btn.add_css_class("suggested-action");
    let export_ans_btn = Button::with_label("Exportar Inventario Ansible");
    row_btns.append(&apply_map_btn);
    row_btns.append(&export_ans_btn);
    prov_box.append(&row_btns);

    {
        let t = tv.clone();
        let ifs = ifaces.clone();
        let bn = status_banner.clone();
        apply_map_btn.connect_clicked(move |_| {
            let buf = t.buffer();
            let raw = buf.text(&buf.start_iter(), &buf.end_iter(), false);
            let entries = parse_mac_map_csv(&raw);
            if let Some(hit) = match_local_mac_entry(&ifs, &entries) {
                match apply_hostname_if_root(&hit.hostname) {
                    Ok(_) => bn.set_title(&format!("Nombre asignado por MAC: {}", hit.hostname)),
                    Err(_) => bn.set_title(&format!("MAC {} coincide con '{}'. Ejecute como administrador para aplicar.", hit.mac, hit.hostname)),
                }
            } else {
                bn.set_title("Ninguna MAC local figura todavía en la tabla.");
            }
        });
    }
    {
        let t = tv.clone();
        let bn = status_banner.clone();
        export_ans_btn.connect_clicked(move |_| {
            let buf = t.buffer();
            let raw = buf.text(&buf.start_iter(), &buf.end_iter(), false);
            let entries = parse_mac_map_csv(&raw);
            let inv = render_ansible_inventory(&entries, "molinuxadmin");
            let sys_out = PathBuf::from("/etc/molinux-fleet/ansible-hosts.ini");
            let out = if fs::write(&sys_out, &inv).is_ok() {
                sys_out
            } else {
                let d = molinux_core::home_dir().join(".local/share/molinux-fleet");
                let _ = fs::create_dir_all(&d);
                let p = d.join("ansible-hosts.ini");
                let _ = fs::write(&p, &inv);
                p
            };
            bn.set_title(&format!("Inventario Ansible exportado en {}", out.display()));
        });
    }

    stack.add_titled_with_icon(&prov_box, Some("fleet"), "Clonado y Ansible", "computer-symbolic");

    // ------------------------------------------------------------------
    // Page 4: School Security Hardening, Diagnostics & ClamAV Check
    // ------------------------------------------------------------------
    let sec_box = GtkBox::new(Orientation::Vertical, 12);
    sec_box.set_margin_top(14);
    sec_box.set_margin_bottom(14);
    sec_box.set_margin_start(18);
    sec_box.set_margin_end(18);

    let sec_hdr = Label::builder()
        .label("Diagnóstico de Centro, Cortafuegos, Bloqueo USB y Antimalware Escolar:")
        .halign(Align::Start)
        .wrap(true)
        .build();
    sec_box.append(&sec_hdr);

    let diag_tv = TextView::builder()
        .editable(false)
        .monospace(true)
        .vexpand(true)
        .build();
    diag_tv.buffer().set_text(&diagnose_fleet().summary_report());
    let diag_sw = ScrolledWindow::builder().child(&diag_tv).vexpand(true).build();
    sec_box.append(&diag_sw);

    let sec_row1 = GtkBox::new(Orientation::Horizontal, 8);
    let diag_btn = Button::with_label("Actualizar Diagnóstico");
    diag_btn.add_css_class("suggested-action");
    let ufw_btn = Button::with_label("Activar Cortafuegos UFW");
    let scan_btn = Button::with_label("Analizar /home y /media (ClamAV)");
    sec_row1.append(&diag_btn);
    sec_row1.append(&ufw_btn);
    sec_row1.append(&scan_btn);
    sec_box.append(&sec_row1);

    let sec_row2 = GtkBox::new(Orientation::Horizontal, 8);
    let usb_lock_btn = Button::with_label("Bloquear Pendrives USB");
    let usb_unlock_btn = Button::with_label("Permitir USB (con noexec)");
    let stu_lock_btn = Button::with_label("Modo Examen/Alumnado Seguro");
    let stu_unlock_btn = Button::with_label("Restaurar Sesión Estándar");
    sec_row2.append(&usb_lock_btn);
    sec_row2.append(&usb_unlock_btn);
    sec_row2.append(&stu_lock_btn);
    sec_row2.append(&stu_unlock_btn);
    sec_box.append(&sec_row2);

    // Role isolation strip: Student (no sudo + hidden teacher/admin tools) vs Teacher vs Admin
    let role_row = GtkBox::new(Orientation::Horizontal, 8);
    let user_entry = gtk4::Entry::builder()
        .text("alumno")
        .placeholder_text("Usuario")
        .width_chars(12)
        .build();
    let role_dd = DropDown::new(
        Some(StringList::new(&[
            "Perfil Alumno (Sin sudo · Menú limitado)",
            "Perfil Profesorado (PDI + TCOS Monitor)",
            "Perfil Dirección / TIC (Control total)",
        ])),
        None::<gtk4::Expression>,
    );
    let role_apply_btn = Button::with_label("Aplicar Perfil a Cuenta");
    role_row.append(&Label::new(Some("Cuenta:")));
    role_row.append(&user_entry);
    role_row.append(&role_dd);
    role_row.append(&role_apply_btn);
    sec_box.append(&role_row);

    {
        let bn = status_banner.clone();
        let tv = diag_tv.clone();
        role_apply_btn.connect_clicked(move |_| {
            let role = match role_dd.selected() {
                1 => SchoolRole::Teacher,
                2 => SchoolRole::Admin,
                _ => SchoolRole::Student,
            };
            match apply_user_role(user_entry.text().as_str(), role, true) {
                Ok(m) => {
                    bn.set_title(&m);
                    tv.buffer().set_text(&format!("{m}\n\n{}", diagnose_fleet().summary_report()));
                }
                Err(e) => bn.set_title(&e),
            }
        });
    }

    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        diag_btn.connect_clicked(move |_| {
            tv.buffer().set_text(&diagnose_fleet().summary_report());
            bn.set_title("Diagnóstico completo de centro actualizado.");
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        ufw_btn.connect_clicked(move |_| {
            match enable_ufw_baseline() {
                Ok(m) => bn.set_title(&m),
                Err(e) => bn.set_title(&e),
            }
            tv.buffer().set_text(&diagnose_fleet().summary_report());
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        usb_lock_btn.connect_clicked(move |_| {
            match set_usb_storage_lock(true, PathBuf::from(DEFAULT_USB_LOCK_PATH).as_path()) {
                Ok(m) => bn.set_title(&m),
                Err(e) => bn.set_title(&format!("Requiere root: {e}")),
            }
            tv.buffer().set_text(&diagnose_fleet().summary_report());
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        usb_unlock_btn.connect_clicked(move |_| {
            match set_usb_storage_lock(false, PathBuf::from(DEFAULT_USB_LOCK_PATH).as_path()) {
                Ok(m) => bn.set_title(&m),
                Err(e) => bn.set_title(&format!("Requiere root: {e}")),
            }
            tv.buffer().set_text(&diagnose_fleet().summary_report());
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        stu_lock_btn.connect_clicked(move |_| {
            match set_student_lockdown(true, PathBuf::from(DEFAULT_LOCKDOWN_DCONF_PATH).as_path()) {
                Ok(m) => bn.set_title(&m),
                Err(e) => bn.set_title(&format!("Requiere root: {e}")),
            }
            tv.buffer().set_text(&diagnose_fleet().summary_report());
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        stu_unlock_btn.connect_clicked(move |_| {
            match set_student_lockdown(false, PathBuf::from(DEFAULT_LOCKDOWN_DCONF_PATH).as_path()) {
                Ok(m) => bn.set_title(&m),
                Err(e) => bn.set_title(&format!("Requiere root: {e}")),
            }
            tv.buffer().set_text(&diagnose_fleet().summary_report());
        });
    }
    {
        let tv = diag_tv.clone();
        let bn = status_banner.clone();
        scan_btn.connect_clicked(move |_| {
            let r1 = scan_path_clamav(PathBuf::from("/home").as_path());
            let r2 = scan_path_clamav(PathBuf::from("/media").as_path());
            tv.buffer().set_text(&format!("{r1}\n\n{r2}"));
            bn.set_title("Análisis antimalware bajo demanda completado.");
        });
    }

    stack.add_titled_with_icon(&sec_box, Some("security"), "Seguridad y Diagnóstico", "security-high-symbolic");

    let layout = GtkBox::new(Orientation::Vertical, 0);
    layout.append(&header);
    layout.append(&status_banner);
    layout.append(&stack);
    win.set_content(Some(&layout));
    win.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("org.molinux.fleet")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
