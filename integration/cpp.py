"""Adapter for a local installation. Never fall back to a system HiGHS."""

import json
import math
import os
import platform
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys

from cases import CASES

here = Path(__file__).resolve().parent
name, work = sys.argv[1], Path(sys.argv[2])
prefix = Path(os.environ['MT_INTEGRATION_PREFIX'])
models = Path(os.environ['MT_INTEGRATION_MODELS'])
threads = os.environ['MT_INTEGRATION_THREADS']
revision = os.environ['MT_INTEGRATION_REVISION']
lib = prefix / 'lib'
static = (lib / 'libhighs.a').is_file() and not (lib / 'libhighs.so').exists()
os.environ['LD_LIBRARY_PATH'] = str(lib)
os.environ['PKG_CONFIG_PATH'] = str(lib / 'pkgconfig')
os.environ.pop('LD_PRELOAD', None)


def finish(status, evidence):
    print(json.dumps(dict(status=status, evidence=evidence, solver=f'{prefix} {revision}')))
    sys.exit(0 if status == 'pass' else 1)


def check(ok, reason):
    if not ok:
        finish('fail', reason)


def execute(*cmd, allow_error=False, **env):
    print(*cmd, file=sys.stderr, flush=True)
    try:
        proc = subprocess.run(cmd, cwd=work, env={**os.environ, **env}, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, errors='replace')
    except FileNotFoundError:
        finish('blocked', f'missing {cmd[0]}')
    print(proc.stdout, file=sys.stderr, flush=True)
    if not allow_error:
        check(proc.returncode == 0, f'{cmd[0]} exited {proc.returncode}; see stderr.log')
    return proc


def commit(described):
    # HiGHS reports what `git describe --always` prints: the hash alone, or
    # TAG-N-gHASH when a tag is reachable. The tag alone names no commit.
    found = re.fullmatch(r'(?:.+-\d+-g)?([a-f0-9]{7,40})', described)
    return found[1] if found else ''


def identity(text):
    found = re.search(r'(?:git hash: |revision=)([^\s()]+)', text)
    sha = commit(found[1]) if found else ''
    check(sha and len(revision) >= 7 and (sha.startswith(revision) or revision.startswith(sha)),
          'missing or wrong solver revision')


def linked(binary, directory):
    deps = execute('ldd', binary).stdout
    match = re.search(r'libhighs\.so\S* => (\S+)', deps)
    if static and directory == lib:
        check(not match, 'expected a statically linked target')
        return
    check(match and Path(match[1]).resolve().is_relative_to(directory.resolve()),
          'not linked to the selected shared library')


