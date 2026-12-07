"""Modern Libadwaita TcosConfig & TcosConfigurator GUI supporting Ubuntu 26.04 amd64."""

import os
from pathlib import Path
from typing import Dict

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gtk

from tcos_ng import __copyright__, __version__
from tcos_ng.protocol import detect_host_arch, list_network_interfaces
from tcos_ng.ui_theme import init_libadwaita_css


def read_tcos_conf(path: Path = Path("/etc/tcos/tcos.conf")) -> Dict[str, str]:
    vals: Dict[str, str] = {
        "TCOS_ARCH": detect_host_arch(),
        "TCOS_KERNEL": os.uname().release,
        "TFTP_DIR": "/var/lib/tcos/tftp",
        "TCOS_TEMPLATE": "tcos.conf.all",
    }
    if path.is_file():
        for raw in path.read_text(encoding="utf-8", errors="ignore").splitlines():
            line = raw.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            k, v = line.split("=", 1)
            vals[k.strip()] = v.strip().strip('"')
    return vals


class TcosConfigWindow(Adw.ApplicationWindow):
    def __init__(self, app: Adw.Application, mode: str = "tcosconfig"):
        title = (
            "TcosConfigurator — Servidor de Aula TCOS"
            if mode == "configurator"
            else "TcosConfig — Imágenes PXE amd64"
        )
        super().__init__(application=app, title=title, default_width=700, default_height=540)
        init_libadwaita_css()
        cfg = read_tcos_conf()

        tv = Adw.ToolbarView()
        hb = Adw.HeaderBar()
        hb.set_title_widget(
            Adw.WindowTitle(title=title, subtitle=f"Molinux 7.0 «Cervantes» · {detect_host_arch()}")
        )
        about_btn = Gtk.Button(label="Acerca de")
        about_btn.connect("clicked", self.on_about)
        hb.pack_end(about_btn)
        tv.add_top_bar(hb)

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        box.set_margin_top(14)
        box.set_margin_bottom(14)
        box.set_margin_start(18)
        box.set_margin_end(18)

        grp = Adw.PreferencesGroup(title="Parámetros de Arranque en Red PXE")
        self.arch_row = Adw.EntryRow(title="Arquitectura destino", text=detect_host_arch())
        self.kernel_row = Adw.EntryRow(title="Kernel Linux", text=os.uname().release)
        self.tftp_row = Adw.EntryRow(title="Directorio TFTP", text=cfg["TFTP_DIR"])
        ifaces = list_network_interfaces()
        net_info = ", ".join(f"{i['name']} ({i['state']})" for i in ifaces) or "(ninguna)"
        grp.add(self.arch_row)
        grp.add(self.kernel_row)
        grp.add(self.tftp_row)
        grp.add(Adw.ActionRow(title="Interfaces de red detectadas", subtitle=net_info))
        box.append(grp)

        self.out_view = Gtk.TextView(editable=False, monospace=True)
        sw = Gtk.ScrolledWindow(child=self.out_view, vexpand=True)
        box.append(sw)

        gen_btn = Gtk.Button(label="Previsualizar Configuración / Arranque PXE")
        gen_btn.add_css_class("suggested-action")
        gen_btn.connect("clicked", self.on_preview)
        box.append(gen_btn)

        tv.set_content(box)
        self.set_content(tv)
        self.on_preview(None)

    def on_preview(self, _btn) -> None:
        arch = self.arch_row.get_text().strip()
        kern = self.kernel_row.get_text().strip()
        tftp = self.tftp_row.get_text().strip()
        txt = (
            f"# Configuración TCOS (Molinux 7.0 «Cervantes»)\n"
            f"TCOS_ARCH={arch}\n"
            f"TCOS_KERNEL=\"{kern}\"\n"
            f"TFTP_DIR={tftp}\n\n"
            f"# Entrada PXE:\n"
            f"KERNEL vmlinuz-{kern}\n"
            f"INITRD initramfs-tcos-{arch}.img\n"
            f"APPEND boot=tcos root=/dev/nfs nfsroot=/srv/tcos/{arch} quiet splash\n"
        )
        self.out_view.get_buffer().set_text(txt)

    def on_about(self, _btn) -> None:
        dlg = Adw.AboutDialog(
            application_name="TCOS Config / Configurator",
            version=__version__,
            copyright=__copyright__,
            license_type=Gtk.License.GPL_2_0,
        )
        dlg.present(self)


def main(mode: str = "tcosconfig") -> int:
    app = Adw.Application(application_id=f"org.molinux.{mode}")
    app.connect("activate", lambda a: TcosConfigWindow(a, mode=mode).present())
    return app.run(None)


if __name__ == "__main__":
    raise SystemExit(main())
