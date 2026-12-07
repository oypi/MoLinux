"""PXE / GRUB netboot configuration generator replacing legacy 32-bit tcospersonalize."""

import argparse
import os
from pathlib import Path
from typing import Optional

from tcos_ng.protocol import detect_host_arch


def render_pxelinux_cfg(
    kernel: str,
    method: str = "default",
    cmdline: str = "quiet splash locale=es_ES.UTF-8",
    arch: Optional[str] = None,
) -> str:
    resolved_arch = arch or detect_host_arch()
    return "\n".join(
        [
            f"# Molinux 2026 TCOS PXE Config ({resolved_arch})",
            f"default {method}",
            "prompt 0",
            "timeout 50",
            "label default",
            f"  kernel vmlinuz-{kernel}",
            f"  append initrd=initramfs-{kernel} boot=tcos root=/dev/ram0 arch={resolved_arch} {cmdline}",
            "label nfs",
            f"  kernel vmlinuz-{kernel}",
            f"  append initrd=initramfs-{kernel}-nfs boot=tcos root=/dev/ram0 forcenfs arch={resolved_arch} {cmdline}",
            "",
        ]
    )


def render_grub_netboot_cfg(
    kernel: str,
    cmdline: str = "quiet splash locale=es_ES.UTF-8",
    arch: Optional[str] = None,
) -> str:
    resolved_arch = arch or detect_host_arch()
    return "\n".join(
        [
            f"# Molinux 2026 TCOS UEFI/GRUB Netboot ({resolved_arch})",
            "set timeout=5",
            "set default=0",
            f'menuentry "Molinux Aula TCOS 2026 ({resolved_arch}) — Arranque en red" {{',
            f"    linux /tftp/vmlinuz-{kernel} boot=tcos root=/dev/ram0 arch={resolved_arch} {cmdline}",
            f"    initrd /tftp/initramfs-{kernel}",
            "}",
            "",
        ]
    )


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="tcospersonalize")
    ap.add_argument("--kernel", default=os.uname().release, help="Target kernel version")
    ap.add_argument("--method", default="default", choices=["default", "nfs"])
    ap.add_argument("--cmdline", default="quiet splash locale=es_ES.UTF-8")
    ap.add_argument("--output", type=Path, help="Write pxelinux.cfg output file")
    ap.add_argument("--grub-output", type=Path, help="Write GRUB netboot config")
    args = ap.parse_args(argv)

    pxe = render_pxelinux_cfg(args.kernel, args.method, args.cmdline)
    grub = render_grub_netboot_cfg(args.kernel, args.cmdline)

    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(pxe, encoding="utf-8")
    else:
        print(pxe)

    if args.grub_output:
        args.grub_output.parent.mkdir(parents=True, exist_ok=True)
        args.grub_output.write_text(grub, encoding="utf-8")
    return 0
