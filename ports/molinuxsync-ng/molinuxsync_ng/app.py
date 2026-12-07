"""Modern GNOME/Libadwaita GUI for MolinuxSync NG supporting SyncML / CalDAV / CardDAV profiles."""

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gtk

from molinuxsync_ng import __copyright__, __version__
from molinuxsync_ng.config import configure_logging
from molinuxsync_ng.syncevolution import SyncError, SyncEvolution, SyncProfile


class MolinuxSyncWindow(Adw.ApplicationWindow):
    def __init__(self, app: Adw.Application):
        super().__init__(
            application=app,
            title="MolinuxSync — Sincronización CalDAV / CardDAV",
            default_width=660,
            default_height=480,
        )
        Adw.init()
        self.sync_eng = SyncEvolution()
        self.logger = configure_logging()

        tv = Adw.ToolbarView()
        hb = Adw.HeaderBar()
        hb.set_title_widget(
            Adw.WindowTitle(title=f"MolinuxSync {__version__}", subtitle="Sincronización PIM / Calendario")
        )
        about_btn = Gtk.Button(label="Acerca de")
        about_btn.connect("clicked", self.on_about_clicked)
        hb.pack_end(about_btn)
        tv.add_top_bar(hb)

        vbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        vbox.set_margin_top(14)
        vbox.set_margin_bottom(14)
        vbox.set_margin_start(18)
        vbox.set_margin_end(18)

        grp = Adw.PreferencesGroup(title="Configuración de Cuenta")
        self.name_row = Adw.EntryRow(title="Nombre del perfil", text="educa-pim")
        self.url_row = Adw.EntryRow(title="Servidor CalDAV / CardDAV / SyncML")
        self.user_row = Adw.EntryRow(title="Usuario")
        grp.add(self.name_row)
        grp.add(self.url_row)
        grp.add(self.user_row)
        vbox.append(grp)

        btn_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        save_btn = Gtk.Button(label="Guardar perfil")
        save_btn.connect("clicked", self.on_save_clicked)
        sync_btn = Gtk.Button(label="Sincronizar ahora")
        sync_btn.add_css_class("suggested-action")
        sync_btn.connect("clicked", self.on_sync_clicked)
        btn_row.append(save_btn)
        btn_row.append(sync_btn)
        vbox.append(btn_row)

        self.log_view = Gtk.TextView(editable=False, wrap_mode=Gtk.WrapMode.WORD_CHAR, monospace=True)
        sw = Gtk.ScrolledWindow(child=self.log_view, vexpand=True)
        vbox.append(sw)

        tv.set_content(vbox)
        self.set_content(tv)
        self._append_log("Perfiles configurados: " + (", ".join(self.sync_eng.list_profiles()) or "(ninguno)"))

    def _append_log(self, msg: str) -> None:
        buf = self.log_view.get_buffer()
        buf.insert(buf.get_end_iter(), msg + "\n")

    def on_save_clicked(self, _btn) -> None:
        name = self.name_row.get_text().strip()
        if not name:
            self._append_log("Error: especifique un nombre de perfil.")
            return
        prof = SyncProfile(name, self.url_row.get_text().strip(), self.user_row.get_text().strip())
        path = self.sync_eng.save_profile(prof)
        self._append_log(f"Perfil guardado en {path}")

    def on_sync_clicked(self, _btn) -> None:
        name = self.name_row.get_text().strip()
        try:
            res, log_txt = self.sync_eng.run_sync(name)
            self._append_log(f"Sincronización OK: {res}\n{log_txt}")
        except SyncError as exc:
            self._append_log(f"[Aviso] {exc.message}")

    def on_about_clicked(self, _btn) -> None:
        dlg = Adw.AboutDialog(
            application_name="MolinuxSync",
            version=__version__,
            copyright=__copyright__,
            comments="Cliente moderno CalDAV / CardDAV / SyncEvolution para Molinux 7.0 «Cervantes».",
            license_type=Gtk.License.GPL_3_0,
        )
        dlg.present(self)


def main() -> int:
    app = Adw.Application(application_id="org.molinux.sync")
    app.connect("activate", lambda a: MolinuxSyncWindow(a).present())
    return app.run(None)


if __name__ == "__main__":
    raise SystemExit(main())
