"""Untimed single-thread LP diagnostics. Keep each triple on one CPU and the same MPS bytes."""
import argparse
import concurrent.futures
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PHASES = 'setup presolve simplex ipx hipo crossover cleanup finish'.split()
FIELDS = 'status valid objective reload pivots ipm_iterations crossover_iterations fallback rows cols nz total'.split()


def measure(worker, blas, model, seed, cpu):
    # Never bind the source directory: the worker gets just the one input.
    command = ['taskset', '-c', str(cpu), 'bwrap', '--unshare-all', '--die-with-parent', '--new-session',
               '--clearenv', '--setenv', 'OPENBLAS_NUM_THREADS', '1', '--setenv', 'OMP_NUM_THREADS', '1',
               '--dev', '/dev', '--proc', '/proc', '--tmpfs', '/tmp', '--chdir', '/tmp']
    for path in ['/usr', '/lib', '/lib64', str(blas)]:
        command.extend(['--ro-bind', path, path])
    command.extend(['--ro-bind', worker, '/worker', '--ro-bind', model, '/input.mps', '/worker', '/input.mps', str(seed)])
    rows = []
    for strategy in (4, 5, 6):
        try:
            result = subprocess.run([*command, str(strategy)], capture_output=True, text=True, timeout=900, check=True)
            selected, *values = result.stdout.split()
            row = {key: float(value) if key == 'objective' else int(value)
                   for key, value in zip(FIELDS + PHASES, values, strict=True)}
            row['selected'] = selected
            if selected != 'none' and selected != ('simplex', 'ipx', 'hipo')[strategy - 4]:
                row['fallback'] = 1
            if not math.isfinite(row['objective']):
                row['objective'] = None
            if row['total'] <= 0 or sum(row[k] for k in PHASES) != row['total'] or min(row[k] for k in PHASES) < 0:
                raise ValueError('invalid instruction counts')
            if row['nz'] > 0 and selected == 'none':
                row['error'] = 'missing solver selection'
            if row['crossover_iterations'] > 0 and not row['crossover']:
                row['error'] = 'missing crossover boundary'
        except subprocess.TimeoutExpired:
            row = {'error': 'watchdog'}
        except subprocess.CalledProcessError as e:
            row = {'error': f'worker exit {e.returncode}: {e.stderr[:500]}'}
        except ValueError as e:
            row = {'error': str(e)}
        rows.append(dict(strategy=strategy, **row))
    return rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('models', type=Path, help='directory of permitted continuous .mps files')
    p.add_argument('--seed', type=int, required=True, action='append')
    p.add_argument('--jobs', type=int, default=1)
    args = p.parse_args()
    cpus = sorted(os.sched_getaffinity(0))
    if not 1 <= args.jobs <= len(cpus) or any(not 0 <= n <= 2147483647 for n in args.seed):
        p.error('invalid jobs or seed')
    models = sorted(args.models.resolve().glob('*.mps'))
    if not models or any(m.is_symlink() or not m.is_file() or any(c.isspace() for c in m.name) for m in models):
        p.error('expected regular .mps files without whitespace')
    # Use exactly the static library and BLAS behind candidate-hipo.
    if not os.environ.get('MT_CANDIDATE'):
        p.error('set MT_CANDIDATE with toolchain/build.sh candidate-hipo')
    shim = Path(os.environ['MT_CANDIDATE']).resolve()
    install = shim.parent / 'install'
    libs = subprocess.check_output(['ldd', shim], text=True).splitlines()
    paths = [Path(line.split()[2]) for line in libs if line.strip().startswith('libopenblas.so')]
    if len(paths) != 1 or not paths[0].is_absolute():
        p.error('candidate-hipo with its pinned OpenBLAS is required')
    blas = paths[0].parent
    failed = False
    with tempfile.TemporaryDirectory(dir=ROOT / 'target') as tmp:
        worker = Path(tmp) / 'lp-count'
        subprocess.run(['g++', '-O2', '-std=c++17', '-Wall', '-Wextra', ROOT / 'workers/highs-shim/lp-count.cpp',
                        f'-I{install}/include/highs', f'-L{install}/lib', '-lhighs', '-lhighs_extras', f'-L{blas}',
                        f'-Wl,-rpath,{blas}', '-lopenblas', '-ldl', '-lpthread', '-o', worker], check=True)
        subprocess.run([ROOT / 'toolchain/preflight.sh', '--models', args.models, '--reserved',
                        ROOT / 'batteries/lp-large-sealed.txt', '--blas', worker], stdout=sys.stderr, check=True)
        build = hashlib.sha256(worker.read_bytes()).hexdigest()

        # Snapshot once per model, so all strategies and seeds see the bytes we hash.
        def lane(cpu, files):
            ok = True
            snapshot = Path(tmp) / f'{cpu}.mps'
            for model in files:
                shutil.copyfile(model, snapshot)
                with snapshot.open('rb') as stream:
                    digest = hashlib.file_digest(stream, 'sha256').hexdigest()
                for seed in args.seed:
                    rows = measure(worker, blas, snapshot, seed, cpu)
                    valid = all('error' not in r and r.get('valid') and r['objective'] is not None for r in rows)
                    matched = valid and all(math.isclose(r['objective'], rows[0]['objective'], rel_tol=1e-7, abs_tol=1e-7)
                                            for r in rows)
                    ok &= matched
                    record = dict(model=model.stem, seed=seed, cpu=cpu, instance=digest, worker=build,
                                  matched=matched, runs=rows)
                    sys.stdout.write(json.dumps(record, allow_nan=False) + '\n')
                    sys.stdout.flush()
            return ok

        with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
            jobs = [pool.submit(lane, cpus[i], models[i::args.jobs]) for i in range(args.jobs)]
            for job in jobs:
                failed |= not job.result()
    return int(failed)


if __name__ == '__main__':
    sys.exit(main())
