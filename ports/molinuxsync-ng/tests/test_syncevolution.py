import tempfile
import unittest
from pathlib import Path

from molinuxsync_ng.syncevolution import SyncEvolution, SyncProfile


class TestMolinuxSync(unittest.TestCase):
    def test_profile_save_and_list(self):
        with tempfile.TemporaryDirectory() as tmp:
            eng = SyncEvolution(config_root=Path(tmp))
            prof = SyncProfile("jccm_test", "https://example.jccm.es/sync", "docente1")
            cfg = eng.save_profile(prof)
            self.assertTrue(cfg.is_file())
            self.assertIn("https://example.jccm.es/sync", cfg.read_text(encoding="utf-8"))
            self.assertEqual(eng.list_profiles(), ["jccm_test"])

    def test_parse_result(self):
        sample = """[INFO] Sync starting
| addressbook | added=2 | updated=1 | deleted=0 |
| calendar | added=0 | updated=3 |
+---------------------------------------------+
"""
        res, log_txt = SyncEvolution.parse_result(sample)
        self.assertEqual(res["addressbook"]["added"], 2)
        self.assertEqual(res["calendar"]["updated"], 3)
        self.assertIn("Sync starting", log_txt)


if __name__ == "__main__":
    unittest.main()
