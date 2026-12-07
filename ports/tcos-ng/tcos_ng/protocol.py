"""HMAC-authenticated XML-RPC classroom protocol, Wake-on-LAN, LAN scanner & confined HTTP share."""

import base64
import hashlib
import hmac
import ipaddress
import json
import os
import platform
import secrets
import shutil
import socket
import stat
import subprocess
import tempfile
import threading
import time
import urllib.parse
import xmlrpc.client
from collections import deque
from dataclasses import dataclass
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Dict, List, Optional, Set, Tuple
from xmlrpc.server import SimpleXMLRPCRequestHandler, SimpleXMLRPCServer

from tcos_ng import TCOS_SHARE_PORT, TCOS_XMLRPC_PORT

DEFAULT_SECRET_PATH = Path("/etc/tcos/secrets/tcosxmlrpc-passwd")
DEFAULT_ALLOWED_TEACHERS_PATH = Path("/etc/tcos/allowed_teachers.conf")
DEFAULT_AGENT_CONF_PATH = Path("/etc/tcos/agent.conf")
AUTH_MAX_SKEW_SECS = 30
MAX_NONCE_CACHE = 4096


@dataclass
class HostEntry:
    ip: str
    mac: str = ""
    hostname: str = ""
    user: str = "(sin sesión)"
    arch: str = ""
    locked: bool = False
    online: bool = False


def build_wol_packet(mac_address: str) -> bytes:
    """Build standard AMD Magic Packet (6x 0xFF + 16x 6-byte MAC)."""
    parts = [p for p in mac_address.replace("-", ":").split(":") if p]
    if len(parts) != 6:
        raise ValueError(f"Dirección MAC inválida: {mac_address}")
    hw = bytes(int(p, 16) for p in parts)
    return b"\xff" * 6 + hw * 16


def wake_on_lan(mac_address: str, broadcast: str = "255.255.255.255", port: int = 9) -> bool:
    pkt = build_wol_packet(mac_address)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
        sock.sendto(pkt, (broadcast, port))
    return True


def read_secret_token(path: Path = DEFAULT_SECRET_PATH) -> Optional[str]:
    """Fail-closed classroom secret reader (never returns a hardcoded public password)."""
    env_tok = os.environ.get("TCOS_AUTH_TOKEN")
    if env_tok and len(env_tok.strip()) >= 12:
        return env_tok.strip()
    if path.is_file():
        st = path.stat()
        # Reject secrets readable/writable by group/others (`o+rwx` or `g+rwx`)
        if (st.st_mode & (stat.S_IRWXG | stat.S_IRWXO)) != 0:
            return None
        try:
            tok = path.read_text(encoding="utf-8", errors="ignore").strip()
            return tok if len(tok) >= 12 else None
        except PermissionError:
            return None
    return None


