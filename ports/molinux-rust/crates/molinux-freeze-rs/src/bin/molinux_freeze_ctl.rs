//! CLI controller for Molinux 2026 Modo Protegido (`molinux-freeze-ctl`).

use clap::{Parser, Subcommand};
use molinux_freeze_rs::{
    DEFAULT_AUTH_PATH, DEFAULT_CONFIG_PATH, DEFAULT_INITRAMFS_HOOK, EphemeralBacking, FreezeConfig,
    FreezeMode, PersistentPartition, create_auth_record, discover_partitions,
    is_currently_frozen_session, load_auth, load_config, render_initramfs_script,
    render_maintenance_service, save_auth, save_config, verify_password,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "molinux-freeze-ctl",
    about = "Controlador CLI del Modo Protegido / Instantánea Amnésica Molinux"
)]
struct Cli {
    #[arg(long, default_value = DEFAULT_CONFIG_PATH)]
    config: PathBuf,
    #[arg(long, default_value = DEFAULT_AUTH_PATH)]
    auth: PathBuf,
    #[arg(long, help = "Contraseña de administrador del modo protegido")]
    password: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Mostrar estado actual y particiones detectadas
    Status,
    /// Establecer o cambiar la contraseña maestra del administrador
    SetPassword { new_password: String },
    /// Activar Modo Protegido (amnésico en el próximo reinicio)
    Freeze {
        #[arg(long, default_value = "2048M")]
        tmpfs_size: String,
    },
    /// Permitir escritura directa durante N reinicios para mantenimiento
    ThawReboots { count: u32 },
    /// Descongelar de forma permanente hasta nueva orden
    Thaw,
    /// Desactivar por completo el modo amnésico
    Disable,
    /// Añadir una partición persistente (no se borra aunque esté congelado)
    AddPartition {
        #[arg(long)]
        uuid: String,
        #[arg(long)]
        mount_point: String,
        #[arg(long, default_value = "")]
        label: String,
        #[arg(long, default_value = "ext4")]
        fstype: String,
    },
    /// Añadir una ruta absoluta persistente excluida del reinicio
    AddPath { path: String },
    /// Exportar perfil JSON para despliegue en aulas
    Export { output: PathBuf },
    /// Importar perfil JSON
    Import { input: PathBuf },
    /// Generar e instalar script initramfs-tools y unidad systemd
    InstallHook {
        #[arg(long, default_value = DEFAULT_INITRAMFS_HOOK)]
        hook_path: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Uso interno systemd: decrementar contador de reinicios de mantenimiento
    TickMaintenance,
}

fn require_auth(auth_path: &Path, provided: &Option<String>) -> Result<(), String> {
    let Some(rec) = load_auth(auth_path) else {
        return Err("No hay contraseña maestra definida; ejecute `set-password` primero.".to_string());
    };
    let Some(pw) = provided else {
        return Err("Se requiere `--password` para modificar el estado del sistema.".to_string());
    };
    if !verify_password(&rec, pw) {
        return Err("Contraseña de administrador incorrecta.".to_string());
    }
    Ok(())
}

fn sync_hook(cfg: &FreezeConfig, hook_path: &Path) -> std::io::Result<()> {
    if let Some(p) = hook_path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(hook_path, render_initramfs_script(cfg))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(hook_path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Status => {
            let cfg = load_config(&cli.config);
            let active = is_currently_frozen_session();
            let auth_set = load_auth(&cli.auth).is_some();
            println!(
                "Modo configurado: {:?} (reinicios mantenimiento: {})\nSesión actual en OverlayFS amnésico: {}\nContraseña configurada: {}",
                cfg.mode, cfg.thawed_reboots_left, active, auth_set
            );
            println!("Capa temporal: {:?}", cfg.backing);
            println!("Rutas persistentes ({}):", cfg.persistent_paths.len());
            for p in &cfg.persistent_paths {
                println!("  - {p}");
            }
            println!("Particiones persistentes asignadas ({}):", cfg.persistent_partitions.len());
            for part in &cfg.persistent_partitions {
                println!("  - UUID={} -> {} ({})", part.uuid, part.mount_point, part.label);
            }
            let detected = discover_partitions();
            if !detected.is_empty() {
                println!("Particiones detectadas en equipo:");
                for b in detected {
                    println!("  {} ({}) UUID={} [{}] {}", b.path, b.size_human, b.uuid, b.fstype, b.mountpoint);
                }
            }
        }
        Cmd::SetPassword { new_password } => {
            if let Some(existing) = load_auth(&cli.auth) {
                let Some(cur) = cli.password.as_deref() else {
                    return Err("Ya existe contraseña: pase la actual con `--password`.".to_string());
                };
                if !verify_password(&existing, cur) {
                    return Err("Contraseña actual incorrecta.".to_string());
                }
            }
            let rec = create_auth_record(&new_password);
            save_auth(&cli.auth, &rec).map_err(|e| e.to_string())?;
            println!("Contraseña del Modo Protegido actualizada correctamente.");
        }
        Cmd::Freeze { tmpfs_size } => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            cfg.mode = FreezeMode::Frozen;
            cfg.thawed_reboots_left = 0;
            cfg.backing = EphemeralBacking::Tmpfs { tmpfs_size };
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Modo Protegido activado para el próximo reinicio.");
        }
        Cmd::ThawReboots { count } => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            cfg.mode = if count == 0 {
                FreezeMode::Frozen
            } else {
                FreezeMode::ThawedReboots
            };
            cfg.thawed_reboots_left = count;
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Modo mantenimiento programado durante {count} reinicio(s).");
        }
        Cmd::Thaw => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            cfg.mode = FreezeMode::ThawedPersistent;
            cfg.thawed_reboots_left = 0;
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Sistema descongelado para mantenimiento persistente.");
        }
        Cmd::Disable => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            cfg.mode = FreezeMode::Disabled;
            cfg.thawed_reboots_left = 0;
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Modo Protegido desactivado por completo.");
        }
        Cmd::AddPartition {
            uuid,
            mount_point,
            label,
            fstype,
        } => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            cfg.persistent_partitions.retain(|p| p.uuid != uuid);
            cfg.persistent_partitions.push(PersistentPartition {
                uuid,
                label,
                mount_point,
                fstype,
                read_write: true,
            });
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Partición persistente registrada.");
        }
        Cmd::AddPath { path } => {
            require_auth(&cli.auth, &cli.password)?;
            let mut cfg = load_config(&cli.config);
            if !cfg.persistent_paths.contains(&path) {
                cfg.persistent_paths.push(path);
            }
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Ruta persistente añadida.");
        }
        Cmd::Export { output } => {
            let cfg = load_config(&cli.config);
            save_config(&output, &cfg).map_err(|e| e.to_string())?;
            println!("Perfil exportado en {}", output.display());
        }
        Cmd::Import { input } => {
            require_auth(&cli.auth, &cli.password)?;
            let cfg = load_config(&input);
            save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            println!("Perfil importado desde {}", input.display());
        }
        Cmd::InstallHook { hook_path, dry_run } => {
            let cfg = load_config(&cli.config);
            if dry_run {
                println!("{}", render_initramfs_script(&cfg));
                println!("{}", render_maintenance_service());
            } else {
                require_auth(&cli.auth, &cli.password)?;
                sync_hook(&cfg, &hook_path).map_err(|e| e.to_string())?;
                let svc_path = Path::new("/etc/systemd/system/molinux-freeze-maintenance.service");
                let _ = fs::write(svc_path, render_maintenance_service());
                let _ = Command::new("systemctl").args(["enable", "molinux-freeze-maintenance.service"]).status();
                let _ = Command::new("update-initramfs").arg("-u").status();
                println!("Hook initramfs y servicio instalados en {}", hook_path.display());
            }
        }
        Cmd::TickMaintenance => {
            let mut cfg = load_config(&cli.config);
            if cfg.mode == FreezeMode::ThawedReboots {
                if cfg.thawed_reboots_left > 1 {
                    cfg.thawed_reboots_left -= 1;
                } else {
                    cfg.thawed_reboots_left = 0;
                    cfg.mode = FreezeMode::Frozen;
                }
                save_config(&cli.config, &cfg).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
