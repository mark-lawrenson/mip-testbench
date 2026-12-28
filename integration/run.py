"""Run the same contracts against an explicitly chosen build, never against PATH."""

import argparse
import collections
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from cases import CASES, TIERS
from models import generate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
STATES = ('pass', 'fail', 'blocked', 'unsupported', 'untested')


def invoke(command, work, timeout):
    with (work / 'stderr.log').open('x') as log:
        try:
            with subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=log,
                                  start_new_session=True) as child:
                try:
                    raw, _ = child.communicate(timeout=timeout)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.communicate()
                    return dict(status='fail', evidence=f'timeout after {timeout}s')
        except OSError as error:
            return dict(status='blocked', evidence=str(error))
    (work / 'stdout.log').write_bytes(raw)
    try:
        result = json.loads(raw)
        if not isinstance(result, dict) or result.get('status') not in STATES:
            raise ValueError('missing or invalid status')
        for field in (['evidence', 'solver'] if result['status'] == 'pass' else ['evidence']):
            if not isinstance(result.get(field), str) or not result[field].strip():
                raise ValueError(f'missing {field}')
        if child.returncode and result['status'] == 'pass':
            raise ValueError('nonzero exit with pass')
        return result
    except ValueError as error:
        return dict(status='fail', evidence=f'adapter exit {child.returncode}: {error}; see logs')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--target', choices=['cpp', 'rust'], default='cpp')
    p.add_argument('--adapter', type=Path)
    p.add_argument('--tier', choices=TIERS, default='dev')
    p.add_argument('--threads', type=int, choices=[1, 8], default=1)
    p.add_argument('--out', type=Path)
    p.add_argument('--prefix', type=Path, help='local HiGHS installation')
    p.add_argument('--revision', help='expected solver Git revision')
    p.add_argument('--quiet-host', action='store_true', help='allow timing on an isolated host')
    p.add_argument('--list', action='store_true', help='print all contracts, no runs')
    p.add_argument('--case', action='append', choices=CASES, help='diagnostic subset, not a gate')
    args = p.parse_args()
    if args.list:
        print(json.dumps(CASES, indent=2))
        return 0
    if not args.out or (args.target == 'rust' and not args.adapter):
        p.error('supply fresh --out and, for Rust, --adapter')
    if not args.adapter and not (args.prefix and re.fullmatch('[0-9a-f]{7,40}', args.revision or '')):
        p.error('C++ needs --prefix and a Git SHA for --revision')
    adapter = [args.adapter.resolve()] if args.adapter else [sys.executable, '-B', HERE / 'cpp.py']
    names = args.case or [k for k, v in CASES.items() if TIERS.index(v['tier']) <= TIERS.index(args.tier)]
    if len(set(names)) != len(names):
        p.error('duplicate case')
    out = args.out.resolve()
    if out.exists():
        p.error('--out must not exist; previous results are never overwritten')
    out.mkdir(parents=True, exist_ok=False)
    start = time.monotonic()
    models = out / 'models'
    models.mkdir()
    generate(models, args.quiet_host and any(k.endswith('-overhead') for k in names))
    if subprocess.run([ROOT / 'toolchain/preflight.sh', '--models', models],
                      stdout=sys.stderr, cwd=ROOT).returncode:
        return 2
    os.environ.update(MT_INTEGRATION_MODELS=str(models), MT_INTEGRATION_THREADS=str(args.threads),
                      MT_INTEGRATION_REVISION=args.revision or '',
                      MT_INTEGRATION_PREFIX=str(args.prefix.resolve()) if args.prefix else '')
    counts = collections.Counter(dict.fromkeys(STATES, 0))
    with (out / 'results.jsonl').open('x') as f:
        for name in names:
            work = out / name
            work.mkdir()
            before = time.monotonic()
            if CASES[name]['target'] not in (None, args.target):
                result = dict(status='unsupported', evidence='native interface of the other port')
            elif name.endswith('-overhead') and not args.quiet_host:
                result = dict(status='untested', evidence='requires an isolated timing host')
            else:
                timeout = 120 if CASES[name]['tier'] == 'dev' or name.endswith('-overhead') else 1800
                result = invoke([*adapter, name, work], work, timeout)
            result.update(case=name, target=args.target, threads=args.threads, revision=args.revision,
                          seconds=round(time.monotonic() - before, 4))
            print(json.dumps(result), file=f, flush=True)
            print(name, result['status'], result['evidence'], flush=True)
            counts[result['status']] += 1
    foreign = sum(CASES[k]['target'] not in (None, args.target) for k in names)
    complete = counts['pass'] > 0 and counts['pass'] == len(names) - foreign
    summary = dict(target=args.target, tier='subset' if args.case else args.tier, threads=args.threads,
                   counts=counts, off_target=foreign, complete=complete, seconds=round(time.monotonic()-start, 3))
    print(json.dumps(summary))
    (out / 'summary.json').write_text(json.dumps(summary) + '\n')
    return 1 if counts['fail'] else 0 if complete else 2


if __name__ == '__main__':
    sys.exit(main())
