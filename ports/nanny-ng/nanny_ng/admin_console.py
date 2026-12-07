"""Modern GNOME/Libadwaita Admin Console for Parental Control (`nanny-ng` GTK 4 + Adw)."""

import pwd
import subprocess
from pathlib import Path
from typing import List

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gtk

from nanny_ng import __version__
from nanny_ng.policy import (
    NannyConfig,
    UserPolicy,
    default_policy_path,
    generate_nftables_rules,
    load_applists,
)


def list_human_users() -> List[pwd.struct_passwd]:
    return [
        pw
        for pw in pwd.getpwall()
        if 1000 <= pw.pw_uid < 60000 and not pw.pw_shell.endswith(("nologin", "false"))
    ]


class NannyAdminWindow(Adw.ApplicationWindow):
    def __init__(self, app: Adw.Application):
        super().__init__(
            application=app,
            title="Control Parental (Nanny NG — Molinux 7.0)",
            default_width=680,
            default_height=540,
        )
        Adw.init()
        self.policy_path = default_policy_path()
        self.config = self._load_config()
        self.users = list_human_users()

        tv = Adw.ToolbarView()
        hb = Adw.HeaderBar()
        hb.set_title_widget(
            Adw.WindowTitle(title="Control Parental — Nanny NG", subtitle="Reglas nftables por usuario")
        )
        tv.add_top_bar(hb)

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        box.set_margin_top(14)
        box.set_margin_bottom(14)
        box.set_margin_start(18)
        box.set_margin_end(18)

        grp = Adw.PreferencesGroup(title="Política del Estudiante / Usuario")
        labels = [f"{u.pw_name} (UID {u.pw_uid})" for u in self.users] or ["(sin usuarios locales)"]
        self.user_row = Adw.ComboRow(title="Usuario destino", model=Gtk.StringList.new(labels))
        self.user_row.connect("notify::selected", lambda *_: self._refresh_fields())
        self.pc_row = Adw.SpinRow.new_with_range(15, 720, 15)
        self.pc_row.set_title("Límite diario de uso (minutos)")
        self.pc_row.set_value(120)
        self.web_row = Adw.SwitchRow(title="Bloquear navegación web HTTP/HTTPS (nftables)")
        self.im_row = Adw.SwitchRow(title="Bloquear mensajería instantánea")

        applists = load_applists()
        lists_info = ", ".join(f"{k} ({len(v)})" for k, v in applists.items())
        grp.add(self.user_row)
        grp.add(self.pc_row)
        grp.add(self.web_row)
        grp.add(self.im_row)
        grp.add(Adw.ActionRow(title="Listas supervisadas", subtitle=lists_info))
        box.append(grp)

        self.preview = Gtk.TextView(editable=False, monospace=True)
        sw = Gtk.ScrolledWindow(child=self.preview, vexpand=True)
        box.append(sw)

        apply_btn = Gtk.Button(label="Guardar Política y Aplicar Reglas nftables")
        apply_btn.add_css_class("suggested-action")
        apply_btn.connect("clicked", self.on_apply)
        box.append(apply_btn)

        tv.set_content(box)
        self.set_content(tv)
        self._refresh_fields()

    def _load_config(self) -> NannyConfig:
        if self.policy_path.is_file():
            return NannyConfig.from_json(self.policy_path.read_text(encoding="utf-8"))
        return NannyConfig()

    def _selected_user(self):
        idx = self.user_row.get_selected()
        if idx < len(self.users):
            return self.users[idx]
        return None

    def _refresh_fields(self) -> None:
        u = self._selected_user()
        if u and u.pw_name in self.config.users:
            p = self.config.users[u.pw_name]
            self.pc_row.set_value(p.daily_pc_minutes)
            self.web_row.set_active(p.block_browser)
            self.im_row.set_active(p.block_im)
        self.preview.get_buffer().set_text(generate_nftables_rules(self.config))

    def on_apply(self, _btn) -> None:
        u = self._selected_user()
        if not u:
            return
        self.config.users[u.pw_name] = UserPolicy(
            username=u.pw_name,
            uid=u.pw_uid,
            daily_pc_minutes=int(self.pc_row.get_value()),
            block_browser=self.web_row.get_active(),
            block_im=self.im_row.get_active(),
        )
        nft_txt = generate_nftables_rules(self.config)
        self.preview.get_buffer().set_text(nft_txt)
        try:
            self.policy_path.parent.mkdir(parents=True, exist_ok=True)
            self.policy_path.write_text(self.config.to_json(), encoding="utf-8")
            Path("/etc/nftables.d/molinux-nanny.nft").write_text(nft_txt, encoding="utf-8")
            subprocess.run(["nft", "-f", "/etc/nftables.d/molinux-nanny.nft"], check=False)
        except PermissionError:
            pass


def main() -> int:
    app = Adw.Application(application_id="org.molinux.nanny")
    app.connect("activate", lambda a: NannyAdminWindow(a).present())
    return app.run(None)


if __name__ == "__main__":
    raise SystemExit(main())
