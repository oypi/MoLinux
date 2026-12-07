//! Mass-deployment, Wi-Fi / 802.1X profile generator, MAC/udev systemd.link manager,
//! proxy configurator, and CSV MAC-to-hostname provisioner for school laptop fleets.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

pub const DEFAULT_FLEET_DIR: &str = "/etc/molinux-fleet";
pub const DEFAULT_BUNDLE_PATH: &str = "/etc/molinux-fleet/bundle.json";
pub const DEFAULT_MAC_MAP_PATH: &str = "/etc/molinux-fleet/mac_map.csv";
pub const DEFAULT_NM_CONN_DIR: &str = "/etc/NetworkManager/system-connections";
pub const DEFAULT_SYSTEMD_NET_DIR: &str = "/etc/systemd/network";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WifiSecurity {
    WpaPsk,
    WpaEnterprisePeap,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacPolicy {
    Preserve,
    Permanent,
    Random,
    Stable,
    Fixed(String),
}

impl MacPolicy {
    pub fn nm_value(&self) -> String {
        match self {
            Self::Preserve => "preserve".to_string(),
            Self::Permanent => "permanent".to_string(),
            Self::Random => "random".to_string(),
            Self::Stable => "stable".to_string(),
            Self::Fixed(m) => m.clone(),
        }
    }

    pub fn link_policy(&self) -> (&'static str, Option<&str>) {
        match self {
            Self::Preserve => ("none", None),
            Self::Permanent => ("persistent", None),
            Self::Random => ("random", None),
            Self::Stable => ("persistent", None),
            Self::Fixed(m) => ("none", Some(m.as_str())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WifiProfile {
    pub ssid: String,
    pub security: WifiSecurity,
    pub psk_or_password: String,
    pub eap_identity: String,
    pub dns_servers: Vec<String>,
    pub mac_policy: MacPolicy,
    pub autoconnect_priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacHostnameEntry {
    pub mac: String,
    pub hostname: String,
    pub room: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FleetBundle {
    pub school_name: String,
    pub classroom_subnet: String,
    pub proxy_url: String,
    pub wifi_profiles: Vec<WifiProfile>,
    pub mac_map: Vec<MacHostnameEntry>,
    pub admin_ssh_pubkey: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetInterfaceInfo {
    pub name: String,
    pub mac: String,
    pub operstate: String,
    pub is_wireless: bool,
    pub driver: String,
}

pub fn normalize_mac(raw: &str) -> Option<String> {
    let hex: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();
    if hex.len() != 12 {
        return None;
    }
    let up = hex.to_ascii_lowercase();
    Some(format!(
        "{}:{}:{}:{}:{}:{}",
        &up[0..2],
        &up[2..4],
        &up[4..6],
        &up[6..8],
        &up[8..10],
        &up[10..12]
    ))
}

pub const DEFAULT_USB_LOCK_PATH: &str = "/etc/modprobe.d/molinux-usb-lock.conf";
pub const DEFAULT_LOCKDOWN_DCONF_PATH: &str = "/etc/dconf/db/local.d/90-molinux-student-lockdown";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetDiagnostics {
    pub hostname: String,
    pub interfaces: Vec<NetInterfaceInfo>,
    pub dns_ok: bool,
    pub educamos_tcp_ok: bool,
    pub ufw_enabled: bool,
    pub kernel_hardened: bool,
    pub usb_noexec_ok: bool,
    pub usb_storage_locked: bool,
    pub smartcard_ready: bool,
    pub freeze_mode: String,
    pub unattended_upgrades_ready: bool,
}

impl FleetDiagnostics {
    pub fn summary_report(&self) -> String {
        let mark = |b: bool| if b { "[OK]" } else { "[ATENCIÓN]" };
        let mut out = format!("=== Diagnóstico de Flota y Seguridad — {} ===\n", self.hostname);
        for nic in &self.interfaces {
            out.push_str(&format!(
                " • Interfaz {} ({}): MAC {} · estado={} · driver={}\n",
                nic.name,
                if nic.is_wireless { "Wi-Fi" } else { "Ethernet" },
                nic.mac,
                nic.operstate,
                nic.driver
            ));
        }
        out.push_str(&format!("{} Resolución DNS (educacion.castillalamancha.es)\n", mark(self.dns_ok)));
        out.push_str(&format!("{} Conectividad HTTPS EducamosCLM (puerto 443)\n", mark(self.educamos_tcp_ok)));
        out.push_str(&format!("{} Cortafuegos UFW habilitado\n", mark(self.ufw_enabled)));
        out.push_str(&format!("{} Endurecimiento sysctl (eBPF/ptrace/kptr)\n", mark(self.kernel_hardened)));
        out.push_str(&format!("{} Montaje seguro USB (noexec,nosuid,nodev)\n", mark(self.usb_noexec_ok)));
        out.push_str(&format!(
            " • Bloqueo estricto almacenamiento USB (modo examen): {}\n",
            if self.usb_storage_locked { "BLOQUEADO" } else { "Permitido (con noexec)" }
        ));
        out.push_str(&format!("{} Servicio lector DNIe / Tarjeta (pcscd)\n", mark(self.smartcard_ready)));
        out.push_str(&format!("{} Actualizaciones de seguridad desatendidas\n", mark(self.unattended_upgrades_ready)));
        out.push_str(&format!(" • Modo Protegido Amnésico (molinux-freeze): {}\n", self.freeze_mode));
        out
    }
}

pub fn discover_interfaces() -> Vec<NetInterfaceInfo> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return out;
    };
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if name == "lo" {
            continue;
        }
        let base = ent.path();
        let mac = fs::read_to_string(base.join("address"))
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let operstate = fs::read_to_string(base.join("operstate"))
            .unwrap_or_else(|_| "unknown".to_string())
            .trim()
            .to_string();
        let is_wireless = base.join("wireless").exists();
        let driver = fs::read_link(base.join("device/driver"))
            .ok()
            .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()))
            .unwrap_or_else(|| "-".to_string());
        out.push(NetInterfaceInfo {
            name,
            mac,
            operstate,
            is_wireless,
            driver,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn stable_uuid(seed: &str) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for b in seed.as_bytes() {
        h1 ^= *b as u64;
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 = h2.rotate_left(7) ^ (*b as u64);
    }
    format!(
        "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
        (h1 >> 32) as u32,
        ((h1 >> 16) & 0xffff) as u16,
        (h1 & 0x0fff) as u16,
        (h2 >> 52) & 0x0fff,
        h2 & 0xffff_ffff_ffff
    )
}

pub fn render_nmconnection(profile: &WifiProfile) -> String {
    let uuid = stable_uuid(&profile.ssid);
    let mut s = String::new();
    s.push_str("[connection]\n");
    s.push_str(&format!("id={}\n", profile.ssid));
    s.push_str(&format!("uuid={uuid}\n"));
    s.push_str("type=wifi\n");
    s.push_str(&format!("autoconnect-priority={}\n\n", profile.autoconnect_priority));

    s.push_str("[wifi]\n");
    s.push_str("mode=infrastructure\n");
    s.push_str(&format!("ssid={}\n", profile.ssid));
    s.push_str(&format!("cloned-mac-address={}\n\n", profile.mac_policy.nm_value()));

    match profile.security {
        WifiSecurity::WpaPsk => {
            s.push_str("[wifi-security]\n");
            s.push_str("key-mgmt=wpa-psk\n");
            s.push_str(&format!("psk={}\n\n", profile.psk_or_password));
        }
        WifiSecurity::WpaEnterprisePeap => {
            s.push_str("[wifi-security]\n");
            s.push_str("key-mgmt=wpa-eap\n\n");
            s.push_str("[802-1x]\n");
            s.push_str("eap=peap;\n");
            s.push_str(&format!("identity={}\n", profile.eap_identity));
            s.push_str(&format!("password={}\n", profile.psk_or_password));
            s.push_str("phase2-auth=mschapv2\n\n");
        }
        WifiSecurity::Open => {}
    }

    s.push_str("[ipv4]\nmethod=auto\n");
    if !profile.dns_servers.is_empty() {
        s.push_str(&format!("dns={};\nignore-auto-dns=true\n", profile.dns_servers.join(";")));
    }
    s.push_str("\n[ipv6]\nmethod=auto\n");
    s
}

pub fn render_systemd_link(iface_mac_or_name: &str, by_mac: bool, policy: &MacPolicy) -> String {
    let (pol, fixed) = policy.link_policy();
    let mut s = String::from("[Match]\n");
    if by_mac {
        s.push_str(&format!("PermanentMACAddress={iface_mac_or_name}\n"));
    } else {
        s.push_str(&format!("OriginalName={iface_mac_or_name}\n"));
    }
    s.push_str("\n[Link]\n");
    s.push_str(&format!("MACAddressPolicy={pol}\n"));
    if let Some(m) = fixed {
        if let Some(norm) = normalize_mac(m) {
            s.push_str(&format!("MACAddress={norm}\n"));
        }
    }
    s
}

pub fn parse_mac_map_csv(csv: &str) -> Vec<MacHostnameEntry> {
    let mut entries: Vec<MacHostnameEntry> = Vec::new();
    let clean_csv = csv.trim_start_matches('\u{feff}');
    for line in clean_csv.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.to_lowercase().starts_with("mac") {
            continue;
        }
        let cols: Vec<&str> = trimmed.split([';', ',', '|', '\t']).map(str::trim).collect();
        if cols.len() >= 2 {
            if let Some(mac) = normalize_mac(cols[0]) {
                let hostname = cols[1].to_string();
                let room = cols.get(2).copied().unwrap_or("").to_string();
                let valid_host = !hostname.is_empty()
                    && hostname.len() <= 63
                    && hostname.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    && !hostname.starts_with('-')
                    && !hostname.ends_with('-');
                if valid_host {
                    entries.retain(|e| !e.mac.eq_ignore_ascii_case(&mac));
                    entries.push(MacHostnameEntry { mac, hostname, room });
                }
            }
        }
    }
    entries
}

pub fn match_local_mac_entry<'a>(
    interfaces: &[NetInterfaceInfo],
    map: &'a [MacHostnameEntry],
) -> Option<&'a MacHostnameEntry> {
    for iface in interfaces {
        if let Some(norm) = normalize_mac(&iface.mac) {
            if let Some(hit) = map.iter().find(|e| e.mac.eq_ignore_ascii_case(&norm)) {
                return Some(hit);
            }
        }
    }
    None
}

pub fn render_mac_inventory_csv(interfaces: &[NetInterfaceInfo], hostname: &str) -> String {
    let mut s = String::from("MAC;Hostname;Interfaz;Tipo;Estado;Driver\n");
    for i in interfaces {
        s.push_str(&format!(
            "{};{};{};{};{};{}\n",
            i.mac,
            hostname,
            i.name,
            if i.is_wireless { "wifi" } else { "ethernet" },
            i.operstate,
            i.driver
        ));
    }
    s
}

pub fn render_ansible_inventory(entries: &[MacHostnameEntry], ssh_user: &str) -> String {
    let mut s = String::from("# Inventario Ansible generado por Molinux Fleet (7.0 Cervantes)\n[aulas]\n");
    for e in entries {
        let room_var = if e.room.is_empty() { "" } else { &format!(" aula={}", e.room) };
        s.push_str(&format!(
            "{} ansible_user={ssh_user} mac_address={}{room_var}\n",
            e.hostname, e.mac
        ));
    }
    s
}

pub fn save_nmconnection(profile: &WifiProfile, dir: &Path) -> Result<std::path::PathBuf, String> {
    let ssid = profile.ssid.trim();
    if ssid.is_empty() {
        return Err("El SSID no puede estar vacío.".to_string());
    }
    if matches!(profile.security, WifiSecurity::WpaPsk) {
        let len = profile.psk_or_password.len();
        if !(8..=63).contains(&len) {
            return Err("La clave WPA-PSK debe tener entre 8 y 63 caracteres.".to_string());
        }
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let safe_name: String = ssid
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let final_path = dir.join(format!("molinux-{safe_name}.nmconnection"));
    let tmp_path = dir.join(format!(".molinux-{safe_name}.nmconnection.tmp"));
    fs::write(&tmp_path, render_nmconnection(profile)).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;
    let _ = Command::new("nmcli").args(["connection", "reload"]).status();
    Ok(final_path)
}

pub fn render_hosts_with_hostname(hosts_content: &str, hostname: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in hosts_content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("127.0.1.1") {
            lines.push(format!("127.0.1.1\t{hostname}"));
            replaced = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !replaced {
        lines.push(format!("127.0.1.1\t{hostname}"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

pub fn apply_hostname_if_root(target: &str) -> Result<(), String> {
    let clean = target.trim();
    if clean.is_empty()
        || clean.len() > 63
        || !clean.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        || clean.starts_with('-')
        || clean.ends_with('-')
    {
        return Err(format!("Nombre de equipo inválido: {clean}"));
    }
    let cur_hosts = fs::read_to_string("/etc/hosts").unwrap_or_else(|_| "127.0.0.1\tlocalhost\n".to_string());
    fs::write("/etc/hosts", render_hosts_with_hostname(&cur_hosts, clean)).map_err(|e| e.to_string())?;
    fs::write("/etc/hostname", format!("{clean}\n")).map_err(|e| e.to_string())?;
    let _ = Command::new("hostname").arg(clean).status();
    let st = Command::new("hostnamectl").args(["set-hostname", clean]).status();
    if let Ok(status) = st {
        if status.success() {
            return Ok(());
        }
    }
    Ok(())
}

pub fn set_usb_storage_lock(locked: bool, target_path: &Path) -> Result<String, String> {
    if locked {
        if let Some(p) = target_path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::write(
            target_path,
            "# Molinux 7.0: bloqueo estricto de almacenamiento USB masivo (modo examen/centro)\ninstall usb-storage /bin/false\ninstall uas /bin/false\n",
        )
        .map_err(|e| e.to_string())?;
        Ok(format!("Almacenamiento USB masivo bloqueado en {}", target_path.display()))
    } else {
        if target_path.exists() {
            fs::remove_file(target_path).map_err(|e| e.to_string())?;
        }
        Ok("Almacenamiento USB masivo permitido (con protección noexec,nosuid,nodev).".to_string())
    }
}

pub fn set_student_lockdown(locked: bool, target_path: &Path) -> Result<String, String> {
    if locked {
        if let Some(p) = target_path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::write(
            target_path,
            "[org/gnome/desktop/lockdown]\ndisable-command-line=true\ndisable-user-switching=true\n",
        )
        .map_err(|e| e.to_string())?;
        let _ = Command::new("dconf").arg("update").status();
        Ok(format!("Bloqueo de consola/sesión de alumnado activado en {}", target_path.display()))
    } else {
        if target_path.exists() {
            fs::remove_file(target_path).map_err(|e| e.to_string())?;
        }
        let _ = Command::new("dconf").arg("update").status();
        Ok("Bloqueo de consola/sesión desactivado (modo estándar).".to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchoolRole {
    Student,
    Teacher,
    Admin,
}

const ROLE_MANAGED_DESKTOPS: &[&str] = &[
    "molinux-fleet.desktop",
    "molinux-freeze.desktop",
    "molinux-rescue.desktop",
    "nanny-admin-console.desktop",
    "tcosmonitor.desktop",
    "tcosconfig.desktop",
    "tcos-configurator.desktop",
    "manual-direccion-molinux.desktop",
    "manual-profesorado-molinux.desktop",
    "install-molinux.desktop",
    "calamares.desktop",
    "org.gnome.DiskUtility.desktop",
];

pub fn hidden_desktops_for_role(role: SchoolRole) -> &'static [&'static str] {
    match role {
        SchoolRole::Student => ROLE_MANAGED_DESKTOPS,
        SchoolRole::Teacher => &[
            "molinux-fleet.desktop",
            "molinux-freeze.desktop",
            "molinux-rescue.desktop",
            "manual-direccion-molinux.desktop",
            "install-molinux.desktop",
            "calamares.desktop",
            "org.gnome.DiskUtility.desktop",
        ],
        SchoolRole::Admin => &[],
    }
}

pub fn sync_role_desktop_overrides(apps_dir: &Path, role: SchoolRole) -> Result<(), String> {
    fs::create_dir_all(apps_dir).map_err(|e| e.to_string())?;
    let hidden = hidden_desktops_for_role(role);
    for desktop in ROLE_MANAGED_DESKTOPS {
        let target = apps_dir.join(desktop);
        if hidden.contains(desktop) {
            fs::write(&target, "[Desktop Entry]\nHidden=true\nNoDisplay=true\n")
                .map_err(|e| e.to_string())?;
        } else if target.exists() {
            if let Ok(c) = fs::read_to_string(&target) {
                if c.contains("Hidden=true") {
                    let _ = fs::remove_file(&target);
                }
            }
        }
    }
    Ok(())
}

pub fn apply_user_role(
    username: &str,
    role: SchoolRole,
    create_if_missing: bool,
) -> Result<String, String> {
    let user = username.trim();
    let valid = !user.is_empty()
        && user.len() <= 32
        && user.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && user.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if !valid {
        return Err(format!("Nombre de usuario inválido: '{user}'"));
    }

    let exists = Command::new("id")
        .arg(user)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !exists {
        if !create_if_missing {
            return Err(format!("El usuario '{user}' no existe."));
        }
        let groups = if matches!(role, SchoolRole::Admin) {
            "sudo,adm,audio,video,plugdev,netdev"
        } else {
            "audio,video,plugdev,netdev"
        };
        let st = Command::new("useradd")
            .args(["-m", "-s", "/bin/bash", "-G", groups, user])
            .status()
            .map_err(|e| e.to_string())?;
        if !st.success() {
            return Err(format!("No se pudo crear el usuario '{user}' (¿requiere root?)."));
        }
    } else if matches!(role, SchoolRole::Admin) {
        let _ = Command::new("usermod").args(["-aG", "sudo,adm", user]).status();
    } else {
        // Never remove sudo if `user` is the sole remaining sudoer
        let group_raw = fs::read_to_string("/etc/group").unwrap_or_default();
        let sudo_members: Vec<&str> = group_raw
            .lines()
            .find(|l| l.starts_with("sudo:"))
            .and_then(|l| l.split(':').nth(3))
            .map(|m| m.split(',').filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        if sudo_members.contains(&user) {
            if sudo_members.len() <= 1 {
                return Err(format!(
                    "No se puede quitar 'sudo' a '{user}' porque es el único administrador del equipo. Cree primero otra cuenta administradora."
                ));
            }
            let _ = Command::new("gpasswd").args(["-d", user, "sudo"]).status();
            let _ = Command::new("gpasswd").args(["-d", user, "adm"]).status();
        }
    }

    let home_dir = std::path::PathBuf::from(format!("/home/{user}"));
    let apps_dir = home_dir.join(".local/share/applications");
    sync_role_desktop_overrides(&apps_dir, role)?;
    let _ = Command::new("chown")
        .args(["-R", &format!("{user}:{user}"), home_dir.join(".local").to_string_lossy().as_ref()])
        .status();

    let role_lbl = match role {
        SchoolRole::Student => "Alumnado (sin sudo · apps de Dirección/Profesorado ocultas)",
        SchoolRole::Teacher => "Profesorado (PDI + TCOS Monitor + Manual Docente)",
        SchoolRole::Admin => "Dirección / TIC (administración completa)",
    };
    Ok(format!("Perfil '{role_lbl}' aplicado a '{user}'."))
}

pub fn enable_ufw_baseline() -> Result<String, String> {
    let _ = Command::new("ufw").args(["default", "deny", "incoming"]).status();
    let _ = Command::new("ufw").args(["default", "allow", "outgoing"]).status();
    let st = Command::new("ufw")
        .args(["--force", "enable"])
        .status()
        .map_err(|e| e.to_string())?;
    if st.success() {
        Ok("Cortafuegos UFW habilitado (entrante denegado, saliente permitido).".to_string())
    } else {
        Err("No se pudo activar UFW (¿requiere permisos root?)".to_string())
    }
}

pub fn diagnose_fleet() -> FleetDiagnostics {
    use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
    use std::time::Duration;

    let hostname = current_hostname();
    let interfaces = discover_interfaces();
    let addr_opt: Option<SocketAddr> = "educacion.castillalamancha.es:443"
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next());
    let dns_ok = addr_opt.is_some();
    let educamos_tcp_ok = addr_opt
        .map(|a| TcpStream::connect_timeout(&a, Duration::from_millis(1500)).is_ok())
        .unwrap_or(false);

    let ufw_enabled = fs::read_to_string("/etc/ufw/ufw.conf")
        .map(|s| s.lines().any(|l| l.trim() == "ENABLED=yes"))
        .unwrap_or(false);
    let bpf_dis = fs::read_to_string("/proc/sys/kernel/unprivileged_bpf_disabled")
        .map(|s| s.trim() == "1" || s.trim() == "2")
        .unwrap_or(false);
    let ptrace = fs::read_to_string("/proc/sys/kernel/yama/ptrace_scope")
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .map(|v| v >= 2)
        .unwrap_or(false);
    let kernel_hardened = bpf_dis && ptrace;
    let usb_noexec_ok = fs::read_to_string("/etc/udisks2/mount_options.conf")
        .map(|s| s.contains("noexec"))
        .unwrap_or(false);
    let usb_storage_locked = Path::new(DEFAULT_USB_LOCK_PATH).exists();
    let smartcard_ready = Path::new("/run/pcscd/pcscd.comm").exists()
        || Command::new("systemctl")
            .args(["is-active", "--quiet", "pcscd"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    let freeze_mode = fs::read_to_string("/etc/molinux-freeze/config.json")
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("mode").and_then(|m| m.as_str()).map(str::to_string))
        .unwrap_or_else(|| "Disabled".to_string());
    let unattended_upgrades_ready = Path::new("/usr/bin/unattended-upgrade").exists();

    FleetDiagnostics {
        hostname,
        interfaces,
        dns_ok,
        educamos_tcp_ok,
        ufw_enabled,
        kernel_hardened,
        usb_noexec_ok,
        usb_storage_locked,
        smartcard_ready,
        freeze_mode,
        unattended_upgrades_ready,
    }
}

pub fn scan_path_clamav(target: &Path) -> String {
    match Command::new("clamscan")
        .args(["-r", "--infected", "--no-summary"])
        .arg(target)
        .output()
    {
        Ok(out) => {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if out.status.code() == Some(0) {
                format!("Análisis limpio sin amenazas detectadas en {}.", target.display())
            } else if out.status.code() == Some(1) {
                format!("¡ALERTA! Posible malware detectado en {}:\n{}", target.display(), txt)
            } else {
                format!("clamscan finalizó ({}): {} {}", out.status, txt, err)
            }
        }
        Err(e) => format!("No se pudo ejecutar clamscan ({e}). Verifique el paquete clamav."),
    }
}

pub fn current_hostname() -> String {
    fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "molinux".to_string())
}

pub fn apply_mac_now(iface: &str, new_mac: &str) -> Result<(), String> {
    let norm = normalize_mac(new_mac).ok_or_else(|| "MAC inválida (use AA:BB:CC:DD:EE:FF)".to_string())?;
    let d1 = Command::new("ip").args(["link", "set", "dev", iface, "down"]).status().map_err(|e| e.to_string())?;
    if !d1.success() {
        return Err("No se pudo bajar la interfaz".to_string());
    }
    let d2 = Command::new("ip").args(["link", "set", "dev", iface, "address", &norm]).status().map_err(|e| e.to_string())?;
    let _ = Command::new("ip").args(["link", "set", "dev", iface, "up"]).status();
    if !d2.success() {
        return Err("El controlador no aceptó esa MAC o faltan permisos".to_string());
    }
    Ok(())
}

pub fn load_bundle(path: &Path) -> FleetBundle {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_bundle(path: &Path, bundle: &FleetBundle) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(path, serde_json::to_string_pretty(bundle)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_nmconnection_link_and_matches_mac_map() {
        assert_eq!(normalize_mac("AA-BB-CC-DD-EE-FF"), Some("aa:bb:cc:dd:ee:ff".to_string()));
        let wifi = WifiProfile {
            ssid: "Red_IES_CLM".to_string(),
            security: WifiSecurity::WpaEnterprisePeap,
            psk_or_password: "secreto".to_string(),
            eap_identity: "alumno@edu.local".to_string(),
            dns_servers: vec!["1.1.1.3".to_string()],
            mac_policy: MacPolicy::Fixed("02:11:22:33:44:55".to_string()),
            autoconnect_priority: 10,
        };
        let nm = render_nmconnection(&wifi);
        assert!(nm.contains("key-mgmt=wpa-eap"));
        assert!(nm.contains("cloned-mac-address=02:11:22:33:44:55"));
        assert!(nm.contains("dns=1.1.1.3;"));

        let link = render_systemd_link("wlan0", false, &MacPolicy::Random);
        assert!(link.contains("MACAddressPolicy=random"));

        let entries = parse_mac_map_csv("\u{feff}MAC;Hostname;Aula\nAA:BB:CC:DD:EE:FF;old;Aula-1\nAA-BB-CC-DD-EE-FF;pc-01;Aula-Informatica\n");
        let ifaces = vec![NetInterfaceInfo {
            name: "eth0".to_string(),
            mac: "aa:bb:cc:dd:ee:ff".to_string(),
            operstate: "up".to_string(),
            is_wireless: false,
            driver: "e1000".to_string(),
        }];
        let matched = match_local_mac_entry(&ifaces, &entries).unwrap();
        assert_eq!(matched.hostname, "pc-01");
        assert!(render_ansible_inventory(&entries, "admin").contains("pc-01 ansible_user=admin"));

        let h_upd = render_hosts_with_hostname("127.0.0.1 localhost\n127.0.1.1 molinux\n", "pc-01");
        assert!(h_upd.contains("127.0.1.1\tpc-01"));
        assert!(!h_upd.contains("127.0.1.1 molinux"));

        let bad_wifi = WifiProfile {
            psk_or_password: "123".to_string(),
            security: WifiSecurity::WpaPsk,
            ..wifi
        };
        assert!(save_nmconnection(&bad_wifi, Path::new("/tmp/molinux_test_bad_wifi")).is_err());

        let tmp_usb = std::env::temp_dir().join("molinux_usb_lock_test.conf");
        assert!(set_usb_storage_lock(true, &tmp_usb).is_ok());
        assert!(tmp_usb.exists());
        assert!(set_usb_storage_lock(false, &tmp_usb).is_ok());
        assert!(!tmp_usb.exists());

        let tmp_apps = std::env::temp_dir().join("molinux_role_apps_test");
        let _ = fs::remove_dir_all(&tmp_apps);
        sync_role_desktop_overrides(&tmp_apps, SchoolRole::Student).unwrap();
        assert!(tmp_apps.join("molinux-fleet.desktop").exists());
        assert!(tmp_apps.join("manual-profesorado-molinux.desktop").exists());
        sync_role_desktop_overrides(&tmp_apps, SchoolRole::Teacher).unwrap();
        assert!(tmp_apps.join("molinux-fleet.desktop").exists());
        assert!(!tmp_apps.join("manual-profesorado-molinux.desktop").exists());
        sync_role_desktop_overrides(&tmp_apps, SchoolRole::Admin).unwrap();
        assert!(!tmp_apps.join("molinux-fleet.desktop").exists());
        let _ = fs::remove_dir_all(&tmp_apps);
    }
}
