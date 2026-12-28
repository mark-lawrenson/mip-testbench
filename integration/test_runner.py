"""Exercise the public adapter protocol without a solver or external models."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class Runner(unittest.TestCase):
    def test_verdict(self):
        base = Path('.amp/in/orb-backup')
        base.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=base) as tmp:
            adapter = Path(tmp) / 'adapter'
            adapter.write_text('''#!/bin/sh
case "$1" in
    c.mip-interrupt) exit 0;;
    c.logging-callback) echo '{"status":"pass","evidence":"no solver"}';;
    c.mip-user-solution) echo '{"status":"pass","solver":"fake","evidence":"crash"}'; exit 1;;
    lp.ipx) echo '{"status":"blocked","evidence":"missing"}';;
    lp.pdlp) echo '{"status":"unsupported","evidence":"absent"}';;
    *) echo '{"status":"pass","solver":"fake","evidence":"control"}';;
esac
''')
            adapter.chmod(0o700)
            for expected, name in [(0, 'lp.simplex'), (2, 'lp.ipx'), (2, 'lp.pdlp'),
                                   (2, 'c.simplex-overhead'), (1, 'c.mip-interrupt'),
                                   (1, 'c.logging-callback'), (1, 'c.mip-user-solution')]:
                out = Path(tmp) / name
                proc = subprocess.run([sys.executable, 'integration/run.py', '--out', out,
                                       '--adapter', adapter, '--case', 'mip.simplex', '--case', name],
                                      capture_output=True, text=True)
                self.assertEqual(proc.returncode, expected, proc.stderr)
                summary = json.loads((out / 'summary.json').read_text())
                self.assertEqual(summary['complete'], expected == 0)
                self.assertEqual(summary['counts']['pass'], 2 if expected == 0 else 1)


if __name__ == '__main__':
    unittest.main()
