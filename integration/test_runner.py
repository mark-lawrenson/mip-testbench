"""Exercise the public adapter protocol without a solver or external models."""

import json
import os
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

    def test_revision(self):
        sha = 'ca3b12c67ab4c9d90d1b72cbdcc69573fd1cf36a'
        base = Path('.amp/in/orb-backup')
        base.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=base) as tmp:
            python = Path(tmp).resolve() / 'python'
            python.write_text('#!/bin/sh\necho "PASS $4 calls=1 revision=$REPORTED"\n')
            python.chmod(0o700)
            for reported, expected in [('ca3b12c67', 'pass'), (sha, 'pass'),
                                       ('v0.1-65-gca3b12c67', 'pass'), ('v0.1-rc-2-65-g' + sha, 'pass'),
                                       ('6664cfc55', 'fail'), ('v0.1-65-g6664cfc55', 'fail'),
                                       ('ca3b12c67-65-g6664cfc55', 'fail'), ('v0.1', 'fail'), ('n/a', 'fail')]:
                env = dict(os.environ, REPORTED=reported, MT_HIGHSPY=str(python), MT_INTEGRATION_PREFIX=tmp,
                           MT_INTEGRATION_MODELS=tmp, MT_INTEGRATION_THREADS='1', MT_INTEGRATION_REVISION=sha)
                proc = subprocess.run([sys.executable, '-B', 'integration/cpp.py', 'py.mip-user-solution', tmp],
                                      env=env, capture_output=True, text=True)
                self.assertEqual(json.loads(proc.stdout)['status'], expected, reported)


if __name__ == '__main__':
    unittest.main()
