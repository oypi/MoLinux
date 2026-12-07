"""Python 3 SyncEvolution profile & CLI wrapper preserving MolinuxSync behavior."""

import configparser
import io
import os
import re
import shutil
import subprocess
from pathlib import Path
from typing import Dict, List, Optional, Tuple


class SyncError(Exception):
    """Synchronization execution error carrying optional log details."""

    def __init__(self, message: str, log: Optional[str] = None):
        super().__init__(message)
        self.message = message
        self.log = log


class SyncProfile:
    """Represents a Funambol / CalDAV / CardDAV / SyncML account configuration."""

    def __init__(
        self,
        name: str,
        sync_url: str,
        username: str,
        sources: Optional[List[str]] = None,
    ):
        self.name = name
        self.sync_url = sync_url
        self.username = username
        self.sources = sources or ["addressbook", "calendar", "memo", "todo"]

    def to_ini(self) -> str:
        cp = configparser.ConfigParser()
        cp["config"] = {
            "syncURL": self.sync_url,
            "username": self.username,
            "useProxy": "0",
        }
        for src in self.sources:
            cp[f"source/{src}"] = {
                "sync": "two-way",
                "type": {
                    "addressbook": "addressbook:text/vcard",
                    "calendar": "calendar:text/calendar",
                    "memo": "memo:text/plain",
                    "todo": "todo:text/calendar",
                }.get(src, src),
            }
        buf = io.StringIO()
        cp.write(buf)
        return buf.getvalue()


class SyncEvolution:
    """Clean Python 3 binding over `syncevolution` and local XDG profile storage."""

    LOG_MARKER = re.compile(r"\[[A-Z]+\]")

    def __init__(self, config_root: Optional[Path] = None):
        self.config_root = config_root or (
            Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
            / "syncevolution"
        )

    def list_profiles(self) -> List[str]:
        if not self.config_root.is_dir():
            return []
        return sorted(
            p.name for p in self.config_root.iterdir() if p.is_dir() and not p.name.startswith(".")
        )

    def save_profile(self, profile: SyncProfile) -> Path:
        target = self.config_root / profile.name
        target.mkdir(parents=True, exist_ok=True)
        cfg_file = target / "config.ini"
        cfg_file.write_text(profile.to_ini(), encoding="utf-8")
        return cfg_file

    @classmethod
    def parse_result(cls, text_or_file) -> Tuple[Dict[str, Dict[str, int]], str]:
        """Parse SyncEvolution transaction summary table and logs."""
        if isinstance(text_or_file, str):
            fo = io.StringIO(text_or_file)
        else:
            fo = text_or_file
        results: Dict[str, Dict[str, int]] = {}
        log_buf = io.StringIO()
        in_table = False

        for line in fo:
            log_buf.write(line)
            if cls.LOG_MARKER.search(line):
                continue
            parts = [p.strip() for p in line.split("|") if p.strip()]
            if parts and parts[0].lower() in {"addressbook", "calendar", "memo", "todo"}:
                in_table = True
                stats = {}
                for token in parts[1:]:
                    if "=" in token:
                        k, v = token.split("=", 1)
                        try:
                            stats[k.strip()] = int(v.strip())
                        except ValueError:
                            pass
                results[parts[0].lower()] = stats
            elif in_table and line.strip().startswith("+--"):
                in_table = False

        return results, log_buf.getvalue()

    def run_sync(self, server: str) -> Tuple[Dict[str, Dict[str, int]], str]:
        exe = shutil.which("syncevolution")
        if not exe:
            raise SyncError(
                "El ejecutable 'syncevolution' no está instalado; perfil guardado en XDG.",
                log="",
            )
        proc = subprocess.run(
            [exe, server],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=120,
        )
        results, log_txt = self.parse_result(proc.stdout)
        if proc.returncode != 0:
            raise SyncError(f"SyncEvolution finalizó con código {proc.returncode}", log=log_txt)
        return results, log_txt
