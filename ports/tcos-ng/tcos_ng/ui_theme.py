"""Modern GTK 4 + Libadwaita styling helpers for TCOS-NG (Molinux 7.0 Cervantes)."""

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gdk, Gtk

MOLINUX_ADW_CSS = b"""
.molinux-accent {
    background-image: none;
    background-color: #8f1a33;
    color: #ffffff;
    font-weight: 600;
}
.molinux-accent:hover {
    background-color: #741227;
}
"""


def init_libadwaita_css() -> None:
    Adw.init()
    display = Gdk.Display.get_default()
    if display is not None:
        prov = Gtk.CssProvider()
        prov.load_from_data(MOLINUX_ADW_CSS)
        Gtk.StyleContext.add_provider_for_display(
            display, prov, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )
