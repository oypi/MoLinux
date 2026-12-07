"""Parental control policy store and nftables rule generator replacing iptables/Twisted."""

import json
import os
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Dict, List


@dataclass
class UserPolicy:
    username: str
    uid: int
    daily_pc_minutes: int = 120
    daily_web_minutes: int = 90
    block_browser: bool = False
    block_im: bool = False
    blocked_domains: List[str] = field(default_factory=list)


@dataclass
class NannyConfig:
    users: Dict[str, UserPolicy] = field(default_factory=dict)

    def to_json(self) -> str:
        return json.dumps({u: asdict(p) for u, p in self.users.items()}, indent=2)

    @classmethod
    def from_json(cls, raw: str) -> "NannyConfig":
        data = json.loads(raw)
        return cls(users={k: UserPolicy(**v) for k, v in data.items()})


def load_applists(base_dir: Path = Path("/etc/nanny/applists")) -> Dict[str, List[str]]:
    categories: Dict[str, List[str]] = {}
    if not base_dir.is_dir():
        return {
            "browsers": ["firefox", "chromium", "epiphany"],
            "email": ["thunderbird", "evolution"],
            "im": ["pidgin", "element-desktop"],
        }
    for f in sorted(base_dir.iterdir()):
        if f.is_file():
            categories[f.name] = [
                line.strip()
                for line in f.read_text(encoding="utf-8", errors="ignore").splitlines()
                if line.strip() and not line.startswith("#")
            ]
    return categories


def generate_nftables_rules(cfg: NannyConfig) -> str:
    """Emit atomic `table inet molinux_nanny` nftables script for restricted UIDs."""
    lines = [
        "#!/usr/sbin/nft -f",
        "table inet molinux_nanny",
        "delete table inet molinux_nanny",
        "table inet molinux_nanny {",
        "    chain output {",
        "        type filter hook output priority 0; policy accept;",
    ]
    for pol in cfg.users.values():
        if pol.block_browser:
            lines.append(
                f"        meta skuid {pol.uid} tcp dport {{ 80, 443 }} reject with tcp reset comment \"nanny-web-{pol.username}\""
            )
            lines.append(
                f"        meta skuid {pol.uid} udp dport 443 drop comment \"nanny-quic-{pol.username}\""
            )
        if pol.block_im:
            lines.append(
                f"        meta skuid {pol.uid} tcp dport {{ 5222, 6667, 6697 }} drop comment \"nanny-im-{pol.username}\""
            )
    lines.extend(["    }", "}"])
    return "\n".join(lines) + "\n"


def default_policy_path() -> Path:
    custom = os.environ.get("NANNY_POLICY_FILE")
    return Path(custom) if custom else Path("/etc/nanny/policy.json")
