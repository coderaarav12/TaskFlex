"""Synthetic previous versions, including Windows user-scoped encrypted blobs."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import provider


@unittest.skipUnless(os.name == "nt", "Windows DPAPI")
class ImportTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.dest = self.root / "next"
        self.old = self.root / "Programs/TaskFlex/connections.bin"
        self.old.parent.mkdir(parents=True)
        self.vault = self.dest / "widget-connections.bin"
        for p in [patch.dict(os.environ, LOCALAPPDATA=str(self.root)),
                  patch.multiple(provider, TESTING=False, ROOT=self.root/"test/widgets",
                                 HOME=self.dest, vault=self.vault)]:
            p.start()
            self.addCleanup(p.stop)
        os.environ.pop("TASKFLEX_HOME", None)
        os.environ.pop("TASKFLEX_TRIAL", None)

    def protect(self, data, path=None):
        import win32crypt
        blob = win32crypt.CryptProtectData(json.dumps(data).encode(), "Fixture", None, None, None, 0)
        (path or self.old).write_bytes(blob)
        return blob

    def test_merge_preferences_never_overwrites_or_imports_commands(self):
        key = "a"*32
        prior = self.root/"Orbit/profiles"/key
        prior.mkdir(parents=True)
        (prior/"auth.json").write_text('{"fixture":true}')
        (prior/"config.toml").write_text("untrusted = true")
        blob = self.protect({"Orbit profiles":[key,key,"../outside","b"*32],
                             "alias."+key:["Work"],"alias.":["Personal"],
                             "Gmail":["sample-secret"],"Currency":["USD/INR","1"],
                             "bad":["unknown"]})
        config, message = provider.import_accounts({"Currency":["USD/CAD","3"]}, provider.legacy_vault())
        self.assertIn("missing", message)
        self.assertEqual(config, provider.unlock())
        self.assertEqual(config["profiles"], [key])
        self.assertEqual(config["aliases"], {key:"Work", "":"Personal"})
        self.assertEqual(config["Currency"], ["USD/CAD","3"])
        self.assertEqual(config["Gmail"], ["sample-secret"])
        self.assertNotIn(b"sample-secret", self.vault.read_bytes())
        self.assertNotIn("bad", config)
        self.assertEqual(self.old.read_bytes(), blob)
        new = self.dest/"profiles"/key
        self.assertNotIn("untrusted", (new/"config.toml").read_text())
        self.assertEqual((new/"auth.json").read_bytes(), (prior/"auth.json").read_bytes())
        (new/"auth.json").write_text("{}")
        self.assertEqual(provider.import_accounts(config, self.old)[0], config)
        self.assertEqual((new/"auth.json").read_text(), "{}")

    def test_google_uses_only_protected_token(self):
        self.protect({"YouTube":["@google"],"Gmail":["@google"]})
        token = self.protect({"refresh_token":"fixture"}, self.old.parent/"orbit-youtube.readonly.bin")
        result, _ = provider.import_accounts({}, self.old)
        self.assertEqual(result, {"YouTube":["@google"]})
        self.assertEqual((self.dest/"taskflex-youtube.readonly.bin").read_bytes(), token)

    def test_invalid_vault_and_isolation(self):
        self.old.write_bytes(b"not a vault")
        current = {"profiles":["c"*32]}
        self.assertEqual(provider.import_accounts(current, self.old)[0], current)
        self.assertFalse(self.dest.exists())
        for name in ("TASKFLEX_HOME","TASKFLEX_TRIAL"):
            with patch.dict(os.environ, {name:"1"}):
                self.assertIsNone(provider.legacy_vault())
        with patch.object(provider, "TESTING", True):
            self.assertIsNone(provider.legacy_vault())

