"""Keep advisory exceptions confined to the historical interop clients."""

import json
import unittest
from unittest.mock import patch

from scripts import npm_audit


class NpmAuditTest(unittest.TestCase):
    def check_alert(self, lock, version, advisory):
        entry = {"name": "@modelcontextprotocol/sdk", "version": version}
        data = json.dumps({"packages": {"node_modules/mcp-2024-11-05": entry}})
        alert = {"url": f"https://github.com/advisories/{advisory}", "title": "fixture"}
        with patch.object(npm_audit.Path, "read_text", return_value=data), patch.object(
            npm_audit, "advisories", return_value={entry["name"]: [alert]}
        ) as query, patch("builtins.print"):
            failures = npm_audit.audit(lock)
            query.assert_called_once_with({entry["name"]: {version}})
            return failures

    def test_accepts_only_known_interop_alerts_on_original_pins(self):
        known = "GHSA-345p-7cg4-v4c7"
        self.assertEqual(self.check_alert(npm_audit.INTEROP, "1.0.4", known), 0)
        self.assertEqual(self.check_alert(npm_audit.INTEROP, "1.0.4", "new"), 1)
        self.assertEqual(self.check_alert(npm_audit.INTEROP, "1.0.5", known), 1)
        self.assertEqual(self.check_alert(npm_audit.SITE, "1.0.4", known), 1)