def solve(case):
    kind, solver = case.split('.')
    mip = kind == 'mip'
    options = work / (case + '.options')
    settings = f'presolve = off\nthreads = {threads}\n'
    if mip:
        settings += (f'mip_lp_solver = {solver}\nlog_dev_level = 1\nhighs_analysis_level = 130\n'
                     'mip_find_analytic_centre = false\n'
                     'mip_heuristic_run_early_search = false\nmip_heuristic_run_feasibility_jump = false\nmip_small_tree = false\n')
    else:
        settings += f'solver = {solver}\n'
    options.write_text(settings)
    proc = execute(prefix / 'bin/highs', '--options_file', options,
                   models / ('root.mps' if mip else 'small.mps'), allow_error=True)
    log = proc.stdout
    identity(log)
    if solver == 'hipo' and proc.returncode and 'HiPO solver was requested' in log and 'unavailable' in log:
        return False
    check(proc.returncode == 0 and 'ERROR:' not in log, 'solver execution failed')
    if mip:
        check(re.search(r'^  Status\s+Optimal$', log, re.M), 'MIP status')
        for side in ('Primal', 'Dual'):
            bound = re.search(rf'^  {side} bound\s+(\S+)', log, re.M)
            check(bound and math.isclose(float(bound[1]), -15, rel_tol=1e-6), side + ' bound')
        # The analytic centre runs IPX even on a simplex root. Inspect the
        # first relaxation before cuts, never a bare solver name in the log.
        root = re.search(r'finish first LP solve\n[^\n]*?\s-15\.5\s[^\n]*?\s(\d+)\s+[\d.]+s', log)
        check(root and 'start first LP solve (without basis)' in log, 'missing fractional root')
        simplex = bool(re.search(r'^(?:Du|Pr) simplex \(no basis\)\s+[1-9]\d*\s', log, re.M))
        check(simplex == (solver == 'simplex') and (int(root[1]) > 0) == simplex,
              'unexpected root simplex work')
        if not simplex and solve('lp.hipo'):
            # Dual-IPM builds have no identifying counter. On the same input,
            # stop at the first backend *inside* the root relaxation. The
            # uninterrupted run above independently checked the final answer.
            trace = execute('gdb', '-q', '-nx', '-batch', '-iex', 'set auto-load off',
                            '-ex', 'set breakpoint pending on', '-ex', 'break HighsLpRelaxation::run(bool)',
                            '-ex', 'run', '-ex', 'disable 1', '-ex', 'break solveLpHipo(HighsLpSolverObject&)',
                            '-ex', 'break solveLpIpx(HighsLpSolverObject&)', '-ex', 'break HEkk::solve(bool)',
                            '-ex', 'continue', '-ex', 'bt 24', '--args', prefix / 'bin/highs',
                            '--options_file', options, models / 'root.mps', allow_error=True).stdout
            frame = re.search(r'^#0 .*?(solveLpHipo|solveLpIpx|HEkk::solve)\(', trace, re.M)
            if not frame or not re.search(r'^#\d+ .*HighsLpRelaxation::run\(', trace, re.M):
                finish('blocked', 'root IPM needs GDB and unstripped solver symbols')
            check(frame[1].lower() == 'solvelp' + solver, 'wrong IPM at root')
    else:
        obj = re.search(r'^Objective value\s*:\s*(\S+)', log, re.M)
        check(re.search(r'^Model status\s*:\s*Optimal$', log, re.M) and obj and
              math.isclose(float(obj[1]), 65, rel_tol=1e-4 if solver == 'pdlp' else 1e-6), 'LP answer')
        method = {'simplex': 'Simplex', 'pdlp': 'PDLP'}.get(solver, 'IPM')
        check(re.search(rf'^{method}\s+iterations:\s*[1-9]', log, re.M), 'no requested iterations')
        if solver in ('ipx', 'hipo'):
            marker = 'Ipx: IPM' if solver == 'ipx' else 'Running HiPO'
            check(marker in log, 'wrong IPM')
    return True


def run_client(cmd, case):
    output = execute(*cmd, models, case).stdout.strip().splitlines()
    check(output and output[-1].startswith('PASS ' + case + ' '), 'missing case result')
    if case == 'consumer-hipo':
        check('Running HiPO' in output, 'consumer silently used another solver')
    identity(output[-1])
    return output[-1]


def native(lang):
    exe = work.parent / ('client-' + lang)
    if not exe.exists():
        execute('cc' if lang == 'c' else 'c++', '-O2', '-I', prefix / 'include/highs',
                '-c', here / ('client.' + lang), '-o', work / 'client.o')
        execute('c++', work / 'client.o', lib / ('libhighs.a' if static else 'libhighs.so'),
                '-pthread', '-o', work / 'probe')
        linked(work / 'probe', lib)
        (work / 'probe').rename(exe)
    return [exe]


def required(key):
    if not os.environ.get(key):
        finish('blocked', f'set {key}')
    return Path(os.environ[key]).absolute()


