"""XDG configuration paths and logging setup for MolinuxSync NG."""

import logging
import os
from pathlib import Path

APP_NAME = "molinuxsync"


def xdg_config_dir() -> Path:
    base = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    d = base / APP_NAME
    if os.geteuid() != 0:
        d.mkdir(parents=True, exist_ok=True)
    return d


def log_file_path() -> Path:
    if os.geteuid() == 0:
        return Path("/tmp") / f"{APP_NAME}.log"
    return xdg_config_dir() / f"{APP_NAME}.log"


def configure_logging(debug: bool = False) -> logging.Logger:
    logger = logging.getLogger(APP_NAME)
    if not logger.handlers:
        logger.setLevel(logging.DEBUG if debug else logging.INFO)
        fh = logging.FileHandler(log_file_path(), encoding="utf-8")
        fh.setFormatter(logging.Formatter("%(asctime)s %(name)s %(levelname)s %(message)s"))
        sh = logging.StreamHandler()
        sh.setLevel(logging.DEBUG if debug else logging.WARNING)
        logger.addHandler(fh)
        logger.addHandler(sh)
    return logger


def resolve_ui_dir() -> Path:
    candidates = [
        Path("/usr/share/MolinuxSync/ui"),
        Path(__file__).resolve().parent.parent / "ui",
    ]
    for c in candidates:
        if c.is_dir():
            return c
    return candidates[-1]
