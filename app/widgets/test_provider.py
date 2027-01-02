"""Verify the provider pipe without touching accounts, logs or the network."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest


class ProviderTests(unittest.TestCase):
    def test_sync_refresh_and_invalid_save(self):
        with tempfile.TemporaryDirectory() as root:
            env = dict(os.environ, TASKFLEX_TEST="1", TASKFLEX_HOME=root)
            with subprocess.Popen(
                [sys.executable, "-B", "provider.py"], cwd=Path(__file__).parent,
                env=env, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)
            ) as child:
                limit = threading.Timer(15, child.kill)
                limit.start()
                try:
                    def send(**data):
                        print(json.dumps(data), file=child.stdin, flush=True)

                    def read():
                        return json.loads(child.stdout.readline())

                    self.assertEqual(read()["connected"], [])
                    send(cmd="sync", keys=["tokens", "ChatGPT Usage"])
                    for _ in range(2):
                        messages = [read(), read()]
                        self.assertIn({"tokens": {"sources": {}}}, messages)
                        self.assertIn({"key": "ChatGPT Usage", "value": {"error": "No sample data"}}, messages)
                        if _ == 0:
                            send(cmd="refresh")
                    send(cmd="save", key="Currency", values=[])
                    self.assertIn("error", read())
                    child.stdin.close()
                    self.assertEqual(child.wait(timeout=5), 0)
                    self.assertFalse(list(Path(root).iterdir()))
                finally:
                    limit.cancel()
                    if child.poll() is None:
                        child.kill()