def consumer(mode, hipo=False, flags=()):
    os.environ['LD_LIBRARY_PATH'] = str(lib)
    if mode == 'pkg-config':
        check(Path(execute('pkg-config', '--variable=prefix', 'highs').stdout.strip()).resolve() == prefix,
              'wrong pkg-config prefix')
        args = ['--static'] if static else []
        flags = shlex.split(execute('pkg-config', *args, '--cflags', '--libs', 'highs').stdout)
        exe = work / 'consumer'
        execute('c++', here / 'client.cpp', *flags, '-o', exe)
        linked(exe, lib)
    else:
        source = prefix
        if mode == 'moved':
            source = work / 'moved'
            shutil.copytree(prefix, source, symlinks=True)
        if mode == 'build':
            source = required('MT_HIGHS_BUILD')
        if mode in ('fetch', 'subproject'):
            source = required('MT_HIGHS_SOURCE')
        # Do not hide missing or stale RPATHs with the original installation.
        os.environ.pop('LD_LIBRARY_PATH')
        build = work / ('build-' + mode)
        execute('cmake', '-S', here, '-B', build, f'-DSOURCE={source}', f'-DMODE={mode}',
                '-DFETCHCONTENT_FULLY_DISCONNECTED=ON', '-DCMAKE_BUILD_TYPE=Release', *flags)
        execute('cmake', '--build', build, '--target', 'consumer', '-j', '3')
        exe = Path((build / 'binary').read_text())
        library = Path((build / 'library').read_text()).resolve()
        location = build if mode in ('fetch', 'subproject') else source
        check(library.is_relative_to(location.resolve()), 'CMake selected another installation')
        if library.suffix != '.a':
            linked(exe, location)
    return run_client([exe], 'consumer-hipo' if hipo else 'consumer')


def variant():
    # A matrix cell is eligible only when the supplied build actually matches.
    cache = required('MT_HIGHS_BUILD') / 'CMakeCache.txt'
    if not cache.exists():
        finish('blocked', 'missing build cache')
    cfg = dict(re.findall(r'^(\w+):\w+=(.*)$', cache.read_text(), re.M))
    if Path(cfg['CMAKE_INSTALL_PREFIX']).resolve() != prefix:
        finish('blocked', 'CMake cache belongs to another prefix')
    hipo = cfg.get('HIPO') == 'ON'
    if name.startswith('smoke.'):
        kind = name.split('.')[-1]
        actual = 'debug' if cfg.get('CMAKE_BUILD_TYPE') == 'Debug' else (
            'hipo' if hipo else 'static' if static else 'default')
        if kind != actual:
            finish('blocked', f'needs {kind} build, have {actual}')
        linked(prefix / 'bin/highs', lib)
        probes = ['lp.simplex', 'lp.ipx', 'lp.pdlp', 'mip.simplex', 'mip.ipx']
        if hipo:
            probes += ['lp.hipo', 'mip.hipo']
        for probe in probes:
            check(solve(probe), f'backend unavailable: {probe}')
        finish('pass', f'{kind}: ' + ', '.join(probes))
    link = ('D' if cfg.get('BUILD_SHARED_EXTRAS_LIB') == 'ON' else 'S') + ('S' if static else 'D')
    provider = 'none'
    if hipo:
        provider = ('bundled' if cfg.get('BUILD_OPENBLAS') == 'ON' else
                    'generic' if cfg.get('BLA_VENDOR') == 'Generic' else
                    'blas-libraries' if cfg.get('BLAS_LIBRARIES') else 'system')
    if name != f'consumer.linux.{provider}.{link}':
        finish('blocked', f'build is {provider}.{link}')
    modes = ['install', 'moved', 'build', 'subproject'] if hipo else []
    if provider in ('system', 'none'):
        modes.append('pkg-config')
    flags = [f'-D{k}={cfg[k]}' for k in ('HIPO', 'BUILD_SHARED_LIBS', 'BUILD_SHARED_EXTRAS_LIB',
                                        'BLA_VENDOR', 'BLAS_LIBRARIES', 'BUILD_OPENBLAS') if k in cfg]
    if provider == 'bundled':
        flags.append(f'-DFETCHCONTENT_SOURCE_DIR_OPENBLAS={required("MT_OPENBLAS_SOURCE")}')
    for mode in modes:
        consumer(mode, hipo, flags if mode == 'subproject' else ())
    if not hipo:
        check(not solve('lp.hipo') and solve('lp.ipx'), 'expected IPX only')
    finish('pass', f'{provider}.{link}: ' + ', '.join(modes))


