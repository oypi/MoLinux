import tempfile
import unittest
import urllib.error
import urllib.request
from pathlib import Path

from tcos_ng.personalize import render_grub_netboot_cfg, render_pxelinux_cfg
from tcos_ng.protocol import (
    ClassroomFileShare,
    HostEntry,
    TcosStudentAgent,
    TcosXmlRpcClient,
    build_wol_packet,
    detect_host_arch,
    is_ip_allowed,
    load_static_hosts,
    read_secret_token,
    save_static_hosts,
    sign_rpc_call,
    verify_rpc_call,
)


class TestTcosClassroomSuite(unittest.TestCase):
    def test_xmlrpc_hmac_agent_and_fail_closed_security(self):
        # Missing secret must fail-closed instead of returning a hardcoded public default
        self.assertIsNone(read_secret_token(Path("/nonexistent/tcosxmlrpc-passwd")))
        with self.assertRaises(RuntimeError):
            TcosStudentAgent(listen_host="127.0.0.1", port=0, token="", dry_run=True)

        agent = TcosStudentAgent(
            listen_host="127.0.0.1",
            port=0,
            token="clave-aula-segura-2026",
            dry_run=True,
            allowed_teachers=["127.0.0.1"],
        )
        agent.start_background()
        try:
            cli = TcosXmlRpcClient("127.0.0.1", port=agent.port, token="clave-aula-segura-2026")
            self.assertIn("2026", cli.version())
            info = cli.read_info()
            self.assertEqual(info["arch"], detect_host_arch())
            self.assertFalse(info["locked"])

            self.assertTrue(cli.lock_screen(True))
            self.assertTrue(cli.read_info()["locked"])

            self.assertTrue(cli.open_url("https://educacion.castillalamancha.es/educamosclm"))
            self.assertEqual(agent.last_url, "https://educacion.castillalamancha.es/educamosclm")

            # Reject file:// URI and disabled remote shell execution
            with self.assertRaises(Exception):
                cli.open_url("file:///etc/passwd")
            with self.assertRaises(Exception):
                cli.exec_cmd("id")

            self.assertTrue(cli.notify("Profesor", "Abrid EducamosCLM"))
            self.assertEqual(agent.last_message, ("Profesor", "Abrid EducamosCLM"))

            bad = TcosXmlRpcClient("127.0.0.1", port=agent.port, token="clave-incorrecta-1234")
            with self.assertRaises(Exception):
                bad.version()
        finally:
            agent.stop()

    def test_replay_expiry_and_teacher_ip_allowlist(self):
        secret = "clave-centro-secreta-999"
        seen = set()
        env = sign_rpc_call(secret, "tcos.version", [], timestamp=1000)
        self.assertTrue(verify_rpc_call(secret, "tcos.version", [], env, seen_nonces=seen, now_ts=1005))
        # Replay of identical nonce is rejected
        self.assertFalse(verify_rpc_call(secret, "tcos.version", [], env, seen_nonces=seen, now_ts=1006))
        # Expired envelope is rejected
        self.assertFalse(verify_rpc_call(secret, "tcos.version", [], env, now_ts=1100))
        # Peer IP allowlist enforcement
        self.assertFalse(is_ip_allowed("192.168.1.99", ["192.168.1.10"]))
        self.assertTrue(is_ip_allowed("192.168.1.10", ["192.168.1.10"]))

    def test_wol_packet_static_hosts_and_confined_http_share(self):
        pkt = build_wol_packet("aa:bb:cc:dd:ee:ff")
        self.assertEqual(len(pkt), 102)
        self.assertTrue(pkt.startswith(b"\xff" * 6 + bytes.fromhex("aabbccddeeff")))

        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "hosts.conf"
            save_static_hosts([HostEntry("192.168.1.50", "aa:bb:cc:dd:ee:ff", "pc01")], p)
            loaded = load_static_hosts(p)
            self.assertEqual(len(loaded), 1)
            self.assertEqual(loaded[0].hostname, "pc01")

            secret_outside = Path(tmp) / "outside_secret.txt"
            secret_outside.write_text("TOP_SECRET", encoding="utf-8")
            share_dir = Path(tmp) / "share"
            share_dir.mkdir()
            (share_dir / "tema1.txt").write_text("Molinux Aula CLM", encoding="utf-8")
            (share_dir / "leak.txt").symlink_to(secret_outside)

            srv = ClassroomFileShare(share_dir, port=0, listen_host="127.0.0.1")
            port = srv.start()
            try:
                body = urllib.request.urlopen(f"http://127.0.0.1:{port}/tema1.txt").read().decode()
                self.assertEqual(body, "Molinux Aula CLM")
                with self.assertRaises(urllib.error.HTTPError):
                    urllib.request.urlopen(f"http://127.0.0.1:{port}/leak.txt")
            finally:
                srv.stop()

    def test_pxe_and_grub_netboot_generation(self):
        pxe = render_pxelinux_cfg("6.14.0-generic", arch="amd64")
        grub = render_grub_netboot_cfg("6.14.0-generic", arch="amd64")
        self.assertIn("vmlinuz-6.14.0-generic", pxe)
        self.assertIn("arch=amd64", pxe)
        self.assertIn("Molinux Aula TCOS 2026 (amd64)", grub)


if __name__ == "__main__":
    unittest.main()
