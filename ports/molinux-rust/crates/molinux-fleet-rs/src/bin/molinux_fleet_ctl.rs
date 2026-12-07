//! CLI tool (`molinux-fleet-ctl`) for mass deployment of school laptops.

use clap::{Parser, Subcommand};
use molinux_fleet_rs::{
    DEFAULT_BUNDLE_PATH, DEFAULT_MAC_MAP_PATH, DEFAULT_NM_CONN_DIR, DEFAULT_SYSTEMD_NET_DIR,
    MacPolicy, WifiProfile, WifiSecurity, apply_hostname_if_root, apply_mac_now, current_hostname,
    discover_interfaces, load_bundle, match_local_mac_entry, normalize_mac, parse_mac_map_csv,
    render_ansible_inventory, render_mac_inventory_csv, render_systemd_link, save_bundle,
    save_nmconnection,
};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "molinux-fleet-ctl",
    about = "Despliegue masivo, redes Wi-Fi/802.1X y gestión de MAC para flotas escolares"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Listar interfaces reales y exportar inventario MAC CSV
    Inventory {
        #[arg(long)]
        csv_out: Option<PathBuf>,
    },
    /// Generar conexión Wi-Fi NetworkManager (.nmconnection) lista para clonar
    AddWifi {
        #[arg(long)]
        ssid: String,
        #[arg(long, default_value = "psk", help = "psk | peap | open")]
        security: String,
        #[arg(long, default_value = "")]
        password: String,
        #[arg(long, default_value = "")]
        identity: String,
        #[arg(long, default_value = "preserve", help = "preserve | permanent | random | stable | AA:BB:CC:DD:EE:FF")]
        mac_policy: String,
        #[arg(long, default_value = DEFAULT_NM_CONN_DIR)]
        out_dir: PathBuf,
    },
    /// Cambiar o fijar política MAC (systemd.link o inmediato)
    SetMac {
        #[arg(long)]
        iface: String,
        #[arg(long)]
        mac_or_policy: String,
        #[arg(long)]
        apply_now: bool,
        #[arg(long)]
        persist_link: bool,
    },
    /// Aplicar nombre de equipo automáticamente leyendo tabla CSV MAC;Hostname;Aula
    ApplyMacMap {
        #[arg(long, default_value = DEFAULT_MAC_MAP_PATH)]
        csv_path: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Generar inventario Ansible listo para administrar toda el aula/centro
    ExportAnsible {
        #[arg(long, default_value = DEFAULT_MAC_MAP_PATH)]
        csv_path: PathBuf,
        #[arg(long, default_value = "molinuxadmin")]
        ssh_user: String,
        #[arg(long)]
        output: PathBuf,
    },
    /// Exportar o importar paquete JSON de configuración de centro
    ExportBundle {
        #[arg(long, default_value = DEFAULT_BUNDLE_PATH)]
        bundle: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    ImportBundle {
        #[arg(long)]
        input: PathBuf,
    },
    /// Diagnóstico completo de red, DNIe, UFW, sysctl y seguridad escolar
    Diagnose {
        #[arg(long)]
        json: bool,
    },
    /// Activar o desactivar bloqueo estricto de almacenamiento USB masivo
    SecurityUsb {
        #[arg(long)]
        locked: bool,
    },
    /// Activar cortafuegos UFW base del centro
    SecurityUfw,
    /// Configurar perfil escolar de usuario (student | teacher | admin)
    ApplyRole {
        #[arg(long)]
        user: String,
        #[arg(long, default_value = "student", help = "student | teacher | admin")]
        role: String,
        #[arg(long)]
        create: bool,
    },
}

fn parse_policy(raw: &str) -> MacPolicy {
    match raw.to_lowercase().as_str() {
        "preserve" => MacPolicy::Preserve,
        "permanent" => MacPolicy::Permanent,
        "random" => MacPolicy::Random,
        "stable" => MacPolicy::Stable,
        _ => MacPolicy::Fixed(normalize_mac(raw).unwrap_or_else(|| raw.to_string())),
    }
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Inventory { csv_out } => {
            let ifaces = discover_interfaces();
            let csv = render_mac_inventory_csv(&ifaces, &current_hostname());
            if let Some(out) = csv_out {
                fs::write(&out, &csv).map_err(|e| e.to_string())?;
                println!("Inventario MAC exportado en {}", out.display());
            } else {
                print!("{csv}");
            }
        }
        Cmd::AddWifi {
            ssid,
            security,
            password,
            identity,
            mac_policy,
            out_dir,
        } => {
            let sec = match security.to_lowercase().as_str() {
                "peap" | "eap" | "enterprise" => WifiSecurity::WpaEnterprisePeap,
                "open" | "none" => WifiSecurity::Open,
                _ => WifiSecurity::WpaPsk,
            };
            let prof = WifiProfile {
                ssid,
                security: sec,
                psk_or_password: password,
                eap_identity: identity,
                dns_servers: Vec::new(),
                mac_policy: parse_policy(&mac_policy),
                autoconnect_priority: 10,
            };
            let p = save_nmconnection(&prof, &out_dir).map_err(|e| e.to_string())?;
            println!("Perfil NetworkManager guardado en {}", p.display());
        }
        Cmd::SetMac {
            iface,
            mac_or_policy,
            apply_now,
            persist_link,
        } => {
            let pol = parse_policy(&mac_or_policy);
            if apply_now {
                if let MacPolicy::Fixed(ref m) = pol {
                    apply_mac_now(&iface, m)?;
                    println!("MAC de {iface} cambiada a {m}");
                }
            }
            if persist_link {
                let content = render_systemd_link(&iface, false, &pol);
                let dir = PathBuf::from(DEFAULT_SYSTEMD_NET_DIR);
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let p = dir.join(format!("10-molinux-{iface}.link"));
                fs::write(&p, content).map_err(|e| e.to_string())?;
                println!("Regla systemd.link guardada en {}", p.display());
            }
        }
        Cmd::ApplyMacMap { csv_path, dry_run } => {
            let raw = fs::read_to_string(&csv_path).map_err(|e| e.to_string())?;
            let entries = parse_mac_map_csv(&raw);
            let ifaces = discover_interfaces();
            if let Some(hit) = match_local_mac_entry(&ifaces, &entries) {
                if dry_run {
                    println!("Coincidencia MAC={}: asignaría hostname '{}' (aula '{}')", hit.mac, hit.hostname, hit.room);
                } else {
                    apply_hostname_if_root(&hit.hostname)?;
                    println!("Equipo aprovisionado automáticamente: {}", hit.hostname);
                }
            } else {
                println!("Sin coincidencia de MAC local en {}", csv_path.display());
            }
        }
        Cmd::ExportAnsible {
            csv_path,
            ssh_user,
            output,
        } => {
            let raw = fs::read_to_string(&csv_path).map_err(|e| e.to_string())?;
            let entries = parse_mac_map_csv(&raw);
            let inv = render_ansible_inventory(&entries, &ssh_user);
            fs::write(&output, inv).map_err(|e| e.to_string())?;
            println!("Inventario Ansible guardado en {}", output.display());
        }
        Cmd::ExportBundle { bundle, output } => {
            let b = load_bundle(&bundle);
            save_bundle(&output, &b).map_err(|e| e.to_string())?;
            println!("Paquete maestro exportado a {}", output.display());
        }
        Cmd::ImportBundle { input } => {
            let b = load_bundle(&input);
            save_bundle(PathBuf::from(DEFAULT_BUNDLE_PATH).as_path(), &b).map_err(|e| e.to_string())?;
            for w in &b.wifi_profiles {
                let _ = save_nmconnection(w, PathBuf::from(DEFAULT_NM_CONN_DIR).as_path());
            }
            if !b.proxy_url.is_empty() {
                let _ = fs::create_dir_all("/etc/environment.d");
                let _ = fs::write(
                    "/etc/environment.d/90-molinux-proxy.conf",
                    format!("http_proxy={}\nhttps_proxy={}\n", b.proxy_url, b.proxy_url),
                );
            }
            println!("Configuración de centro '{}' aplicada.", b.school_name);
        }
        Cmd::Diagnose { json } => {
            let diag = molinux_fleet_rs::diagnose_fleet();
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&diag).map_err(|e| e.to_string())?
                );
            } else {
                print!("{}", diag.summary_report());
            }
        }
        Cmd::SecurityUsb { locked } => {
            let msg = molinux_fleet_rs::set_usb_storage_lock(
                locked,
                PathBuf::from(molinux_fleet_rs::DEFAULT_USB_LOCK_PATH).as_path(),
            )?;
            println!("{msg}");
        }
        Cmd::SecurityUfw => {
            let msg = molinux_fleet_rs::enable_ufw_baseline()?;
            println!("{msg}");
        }
        Cmd::ApplyRole { user, role, create } => {
            let r = match role.to_lowercase().as_str() {
                "teacher" | "profesor" | "profesorado" => molinux_fleet_rs::SchoolRole::Teacher,
                "admin" | "direccion" | "tic" => molinux_fleet_rs::SchoolRole::Admin,
                _ => molinux_fleet_rs::SchoolRole::Student,
            };
            let msg = molinux_fleet_rs::apply_user_role(&user, r, create)?;
            println!("{msg}");
        }
    }
    Ok(())
}