def release_check():
    source = required('MT_HIGHS_SOURCE')
    sha = execute('git', '-C', source, 'rev-parse', '--verify', revision + '^{commit}').stdout.strip()
    check(sha.startswith(revision), 'source revision mismatch')
    if name == 'release.ci':
        # Read a saved GitHub Actions response. Never trigger a workflow.
        response = json.loads(required('MT_INTEGRATION_CI').read_text())
        runs = response['workflow_runs']
        if not runs or len(runs) != response['total_count']:
            finish('blocked', 'empty or incomplete CI history')
        check(all(r['head_sha'] == sha and r['status'] == 'completed' and r['conclusion'] == 'success'
                  for r in runs), 'wrong head or not all runs green')
        finish('pass', f'{len(runs)} successful runs for {sha}')
    base = os.environ.get('MT_RELEASE_BASE')
    if not base:
        finish('blocked', 'set MT_RELEASE_BASE to the previous release SHA')
    if name == 'release.version':
        diff = execute('git', '-C', source, 'diff', base, sha, '--', 'Version.txt', 'pyproject.toml',
                       'highs/HConfig*.in', 'highspy-extras/pyproject.toml').stdout
    else:
        os.environ.pop('LD_LIBRARY_PATH')
        old, new = [json.loads(execute(required(key), '-I', here / 'options.py').stdout)
                    for key in ('MT_PREVIOUS_HIGHSPY', 'MT_HIGHSPY')]
        for record, ref in ((old, base), (new, sha)):
            built = commit(record['revision'])
            check(built and ref.startswith(built) and record['options'],
                  'wrong highspy revision or empty option set')
        before, after = old['options'], new['options']
        changes = {k: [before.get(k), after.get(k)] for k in sorted(before.keys() | after.keys())
                   if before.get(k) != after.get(k)}
        diff = json.dumps(changes, indent=2) if changes else ''
    (work / 'comparison.txt').write_text(diff)
    if diff:
        finish('blocked', 'review differences in comparison.txt')
    finish('pass', f'no differences against {base}')


def nuget():
    arch = {'x86_64': 'x64', 'aarch64': 'arm64'}.get(platform.machine())
    if not arch or name not in ('nuget.linux', f'nuget.linux.{arch}.with', f'nuget.linux.{arch}.without'):
        finish('blocked', 'requires another architecture')
    if static:
        finish('blocked', 'NuGet needs the native shared library')
    extras = name.endswith('.with')
    feed = work / 'feed'
    feed.mkdir()
    version = '0.0.0-local'
    if extras:
        packages = required('MT_DOTNET_BUILD') / 'dotnet'
    else:
        # Reuse the exact native library being checked, not a second build.
        execute('cmake', '-S', required('MT_HIGHS_SOURCE'), '-B', work / 'config',
                '-DCSHARP=ON', '-DBUILD_DOTNET=ON', '-DBUILD_TESTING=OFF')
        packages = work / 'config/dotnet'
        shutil.copy(lib / 'libhighs.so', packages / f'Highs.Native/runtimes/linux-{arch}/native/highs.so')
    for package in (['Highs.Native', 'Highs.Native.Extras'] if extras else ['Highs.Native']):
        project = packages / package / (package + '.csproj')
        if not project.is_file():
            finish('blocked', f'missing {project}')
        execute('dotnet', 'pack', project, '-c', 'Release', f'-p:Version={version}', '-o', feed)
    # Do not resolve an old package with the same version or inherit the CLI library.
    os.environ.pop('LD_LIBRARY_PATH')
    os.environ['NUGET_PACKAGES'] = str(work / 'cache')
    # Keep the application separate from the package's generated .cs files.
    app = work / 'app'
    app.mkdir()
    for file in ('probe.csproj', 'NuGet.cs'):
        shutil.copy(here / file, app)
    execute('dotnet', 'add', app / 'probe.csproj', 'package', package, '-v', version, '-s', feed)
    text = execute('dotnet', 'run', '--no-restore', '--project', app / 'probe.csproj', '--',
                   models / 'small.mps', 'with' if extras else 'without', threads).stdout
    identity(text.strip().splitlines()[-1])
    check(('Running HiPO' if extras else 'Ipx: IPM') in text, 'package backend fallback')
    finish('pass', package + ' local feed, ' + text.strip().splitlines()[-1])


