import tempfile
import unittest
from pathlib import Path

from nanny_ng.daemon import sync_nftables_once
from nanny_ng.policy import NannyConfig, UserPolicy, generate_nftables_rules


class TestNannyPolicy(unittest.TestCase):
    def test_roundtrip_and_nftables_generation(self):
        cfg = NannyConfig(
            users={
                "alumno": UserPolicy(
                    username="alumno",
                    uid=1001,
                    daily_pc_minutes=60,
                    block_browser=True,
                    block_im=True,
                )
            }
        )
        parsed = NannyConfig.from_json(cfg.to_json())
        self.assertEqual(parsed.users["alumno"].uid, 1001)
        nft = generate_nftables_rules(parsed)
        self.assertIn("table inet molinux_nanny", nft)
        self.assertIn("meta skuid 1001 tcp dport { 80, 443 } reject", nft)

        with tempfile.TemporaryDirectory() as tmp:
            pol_file = Path(tmp) / "policy.json"
            nft_file = Path(tmp) / "molinux-nanny.nft"
            pol_file.write_text(cfg.to_json(), encoding="utf-8")
            out = sync_nftables_once(pol_file, nft_file, apply_kernel=False)
            self.assertIn("nanny-web-alumno", out)
            self.assertTrue(nft_file.is_file())


if __name__ == "__main__":
    unittest.main()
