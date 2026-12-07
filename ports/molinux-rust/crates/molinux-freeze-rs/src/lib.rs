//! Password-protected optional amnesic snapshot & OverlayFS root protection for school labs.
//! Features PBKDF2-HMAC-SHA256 admin authentication, per-partition UUID persistence,
//! path exclusions, temporary thaw reboot counters, custom RAM/disk scratch backing,
//! and real `initramfs-tools` (`init-bottom`) script generation.
//! Disabled (`FreezeMode::Disabled`) by default and unobtrusive until configured by an admin.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;

pub const DEFAULT_CONFIG_PATH: &str = "/etc/molinux-freeze/config.json";
pub const DEFAULT_AUTH_PATH: &str = "/etc/molinux-freeze/auth.json";
pub const DEFAULT_INITRAMFS_HOOK: &str = "/usr/share/initramfs-tools/scripts/init-bottom/molinux-freeze";

const PBKDF2_ITERATIONS: u32 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FreezeMode {
    /// Disabled: no root overlay active; zero user prompts or performance overhead.
    Disabled,
    /// Protected: root filesystem mounted read-only under OverlayFS ephemeral layer.
    Frozen,
    /// Maintenance: unlocked for `thawed_reboots_left` boots before auto-re-freezing.
    ThawedReboots,
    /// Unlocked persistently while keeping policy/exclusions stored cleanly.
    ThawedPersistent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EphemeralBacking {
    /// Store ephemeral root writes in RAM (`tmpfs` capped at `tmpfs_size`).
    Tmpfs { tmpfs_size: String },
    /// Store ephemeral writes on a dedicated scratch partition UUID.
    ScratchPartition { uuid: String },
}

impl Default for EphemeralBacking {
    fn default() -> Self {
        Self::Tmpfs {
            tmpfs_size: "2048M".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistentPartition {
    pub uuid: String,
    pub label: String,
    pub mount_point: String,
    pub fstype: String,
    pub read_write: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreezeConfig {
    pub mode: FreezeMode,
    pub thawed_reboots_left: u32,
    pub backing: EphemeralBacking,
    pub persistent_backing_uuid: Option<String>,
    pub persistent_partitions: Vec<PersistentPartition>,
    pub persistent_paths: Vec<String>,
    pub allow_user_session_banner: bool,
    pub auto_sync_clock: bool,
}

impl Default for FreezeConfig {
    fn default() -> Self {
        Self {
            mode: FreezeMode::Disabled,
            thawed_reboots_left: 0,
            backing: EphemeralBacking::default(),
            persistent_backing_uuid: None,
            persistent_partitions: Vec::new(),
            persistent_paths: vec![
                "/home/profesor".to_string(),
                "/datos".to_string(),
                "/var/spool/cups".to_string(),
            ],
            allow_user_session_banner: false,
            auto_sync_clock: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRecord {
    pub salt_hex: String,
    pub hash_hex: String,
    pub iterations: u32,
}

#[derive(Debug, Clone)]
pub struct BlockPartition {
    pub name: String,
    pub path: String,
    pub uuid: String,
    pub fstype: String,
    pub size_human: String,
    pub mountpoint: String,
    pub label: String,
}

// ============================================================================
// Pure-Rust RFC 6234 SHA-256 + RFC 2104 HMAC + RFC 2898 PBKDF2-HMAC-SHA256
// ============================================================================

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, val) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(val);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k_pad = [0u8; 64];
    if key.len() > 64 {
        let digest = sha256(key);
        k_pad[..32].copy_from_slice(&digest);
    } else {
        k_pad[..key.len()].copy_from_slice(key);
    }
    let mut i_key = [0u8; 64];
    let mut o_key = [0u8; 64];
    for i in 0..64 {
        i_key[i] = k_pad[i] ^ 0x36;
        o_key[i] = k_pad[i] ^ 0x5c;
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&i_key);
    inner.extend_from_slice(msg);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(96);
    outer.extend_from_slice(&o_key);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut msg = Vec::with_capacity(salt.len() + 4);
    msg.extend_from_slice(salt);
    msg.extend_from_slice(&1u32.to_be_bytes());
    let mut u = hmac_sha256(password, &msg);
    let mut acc = u;
    for _ in 1..iterations {
        u = hmac_sha256(password, &u);
        for (a, b) in acc.iter_mut().zip(u.iter()) {
            *a ^= *b;
        }
    }
    acc
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn random_salt() -> [u8; 16] {
    let mut buf = [0u8; 16];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf;
        }
    }
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0x4d6f4c696e7578);
    buf.copy_from_slice(&t.to_le_bytes());
    buf
}

pub fn create_auth_record(password: &str) -> AuthRecord {
    let salt = random_salt();
    let digest = pbkdf2_hmac_sha256(password.as_bytes(), &salt, PBKDF2_ITERATIONS);
    AuthRecord {
        salt_hex: to_hex(&salt),
        hash_hex: to_hex(&digest),
        iterations: PBKDF2_ITERATIONS,
    }
}

pub fn verify_password(record: &AuthRecord, candidate: &str) -> bool {
    let Some(salt) = from_hex(&record.salt_hex) else {
        return false;
    };
    let Some(expected) = from_hex(&record.hash_hex) else {
        return false;
    };
    let derived = pbkdf2_hmac_sha256(candidate.as_bytes(), &salt, record.iterations.max(1));
    if derived.len() != expected.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in derived.iter().zip(expected.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub fn load_config(path: &Path) -> FreezeConfig {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(path: &Path, cfg: &FreezeConfig) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    let txt = serde_json::to_string_pretty(cfg)?;
    fs::write(path, txt)
}

pub fn load_auth(path: &Path) -> Option<AuthRecord> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

pub fn save_auth(path: &Path, rec: &AuthRecord) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    let txt = serde_json::to_string_pretty(rec)?;
    fs::write(path, txt)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// Inspect real block devices via `lsblk --json` for selecting non-volatile partitions.
pub fn discover_partitions() -> Vec<BlockPartition> {
    let Ok(out) = Command::new("lsblk")
        .args(["-J", "-b", "-o", "NAME,PATH,UUID,FSTYPE,SIZE,MOUNTPOINT,LABEL"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return Vec::new();
    };
    let mut out_parts = Vec::new();
    collect_lsblk_nodes(val.get("blockdevices"), &mut out_parts);
    out_parts
}

fn collect_lsblk_nodes(nodes: Option<&serde_json::Value>, acc: &mut Vec<BlockPartition>) {
    let Some(arr) = nodes.and_then(|n| n.as_array()) else {
        return;
    };
    for item in arr {
        let fstype = item.get("fstype").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let uuid = item.get("uuid").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if !fstype.is_empty() && fstype != "swap" && !uuid.is_empty() {
            let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            let gib = (size_bytes as f64) / (1024.0 * 1024.0 * 1024.0);
            acc.push(BlockPartition {
                name: item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                path: item.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                uuid,
                fstype,
                size_human: format!("{gib:.1} GiB"),
                mountpoint: item.get("mountpoint").and_then(|v| v.as_str()).unwrap_or("-").to_string(),
                label: item.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            });
        }
        collect_lsblk_nodes(item.get("children"), acc);
    }
}

fn sanitize_id_token(raw: &str) -> Option<String> {
    let clean = raw.trim();
    if !clean.is_empty()
        && clean.len() <= 64
        && clean.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        Some(clean.to_string())
    } else {
        None
    }
}

fn sanitize_rel_path(raw: &str) -> Option<String> {
    let clean = raw.trim().trim_matches('/');
    if !clean.is_empty()
        && !clean.contains("..")
        && clean.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'))
    {
        Some(clean.to_string())
    } else {
        None
    }
}

/// Generate the `initramfs-tools` `init-bottom` script implementing optional amnesic OverlayFS
/// while leaving excluded paths and persistent UUID partitions writable across reboots.
pub fn render_initramfs_script(cfg: &FreezeConfig) -> String {
    let mut s = String::new();
    s.push_str("#!/bin/sh\n");
    s.push_str("# Molinux 2026 Modo Protegido (Amnésico OverlayFS opcional)\n");
    s.push_str("PREREQ=\"\"\nprereqs() { echo \"$PREREQ\"; }\ncase \"$1\" in prereqs) prereqs; exit 0;; esac\n\n");
    s.push_str("CFG=\"${rootmnt}/etc/molinux-freeze/config.json\"\n");
    s.push_str("[ -f \"$CFG\" ] || exit 0\n\n");
    s.push_str("# Solo actúa cuando el administrador del centro activó el modo Frozen explícitamente\n");
    s.push_str("if grep -q '\"mode\"[[:space:]]*:[[:space:]]*\"Frozen\"' \"$CFG\"; then\n");
    s.push_str("    grep -qw 'molinux_thaw=1' /proc/cmdline && exit 0\n");
    s.push_str("    modprobe overlay 2>/dev/null || true\n");
    s.push_str("    mkdir -p /run/molinux-freeze-ro /run/molinux-freeze-rw /run/molinux-freeze-persist\n");
    s.push_str("    mount --move \"${rootmnt}\" /run/molinux-freeze-ro\n");

    match &cfg.backing {
        EphemeralBacking::Tmpfs { tmpfs_size } => {
            let safe_sz = sanitize_id_token(tmpfs_size).unwrap_or_else(|| "2048M".to_string());
            s.push_str(&format!(
                "    mount -t tmpfs -o size={safe_sz},mode=0755 tmpfs /run/molinux-freeze-rw\n"
            ));
        }
        EphemeralBacking::ScratchPartition { uuid } => {
            if let Some(safe_uuid) = sanitize_id_token(uuid) {
                s.push_str(&format!(
                    "    if [ -e \"/dev/disk/by-uuid/{safe_uuid}\" ]; then\n        mount \"/dev/disk/by-uuid/{safe_uuid}\" /run/molinux-freeze-rw\n        rm -rf /run/molinux-freeze-rw/upper /run/molinux-freeze-rw/work\n    else\n        mount -t tmpfs -o size=2048M,mode=0755 tmpfs /run/molinux-freeze-rw\n    fi\n"
                ));
            } else {
                s.push_str("    mount -t tmpfs -o size=2048M,mode=0755 tmpfs /run/molinux-freeze-rw\n");
            }
        }
    }

    s.push_str("    mkdir -p /run/molinux-freeze-rw/upper /run/molinux-freeze-rw/work\n");
    s.push_str("    mount -t overlay overlay -o lowerdir=/run/molinux-freeze-ro,upperdir=/run/molinux-freeze-rw/upper,workdir=/run/molinux-freeze-rw/work \"${rootmnt}\"\n");
    s.push_str("    mkdir -p \"${rootmnt}/media/molinux-base-ro\"\n");
    s.push_str("    mount --bind /run/molinux-freeze-ro \"${rootmnt}/media/molinux-base-ro\"\n\n");

    // Mount persistent non-volatile UUID partitions directly into the merged root
    for part in &cfg.persistent_partitions {
        if part.preserve_on_freeze() {
            if let (Some(safe_uuid), Some(safe_mp)) = (sanitize_id_token(&part.uuid), sanitize_rel_path(&part.mount_point)) {
                s.push_str(&format!(
                    "    mkdir -p \"${{rootmnt}}/{safe_mp}\"\n    [ -e \"/dev/disk/by-uuid/{safe_uuid}\" ] && mount \"/dev/disk/by-uuid/{safe_uuid}\" \"${{rootmnt}}/{safe_mp}\"\n"
                ));
            }
        }
    }

    // Bind-mount persistent host paths onto a persistent backing partition or base RW subvolume
    if let Some(back_uuid) = cfg.persistent_backing_uuid.as_deref().and_then(sanitize_id_token) {
        s.push_str(&format!(
            "    if [ -e \"/dev/disk/by-uuid/{back_uuid}\" ]; then\n        mount \"/dev/disk/by-uuid/{back_uuid}\" /run/molinux-freeze-persist\n"
        ));
        for p in &cfg.persistent_paths {
            let Some(clean) = sanitize_rel_path(p) else {
                continue;
            };
            s.push_str(&format!(
                "        mkdir -p \"/run/molinux-freeze-persist/{clean}\" \"${{rootmnt}}/{clean}\"\n        mount --bind \"/run/molinux-freeze-persist/{clean}\" \"${{rootmnt}}/{clean}\"\n"
            ));
        }
        s.push_str("    fi\n");
    }

    s.push_str("fi\n");
    s
}

trait PartExt {
    fn preserve_on_freeze(&self) -> bool;
}
impl PartExt for PersistentPartition {
    fn preserve_on_freeze(&self) -> bool {
        self.read_write && !self.uuid.trim().is_empty() && !self.mount_point.trim().is_empty()
    }
}

pub fn render_maintenance_service() -> &'static str {
    "[Unit]\nDescription=Molinux Modo Protegido — Control de reinicios de mantenimiento\nAfter=local-fs.target\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/molinux-freeze-ctl tick-maintenance\n\n[Install]\nWantedBy=multi-user.target\n"
}

pub fn is_currently_frozen_session() -> bool {
    Path::new("/media/molinux-base-ro").exists()
        || fs::read_to_string("/proc/mounts")
            .map(|m| m.lines().any(|l| l.starts_with("overlay / ")))
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pbkdf2_nist_and_auth_roundtrip() {
        // RFC 6070 / PBKDF2-HMAC-SHA256 vector: password="password", salt="salt", iter=1
        let d = pbkdf2_hmac_sha256(b"password", b"salt", 1);
        assert_eq!(
            to_hex(&d),
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"
        );
        let rec = create_auth_record("clave-clm-2026");
        assert!(verify_password(&rec, "clave-clm-2026"));
        assert!(!verify_password(&rec, "incorrecta"));
    }

    #[test]
    fn default_config_is_disabled_and_renders_persistent_mounts() {
        let mut cfg = FreezeConfig::default();
        assert_eq!(cfg.mode, FreezeMode::Disabled);
        cfg.mode = FreezeMode::Frozen;
        cfg.persistent_backing_uuid = Some("1111-2222".to_string());
        cfg.persistent_partitions.push(PersistentPartition {
            uuid: "AAAA-BBBB".to_string(),
            label: "DATOS_AULA".to_string(),
            mount_point: "/datos".to_string(),
            fstype: "ext4".to_string(),
            read_write: true,
        });
        let script = render_initramfs_script(&cfg);
        assert!(script.contains("mount -t overlay overlay"));
        assert!(script.contains("/dev/disk/by-uuid/AAAA-BBBB"));
        assert!(script.contains("/run/molinux-freeze-persist/home/profesor"));

        // Verify shell metacharacters in UUID / paths are strictly rejected
        cfg.backing = EphemeralBacking::Tmpfs { tmpfs_size: "1G;reboot".to_string() };
        cfg.persistent_paths.push("/datos$(id)".to_string());
        let safe_script = render_initramfs_script(&cfg);
        assert!(!safe_script.contains("reboot"));
        assert!(!safe_script.contains("$(id)"));
    }
}