def main():
    lang = name.split('.')[0]
    if lang == 'release':
        release_check()
    if any(os_name in name.split('.') for os_name in ('windows', 'macos')) or name == 'package.homebrew':
        finish('blocked', 'requires a non-Linux runner')
    if name.startswith('cmake.linux.'):
        finish('pass', consumer(name.split('.')[-1]))
    if lang in ('consumer', 'smoke'):
        variant()
    if lang == 'nuget':
        nuget()
    if name == 'extra-unit-tests':
        finish('blocked', 'external unit sources and model dependencies need individual clearance')
    if static and (lang == 'cs' or name in ('fortran', 'highs-sys', 'highs-sys.linux', 'pkg-config')):
        finish('blocked', 'requires a shared installation')
    if lang in ('lp', 'mip') or name == 'no-extras':
        linked(prefix / 'bin/highs', lib)
        if name == 'no-extras':
            if solve('lp.hipo'):
                finish('blocked', 'requires a build without HiPO')
            solve('lp.ipx')
        else:
            if name == 'mip.hipo' and not solve('lp.hipo'):
                finish('unsupported', 'HiPO not available in this build')
            if not solve(name):
                finish('unsupported', 'HiPO not available in this build')
        finish('pass', CASES[name]['check'])
    if lang in ('c', 'cpp'):
        finish('pass', run_client(native(lang), name))
    if name in ('cmake.install', 'cmake.moved', 'cmake.build', 'cmake.fetch', 'cmake.subproject', 'pkg-config'):
        finish('pass', consumer(name.split('.')[-1]))
    if name == 'fortran':
        source = required('MT_HIGHS_SOURCE') / 'highs/interfaces/highs_fortran_api.f90'
        exe = work / 'consumer'
        execute('gfortran', source, here / 'consumer.f90', '-L', lib, '-lhighs', '-o', exe)
        linked(exe, lib)
        text = execute(exe, models / 'small.mps').stdout
        identity(text)
        check('Fortran optimum 65' in text, 'Fortran did not solve')
        finish('pass', 'Fortran optimum 65')
    if name in ('highs-sys', 'highs-sys.linux'):
        shutil.copytree(here / 'highs-sys', work / 'project')
        execute('cargo', 'build', '--manifest-path', work / 'project/Cargo.toml',
                '--target-dir', work / 'target', '-j', '3')
        exe = work / 'target/debug/consumer'
        linked(exe, lib)
        text = execute(exe, models / 'small.mps').stdout
        identity(text)
        check('optimum 65 revision=' in text, 'Rust consumer did not solve')
        finish('pass', text.strip().splitlines()[-1])
    if name in ('cvxpy', 'highspy-isolation', 'highspy-isolation.linux'):
        # Each wheel must resolve its own libraries. Injecting the C++ prefix
        # here makes OR-Tools load a different libhighs than the one it ships.
        os.environ.pop('LD_LIBRARY_PATH')
        orders = ['cvxpy'] if name == 'cvxpy' else ['ortools-first', 'highspy-first']
        for order in orders:
            text = execute(required('MT_HIGHSPY'), '-I', here / 'consumer.py', order).stdout
            identity(text.strip().splitlines()[-1])
        finish('pass', ', '.join(orders) + ' optimum 65')
    if lang == 'py':
        os.environ.pop('LD_LIBRARY_PATH')
        if 'MT_HIGHSPY' not in os.environ:
            finish('blocked', 'set MT_HIGHSPY to the target highspy Python interpreter')
        finish('pass', run_client([os.environ['MT_HIGHSPY'], '-I', here / 'client.py'], name))
    if lang == 'cs':
        directory = work.parent / 'dotnet'
        if not (directory / 'probe.dll').exists():
            if 'MT_HIGHS_SOURCE' not in os.environ:
                finish('blocked', 'set MT_HIGHS_SOURCE for the C# binding')
            shutil.copy(here / 'Program.cs', work)
            shutil.copy(Path(os.environ['MT_HIGHS_SOURCE']) / 'highs/interfaces/highs_csharp_api.cs', work)
            shutil.copy(here / 'probe.csproj', work)
            execute('dotnet', 'build', 'probe.csproj', '-c', 'Release', '-o', work / 'app')
            (work / 'app').rename(directory)
        finish('pass', run_client(['dotnet', directory / 'probe.dll'], name))
    finish('untested', CASES[name]['check'])


main()