def ensure_classroom_secret(path: Path = DEFAULT_SECRET_PATH) -> str:
    """Ensure a 256-bit per-classroom secret exists with strict 0600 permissions."""
    existing = read_secret_token(path)
    if existing:
        return existing
    path.parent.mkdir(parents=True, exist_ok=True)
    os.chmod(path.parent, 0o700)
    secret_val = secrets.token_hex(32)
    fd = os.open(str(path), os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        os.write(fd, (secret_val + "\n").encode("utf-8"))
    finally:
        os.close(fd)
    os.chmod(path, 0o600)
    return secret_val


def load_allowed_teachers(path: Path = DEFAULT_ALLOWED_TEACHERS_PATH) -> Optional[List[str]]:
    """Return allowed teacher CIDRs/IPs, or None if not explicitly restricted."""
    env_val = os.environ.get("TCOS_ALLOWED_TEACHERS", "").strip()
    if env_val:
        items = [x.strip() for x in env_val.replace(";", ",").split(",") if x.strip()]
        return items or None
    if path.is_file():
        lines = [
            ln.strip()
            for ln in path.read_text(encoding="utf-8", errors="ignore").splitlines()
            if ln.strip() and not ln.strip().startswith("#")
        ]
        return lines or None
    return None


def is_ip_allowed(peer_ip: str, allowlist: Optional[List[str]]) -> bool:
    if allowlist is None:
        return True
    try:
        addr = ipaddress.ip_address(peer_ip.split("%")[0])
    except ValueError:
        return False
    if addr.is_loopback:
        return True
    for item in allowlist:
        try:
            if "/" in item:
                if addr in ipaddress.ip_network(item, strict=False):
                    return True
            else:
                if addr == ipaddress.ip_address(item):
                    return True
        except ValueError:
            continue
    return False


def _payload_digest(args: Any) -> str:
    encoded = json.dumps(args, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


def sign_rpc_call(secret: str, method: str, args: Any, timestamp: Optional[int] = None, nonce: Optional[str] = None) -> Dict[str, Any]:
    """Build replay-resistant HMAC-SHA256 auth envelope; secret never leaves the host."""
    ts = int(time.time()) if timestamp is None else int(timestamp)
    n = secrets.token_hex(16) if nonce is None else str(nonce)
    msg = f"{ts}:{n}:{method}:{_payload_digest(args)}".encode("utf-8")
    sig = hmac.new(secret.encode("utf-8"), msg, hashlib.sha256).hexdigest()
    return {"ts": ts, "nonce": n, "sig": sig}


def verify_rpc_call(
    secret: str,
    method: str,
    args: Any,
    envelope: Any,
    seen_nonces: Optional[Set[str]] = None,
    nonce_order: Optional[deque] = None,
    now_ts: Optional[int] = None,
) -> bool:
    if not isinstance(envelope, dict):
        return False
    try:
        ts = int(envelope.get("ts", -1))
    except (TypeError, ValueError):
        return False
    nonce = str(envelope.get("nonce", ""))
    sig = str(envelope.get("sig", ""))
    if len(nonce) < 16 or len(sig) != 64:
        return False
    cur = int(time.time()) if now_ts is None else int(now_ts)
    if abs(cur - ts) > AUTH_MAX_SKEW_SECS:
        return False
    expected = sign_rpc_call(secret, method, args, timestamp=ts, nonce=nonce)["sig"]
    if not hmac.compare_digest(sig, expected):
        return False
    if seen_nonces is not None:
        if nonce in seen_nonces:
            return False
        seen_nonces.add(nonce)
        if nonce_order is not None:
            nonce_order.append(nonce)
            while len(nonce_order) > MAX_NONCE_CACHE:
                old = nonce_order.popleft()
                seen_nonces.discard(old)
    return True


def list_network_interfaces() -> List[Dict[str, str]]:
    """Modern Linux network enumeration without legacy netifaces C extension."""
    out: List[Dict[str, str]] = []
    net_dir = Path("/sys/class/net")
    if net_dir.is_dir():
        for iface in sorted(p.name for p in net_dir.iterdir()):
            if iface == "lo":
                continue
            oper = (net_dir / iface / "operstate").read_text(errors="ignore").strip()
            mac = (net_dir / iface / "address").read_text(errors="ignore").strip()
            out.append({"name": iface, "state": oper or "unknown", "mac": mac})
    return out


def detect_host_arch(fake_arch: Optional[str] = None) -> str:
    """Modern replacement for legacy `DetectArch` recognizing x86_64/amd64 natively."""
    if fake_arch:
        return fake_arch
    mach = platform.machine().lower()
    if mach in {"x86_64", "amd64"}:
        return "amd64"
    if mach in {"i386", "i686"}:
        return "i386"
    if mach in {"aarch64", "arm64"}:
        return "arm64"
    return mach


def load_static_hosts(path: Path = Path("/etc/tcos/static-hosts.conf")) -> List[HostEntry]:
    hosts: List[HostEntry] = []
    if not path.is_file():
        return hosts
    for raw in path.read_text(encoding="utf-8", errors="ignore").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        cols = [c.strip() for c in line.replace(",", "|").split("|")]
        if cols:
            hosts.append(
                HostEntry(
                    ip=cols[0],
                    mac=cols[1] if len(cols) > 1 else "",
                    hostname=cols[2] if len(cols) > 2 else cols[0],
                )
            )
    return hosts


def save_static_hosts(hosts: List[HostEntry], path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    lines = ["# Static TCOS classroom stations: IP|MAC|Hostname"]
    for h in hosts:
        lines.append(f"{h.ip}|{h.mac}|{h.hostname or h.ip}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def probe_tcp(ip: str, port: int = TCOS_XMLRPC_PORT, timeout: float = 0.25) -> bool:
    try:
        with socket.create_connection((ip, port), timeout=timeout):
            return True
    except OSError:
        return False


def discover_hosts(subnet_cidr: str, port: int = TCOS_XMLRPC_PORT) -> List[str]:
    """Fast threaded scan across a classroom /24 subnet."""
    net = ipaddress.ip_network(subnet_cidr, strict=False)
    ips = [str(ip) for ip in net.hosts()][:254]
    alive: List[str] = []
    lock = threading.Lock()

    def check(target: str) -> None:
        if probe_tcp(target, port=port, timeout=0.2):
            with lock:
                alive.append(target)

    threads = [threading.Thread(target=check, args=(ip,), daemon=True) for ip in ips]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return sorted(alive, key=lambda s: tuple(int(p) for p in s.split(".")))


class TcosXmlRpcClient:
    """Authenticated client talking to student agent (`tcosxmlrpc` / `tcos-student-agent`)."""

    def __init__(self, host: str, port: int = TCOS_XMLRPC_PORT, token: Optional[str] = None):
        self.host = host
        self.port = port
        resolved = token if token is not None else read_secret_token()
        if not resolved:
            raise PermissionError(
                "No existe secreto TCOS seguro (/etc/tcos/secrets/tcosxmlrpc-passwd con permisos 0600)."
            )
        self.token = resolved
        url = f"http://{host}:{port}/RPC2"
        self._proxy = xmlrpc.client.ServerProxy(url, allow_none=True)

    def _call(self, method: str, *args: Any) -> Any:
        env = sign_rpc_call(self.token, method, list(args))
        return getattr(self._proxy, method)(env, *args)

    def version(self) -> str:
        return str(self._call("tcos.version"))

    def read_info(self) -> Dict[str, Any]:
        return dict(self._call("tcos.read_info"))

    def notify(self, title: str, message: str) -> bool:
        return bool(self._call("tcos.notify", title, message))

    def lock_screen(self, lock: bool) -> bool:
        return bool(self._call("tcos.lock_screen", lock))

    def open_url(self, url: str) -> bool:
        return bool(self._call("tcos.open_url", url))

    def set_internet(self, enabled: bool) -> bool:
        return bool(self._call("tcos.set_internet", enabled))

    def exec_cmd(self, cmd: str) -> str:
        return str(self._call("tcos.exec_cmd", cmd))

    def screenshot_b64(self) -> str:
        return str(self._call("tcos.screenshot_b64"))


class _ConfinedHttpHandler(SimpleHTTPRequestHandler):
    """HTTP file server that rejects symlinks and directory traversal outside share_dir."""

    def translate_path(self, path: str) -> str:
        raw = super().translate_path(path)
        root = Path(self.directory).resolve()
        cand = Path(raw)
        # Walk parents up to root to block any symlink escape
        cur = cand
        while True:
            if cur.is_symlink():
                return str(root / "__BLOCKED_SYMLINK__")
            if cur == root or cur.parent == cur:
                break
            cur = cur.parent
        try:
            resolved = cand.resolve(strict=False)
            resolved.relative_to(root)
        except ValueError:
            return str(root / "__BLOCKED_TRAVERSAL__")
        return str(resolved)

    def log_message(self, format: str, *args: Any) -> None:
        return


class ClassroomFileShare:
    """Confined stdlib HTTP classroom file distributor replacing Python 2 Medusa FTPS."""

    def __init__(self, share_dir: Path, port: int = TCOS_SHARE_PORT, listen_host: str = "0.0.0.0"):
        self.share_dir = share_dir
        self.share_dir.mkdir(parents=True, exist_ok=True)
        try:
            os.chmod(self.share_dir, 0o750)
        except OSError:
            pass
        self.port = port
        self.listen_host = listen_host
        self._httpd: Optional[ThreadingHTTPServer] = None
        self._thread: Optional[threading.Thread] = None

    def start(self) -> int:
        handler = partial(_ConfinedHttpHandler, directory=str(self.share_dir.resolve()))
        self._httpd = ThreadingHTTPServer((self.listen_host, self.port), handler)
        actual_port = self._httpd.server_address[1]
        self._thread = threading.Thread(target=self._httpd.serve_forever, daemon=True)
        self._thread.start()
        return actual_port

    def stop(self) -> None:
        if self._httpd:
            self._httpd.shutdown()
            self._httpd.server_close()
            self._httpd = None


def _remote_exec_enabled(conf_path: Path = DEFAULT_AGENT_CONF_PATH) -> bool:
    if os.environ.get("TCOS_ALLOW_EXEC") == "1":
        return True
    if conf_path.is_file():
        txt = conf_path.read_text(encoding="utf-8", errors="ignore")
        return any(ln.strip() == "ALLOW_REMOTE_EXEC=1" for ln in txt.splitlines())
    return False


class _QuietHandler(SimpleXMLRPCRequestHandler):
    rpc_paths = ("/RPC2",)

    def log_message(self, format: str, *args: Any) -> None:
        return

    def do_POST(self) -> None:
        peer_ip = self.client_address[0]
        allowlist = getattr(self.server, "allowed_teachers", None)
        if not is_ip_allowed(peer_ip, allowlist):
            self.send_error(403, "Forbidden: host not authorized as TCOS teacher")
            return
        super().do_POST()


class TcosStudentAgent:
    """Hardened student-side classroom control daemon (fail-closed HMAC + IP allowlist)."""

    def __init__(
        self,
        listen_host: str = "0.0.0.0",
        port: int = TCOS_XMLRPC_PORT,
        token: Optional[str] = None,
        dry_run: bool = False,
        allowed_teachers: Optional[List[str]] = None,
        allow_exec: Optional[bool] = None,
    ):
        resolved = token if token is not None else read_secret_token()
        if not resolved:
            raise RuntimeError(
                "TCOS student agent fail-closed: falta /etc/tcos/secrets/tcosxmlrpc-passwd con permisos 0600."
            )
        if len(resolved) < 12:
            raise ValueError("El secreto TCOS debe tener al menos 12 caracteres.")
        self.token = resolved
        self.dry_run = dry_run
        self.allow_exec = _remote_exec_enabled() if allow_exec is None else allow_exec
        self.allowed_teachers = (
            allowed_teachers if allowed_teachers is not None else load_allowed_teachers()
        )
        self.locked = False
        self.internet_enabled = True
        self.last_url: Optional[str] = None
        self.last_message: Optional[Tuple[str, str]] = None
        self._seen_nonces: Set[str] = set()
        self._nonce_order: deque = deque()
        self._auth_lock = threading.Lock()
        self._server = SimpleXMLRPCServer(
            (listen_host, port), requestHandler=_QuietHandler, allow_none=True
        )
        self._server.allowed_teachers = self.allowed_teachers
        self.port = self._server.server_address[1]
        self._register()

    def _auth(self, method: str, envelope: Any, *args: Any) -> None:
        with self._auth_lock:
            ok = verify_rpc_call(
                self.token,
                method,
                list(args),
                envelope,
                seen_nonces=self._seen_nonces,
                nonce_order=self._nonce_order,
            )
        if not ok:
            raise PermissionError("Autenticación HMAC TCOS inválida o caducada")

    def _register(self) -> None:
        srv = self._server

        def version(env: Any) -> str:
            self._auth("tcos.version", env)
            return "tcos-ng-2026.0.89"

        def read_info(env: Any) -> Dict[str, Any]:
            self._auth("tcos.read_info", env)
            user = os.environ.get("USER") or os.environ.get("LOGNAME") or "alumno"
            return {
                "hostname": socket.gethostname(),
                "user": user,
                "arch": detect_host_arch(),
                "locked": self.locked,
                "internet_enabled": self.internet_enabled,
            }

        def notify(env: Any, title: str, message: str) -> bool:
            self._auth("tcos.notify", env, title, message)
            self.last_message = (str(title)[:120], str(message)[:500])
            if not self.dry_run and shutil.which("notify-send"):
                subprocess.Popen(["notify-send", self.last_message[0], self.last_message[1]])
            return True

        def lock_screen(env: Any, lock: bool) -> bool:
            self._auth("tcos.lock_screen", env, lock)
            self.locked = bool(lock)
            if not self.dry_run and shutil.which("loginctl"):
                subprocess.Popen(["loginctl", "lock-session" if self.locked else "unlock-session"])
            return True

        def open_url(env: Any, url: str) -> bool:
            self._auth("tcos.open_url", env, url)
            parsed = urllib.parse.urlparse(str(url))
            if parsed.scheme not in {"https", "http"} or not parsed.netloc:
                raise ValueError("Solo se permiten URLs http(s) válidas")
            self.last_url = str(url)
            if not self.dry_run:
                cmd = ["firefox", "--new-tab", self.last_url] if shutil.which("firefox") else ["xdg-open", self.last_url]
                subprocess.Popen(cmd)
            return True

        def set_internet(env: Any, enabled: bool) -> bool:
            self._auth("tcos.set_internet", env, enabled)
            self.internet_enabled = bool(enabled)
            return True

        def exec_cmd(env: Any, cmd: str) -> str:
            self._auth("tcos.exec_cmd", env, cmd)
            if not self.allow_exec:
                raise PermissionError(
                    "Ejecución remota arbitraria deshabilitada por seguridad (ALLOW_REMOTE_EXEC=1 requerido)"
                )
            if self.dry_run:
                return f"dry-run: {cmd}"
            res = subprocess.run(
                ["bash", "-lc", str(cmd)],
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                timeout=30,
            )
            return res.stdout

        def screenshot_b64(env: Any) -> str:
            self._auth("tcos.screenshot_b64", env)
            if self.dry_run:
                return base64.b64encode(b"PNG_PLACEHOLDER").decode()
            fd, tmp_str = tempfile.mkstemp(prefix="tcos-cap-", suffix=".png")
            os.close(fd)
            tmp = Path(tmp_str)
            try:
                for tool_cmd in (["grim", str(tmp)], ["scrot", "-o", str(tmp)]):
                    if shutil.which(tool_cmd[0]):
                        subprocess.run(tool_cmd, check=False, timeout=5)
                        if tmp.is_file() and tmp.stat().st_size > 0:
                            return base64.b64encode(tmp.read_bytes()).decode()
            finally:
                tmp.unlink(missing_ok=True)
            return ""

        srv.register_function(version, "tcos.version")
        srv.register_function(read_info, "tcos.read_info")
        srv.register_function(notify, "tcos.notify")
        srv.register_function(lock_screen, "tcos.lock_screen")
        srv.register_function(open_url, "tcos.open_url")
        srv.register_function(set_internet, "tcos.set_internet")
        srv.register_function(exec_cmd, "tcos.exec_cmd")
        srv.register_function(screenshot_b64, "tcos.screenshot_b64")

    def start_background(self) -> threading.Thread:
        t = threading.Thread(target=self._server.serve_forever, daemon=True)
        t.start()
        return t

    def stop(self) -> None:
        self._server.shutdown()
        self._server.server_close()
