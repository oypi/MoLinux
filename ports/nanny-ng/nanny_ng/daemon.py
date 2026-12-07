"""Nanny NG enforcement daemon and GTK 3 systray indicator (nftables + systemd-friendly)."""

import argparse
import os
import pwd
import signal
import subprocess
import time
from pathlib import Path
from typing import Dict

from nanny_ng import __version__
from nanny_ng.policy import NannyConfig, default_policy_path, generate_nftables_rules


def sync_nftables_once(
    policy_path: Path = None,
    nft_path: Path = Path("/etc/nftables.d/molinux-nanny.nft"),
    apply_kernel: bool = True,
) -> str:
    """Read Nanny JSON policy, write atomic nftables snippet, and reload `nft` if permitted."""
    p = policy_path or default_policy_path()
    cfg = NannyConfig.from_json(p.read_text(encoding="utf-8")) if p.is_file() else NannyConfig()
    rules = generate_nftables_rules(cfg)
    nft_path.parent.mkdir(parents=True, exist_ok=True)
    nft_path.write_text(rules, encoding="utf-8")
    if apply_kernel and os.geteuid() == 0:
        subprocess.run(["nft", "-f", str(nft_path)], check=False)
    return rules


def daemon_main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nanny-daemon")
    ap.add_argument("--once", action="store_true", help="Apply policy once and exit")
    ap.add_argument("--interval", type=int, default=30, help="Poll interval in seconds")
    args = ap.parse_args(argv)

    stop = False

    def _handle(_sig, _frame):
        nonlocal stop
        stop = True

    signal.signal(signal.SIGTERM, _handle)
    signal.signal(signal.SIGINT, _handle)

    while True:
        try:
            sync_nftables_once()
        except PermissionError as exc:
            print(f"nanny-daemon permission notice: {exc}")
        if args.once or stop:
            break
        time.sleep(max(1, args.interval))
    return 0


def current_user_summary(policy_path: Path = None) -> Dict[str, str]:
    p = policy_path or default_policy_path()
    uname = pwd.getpwuid(os.getuid()).pw_name
    if p.is_file():
        cfg = NannyConfig.from_json(p.read_text(encoding="utf-8"))
        pol = cfg.users.get(uname)
        if pol:
            return {
                "user": uname,
                "limit": f"{pol.daily_pc_minutes} min/día",
                "web": "bloqueado" if pol.block_browser else "permitido",
                "im": "bloqueado" if pol.block_im else "permitido",
            }
    return {"user": uname, "limit": "sin restricción", "web": "permitido", "im": "permitido"}


def systray_main(argv=None) -> int:
    import sys
    args = argv if argv is not None else sys.argv[1:]
    info = current_user_summary()
    if "--autostart" in args and info["limit"] == "sin restricción" and info["web"] == "permitido":
        return 0

    import gi

    gi.require_version("Gtk", "4.0")
    gi.require_version("Adw", "1")
    from gi.repository import Adw, Gtk

    Adw.init()
    app = Adw.Application(application_id="org.molinux.nanny.systray")

    def on_activate(a: Adw.Application) -> None:
        win = Adw.ApplicationWindow(
            application=a,
            title=f"Control Parental Nanny {__version__}",
            default_width=420,
            default_height=220,
        )
        tv = Adw.ToolbarView()
        tv.add_top_bar(Adw.HeaderBar())
        page = Adw.StatusPage(
            title=f"Usuario: {info['user']}",
            description=f"Límite diario: {info['limit']} · Web: {info['web']} · Mensajería: {info['im']}",
        )
        tv.set_content(page)
        win.set_content(tv)
        win.present()

    app.connect("activate", on_activate)
    return app.run(None)
