"""Modern GNOME/Libadwaita Teacher Classroom Console (`tcosmonitor` GTK 4 + Adw)."""

import os
import subprocess
from pathlib import Path
from typing import List, Optional

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gio, Gtk

from tcos_ng import __copyright__, __version__
from tcos_ng.protocol import (
    ClassroomFileShare,
    HostEntry,
    TcosXmlRpcClient,
    discover_hosts,
    ensure_classroom_secret,
    load_static_hosts,
    save_static_hosts,
    wake_on_lan,
)
from tcos_ng.ui_theme import init_libadwaita_css


class TcosMonitorWindow(Adw.ApplicationWindow):
    def __init__(self, app: Adw.Application):
        super().__init__(
            application=app,
            title="TcosMonitor — Consola de Aula Molinux 7.0",
            default_width=1020,
            default_height=660,
        )
        init_libadwaita_css()
        self.static_file = Path(
            os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config"
        ) / "tcos" / "hosts.conf"
        self.hosts: List[HostEntry] = load_static_hosts(self.static_file) or load_static_hosts()
        self.selected_ip: Optional[str] = None
        if os.geteuid() == 0:
            ensure_classroom_secret()
        share_dir = Path.home() / ".local" / "share" / "tcos-share"
        self.share_server = ClassroomFileShare(share_dir)
        self.share_port = self.share_server.start()

        toolbar_view = Adw.ToolbarView()
        hb = Adw.HeaderBar()
        hb.set_title_widget(
            Adw.WindowTitle(
                title="TcosMonitor — Control de Aula",
                subtitle="Molinux 7.0 «Cervantes» · Educación Castilla-La Mancha",
            )
        )
        about_btn = Gtk.Button(label="Acerca de")
        about_btn.connect("clicked", self.on_about)
        hb.pack_end(about_btn)
        toolbar_view.add_top_bar(hb)

        self.banner = Adw.Banner(
            title=f"Servidor de recursos del aula activo en http://0.0.0.0:{self.share_port}/ ({share_dir})"
        )
        self.banner.set_revealed(True)

        content = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        content.set_margin_top(14)
        content.set_margin_bottom(14)
        content.set_margin_start(18)
        content.set_margin_end(18)

        # Network discovery & classroom control strip
        row1 = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        self.subnet_entry = Gtk.Entry(text="192.168.1.0/24", width_chars=16)
        scan_btn = Gtk.Button(label="Escanear Aula")
        scan_btn.add_css_class("suggested-action")
        scan_btn.connect("clicked", self.on_scan)
        add_btn = Gtk.Button(label="Añadir Equipo...")
        add_btn.connect("clicked", self.on_add_host)
        lock_btn = Gtk.Button(label="Bloquear Pantallas")
        lock_btn.connect("clicked", lambda *_: self.broadcast_lock(True))
        unlock_btn = Gtk.Button(label="Desbloquear")
        unlock_btn.connect("clicked", lambda *_: self.broadcast_lock(False))
        wol_btn = Gtk.Button(label="Wake-on-LAN")
        wol_btn.connect("clicked", self.on_wol)
        for w in (self.subnet_entry, scan_btn, add_btn, lock_btn, unlock_btn, wol_btn):
            row1.append(w)
        content.append(row1)

        # Quick action strip
        row2 = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        self.action_entry = Gtk.Entry(
            text="https://educacion.castillalamancha.es/educamosclm",
            placeholder_text="URL EducamosCLM, mensaje o comando para alumnos...",
            hexpand=True,
        )
        msg_btn = Gtk.Button(label="Enviar Aviso")
        msg_btn.connect("clicked", self.on_notify_all)
        push_url_btn = Gtk.Button(label="Abrir URL en Alumnos")
        push_url_btn.connect("clicked", self.on_push_url)
        vnc_btn = Gtk.Button(label="Ver Pantalla (VNC)")
        vnc_btn.connect("clicked", self.on_vnc)
        exe_btn = Gtk.Button(label="Ejecutar")
        exe_btn.connect("clicked", self.on_exec_all)
        for w in (self.action_entry, msg_btn, push_url_btn, vnc_btn, exe_btn):
            row2.append(w)
        content.append(row2)

        # Modern Libadwaita ListBox for workstations
        self.hosts_group = Adw.PreferencesGroup(
            title="Equipos del Aula",
            description="Seleccione un puesto para acciones individuales o deje ninguno seleccionado para actuar en toda el aula.",
        )
        self.list_box = Gtk.ListBox(selection_mode=Gtk.SelectionMode.SINGLE)
        self.list_box.add_css_class("boxed-list")
        self.list_box.connect("row-selected", self._on_row_selected)
        sw = Gtk.ScrolledWindow(child=self.list_box, vexpand=True)
        content.append(self.hosts_group)
        content.append(sw)

        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=0)
        outer.append(self.banner)
        outer.append(content)
        toolbar_view.set_content(outer)
        self.set_content(toolbar_view)
        self._refresh_table()

    def _on_row_selected(self, _lb, row) -> None:
        self.selected_ip = getattr(row, "host_ip", None) if row else None

    def _refresh_table(self) -> None:
        while (child := self.list_box.get_first_child()) is not None:
            self.list_box.remove(child)
        self.selected_ip = None
        if not self.hosts:
            self.list_box.append(
                Adw.ActionRow(
                    title="Ningún puesto detectado aún",
                    subtitle="Pulse «Escanear Aula» o «Añadir Equipo» para registrar ordenadores.",
                )
            )
            return
        for h in self.hosts:
            state = "Bloqueado" if h.locked else ("En línea" if h.online else "Registrado")
            row = Adw.ActionRow(
                title=f"{h.hostname or h.ip} ({h.ip})",
                subtitle=f"Usuario: {h.user} · Arq: {h.arch or 'amd64'} · Estado: {state}",
            )
            row.host_ip = h.ip
            self.list_box.append(row)

    def _targets(self) -> List[HostEntry]:
        if self.selected_ip:
            return [h for h in self.hosts if h.ip == self.selected_ip]
        return self.hosts

    def on_scan(self, _btn) -> None:
        subnet = self.subnet_entry.get_text().strip()
        found = discover_hosts(subnet)
        existing = {h.ip: h for h in self.hosts}
        for ip in found:
            info = {"hostname": ip, "user": "alumno", "arch": "amd64", "locked": False}
            try:
                info = TcosXmlRpcClient(ip).read_info()
            except Exception:
                pass
            existing[ip] = HostEntry(
                ip=ip,
                hostname=str(info.get("hostname", ip)),
                user=str(info.get("user", "alumno")),
                arch=str(info.get("arch", "amd64")),
                locked=bool(info.get("locked", False)),
                online=True,
            )
        self.hosts = list(existing.values())
        save_static_hosts(self.hosts, self.static_file)
        self._refresh_table()
        self.banner.set_title(f"Escaneo {subnet}: {len(found)} puestos detectados.")

    def on_add_host(self, _btn) -> None:
        dlg = Adw.Dialog(title="Añadir equipo de aula", content_width=400)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        box.set_margin_top(16)
        box.set_margin_bottom(16)
        box.set_margin_start(16)
        box.set_margin_end(16)
        ip_e = Adw.EntryRow(title="Dirección IP (ej. 192.168.1.50)")
        mac_e = Adw.EntryRow(title="MAC opcional (AA:BB:CC:DD:EE:FF)")
        name_e = Adw.EntryRow(title="Nombre de puesto (ej. Puesto-01)")
        grp = Adw.PreferencesGroup()
        grp.add(ip_e)
        grp.add(mac_e)
        grp.add(name_e)
        box.append(grp)
        ok_btn = Gtk.Button(label="Guardar Equipo")
        ok_btn.add_css_class("suggested-action")

        def _save(_b):
            ip_val = ip_e.get_text().strip()
            if ip_val:
                self.hosts.append(
                    HostEntry(
                        ip=ip_val,
                        mac=mac_e.get_text().strip(),
                        hostname=name_e.get_text().strip() or ip_val,
                    )
                )
                save_static_hosts(self.hosts, self.static_file)
                self._refresh_table()
            dlg.close()

        ok_btn.connect("clicked", _save)
        box.append(ok_btn)
        tv = Adw.ToolbarView(content=box)
        tv.add_top_bar(Adw.HeaderBar())
        dlg.set_child(tv)
        dlg.present(self)

    def broadcast_lock(self, lock: bool) -> None:
        ok = 0
        for h in self._targets():
            try:
                TcosXmlRpcClient(h.ip).lock_screen(lock)
                h.locked = lock
                h.online = True
                ok += 1
            except Exception:
                pass
        self._refresh_table()
        self.banner.set_title(f"{'Bloqueo' if lock else 'Desbloqueo'} aplicado en {ok} puesto(s).")

    def on_notify_all(self, _btn) -> None:
        msg = self.action_entry.get_text().strip()
        if not msg:
            return
        ok = 0
        for h in self._targets():
            try:
                TcosXmlRpcClient(h.ip).notify("Aviso del Profesor (TCOS)", msg)
                ok += 1
            except Exception:
                pass
        self.banner.set_title(f"Mensaje enviado a {ok} puesto(s).")

    def on_push_url(self, _btn) -> None:
        url = self.action_entry.get_text().strip()
        if not url.startswith(("https://", "http://")):
            self.banner.set_title("Introduzca una URL válida (ej. https://educacion.castillalamancha.es/educamosclm).")
            return
        ok = 0
        for h in self._targets():
            try:
                TcosXmlRpcClient(h.ip).open_url(url)
                ok += 1
            except Exception:
                pass
        self.banner.set_title(f"URL enviada a {ok} alumno(s).")

    def on_exec_all(self, _btn) -> None:
        cmd = self.action_entry.get_text().strip()
        for h in self._targets():
            try:
                out = TcosXmlRpcClient(h.ip).exec_cmd(cmd)
                self.banner.set_title(f"[{h.ip}] {out.strip()[:80]}")
            except Exception:
                pass

    def on_vnc(self, _btn) -> None:
        targets = self._targets()
        if not targets:
            return
        ip = targets[0].ip
        for viewer in ("xtigervncviewer", "vncviewer", "xvnc4viewer", "remmina"):
            if subprocess.call(["which", viewer], stdout=subprocess.DEVNULL) == 0:
                subprocess.Popen([viewer, f"{ip}:5900"])
                return
        self.banner.set_title(f"Instale tigervnc-viewer o remmina para conectar a {ip}:5900")

    def on_wol(self, _btn) -> None:
        sent = 0
        for h in self._targets():
            if h.mac:
                try:
                    wake_on_lan(h.mac)
                    sent += 1
                except Exception:
                    pass
        self.banner.set_title(f"Paquetes mágicos Wake-on-LAN enviados: {sent}")

    def on_about(self, _btn) -> None:
        dlg = Adw.AboutDialog(
            application_name="TcosMonitor (Molinux Suite de Aula)",
            version=__version__,
            copyright=__copyright__,
            comments="Gestión integral de aulas educativas en GNOME / Ubuntu 26.04 LTS.",
            license_type=Gtk.License.GPL_2_0,
        )
        dlg.present(self)


def main() -> int:
    app = Adw.Application(application_id="org.molinux.tcosmonitor")
    app.connect("activate", lambda a: TcosMonitorWindow(a).present())
    return app.run(None)


if __name__ == "__main__":
    raise SystemExit(main())
