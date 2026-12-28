"""Shared contracts. IDs describe assertions, not the name of a CI job."""

TIERS = ('dev', 'periodic', 'release')
CASES = {}


def add(tier, name, check, target=None):
    if name in CASES:
        raise ValueError(name)
    CASES[name] = dict(tier=tier, check=check, target=target)


for kind, solvers, model, optimum in [('lp', 'simplex ipx pdlp hipo', 'small', 65),
                                      ('mip', 'simplex ipx hipo', 'root', -15)]:
    for solver in solvers.split():
        tol = '1e-4' if solver == 'pdlp' else '1e-6'
        add('periodic' if solver == 'hipo' else 'dev', f'{kind}.{solver}',
            f'{model}.mps presolve off: Optimal, {optimum} within {tol} relative; '
            f'verify {solver} actually solved the {kind} relaxation, no silent fallback')

callbacks = {
    'simplex-interrupt': 'small.mps: interrupt from a live simplex callback, require Interrupted',
    'mip-interrupt': 'split.mps: interrupt from a live MIP callback, require Interrupted',
    'logging-callback': 'small.mps: getNumCol inside nonempty log callback returns 65; Optimal 65',
    'mip-user-solution': 'split.mps: submit split.sol in MIP callback, verify incumbent vector and objective',
    'mip-user-solution-sparse': 'split.mps: submit split.sol by index in chunks, same incumbent check',
    'handle-user-interrupt': 'small.mps: enable user interrupt, request cancel during solve, require Interrupted',
    'cancellation-token': 'small.mps: run with cancelled token, require warning and Interrupted',
    'simplex-overhead': 'quiet only: transport.mps, simplex presolve off, same threads; Optimal 12000 '
                        'both runs, >0 calls, solve seconds with counting callback / without <=1.5',
}
for lang in ('c', 'cpp', 'rust', 'py', 'cs'):
    names = ['simplex-interrupt', 'simplex-overhead']
    if lang != 'cs':
        names.extend(['logging-callback', 'mip-user-solution'])
    if lang == 'c':
        names.extend(['mip-interrupt', 'mip-user-solution-sparse'])
    if lang == 'py':
        names.append('handle-user-interrupt')
    if lang == 'cs':
        names.append('cancellation-token')
    for name in names:
        tier = 'periodic' if lang in ('py', 'cs') or name == 'simplex-overhead' else 'dev'
        add(tier, f'{lang}.{name}', callbacks[name] + '; presolve off; objective tolerance 1e-6 absolute',
            lang if lang in ('cpp', 'rust') else None)

for name, check in {
    'fortran': 'build Fortran binding and solve small through it; Optimal 65',
    'highs-sys': 'build Rust consumer against target instead of bundled library; solve small to 65',
    'cvxpy': 'CVXPY HIGHS backend using target highspy; solve small to 65',
    'highspy-isolation': 'import OR-Tools and highspy in both orders, check version, module contents and solves',
    'cmake.install': 'find_package from target install; solve small to 65',
    'cmake.moved': 'same from relocated prefix with no reference to original',
    'cmake.build': 'find_package from build tree; solve small to 65',
    'cmake.fetch': 'FetchContent from local target source; solve small to 65',
    'cmake.subproject': 'add_subdirectory of local target; solve small to 65',
    'pkg-config': 'resolve highs.pc outside default path and solve small to 65',
    'no-extras': 'without HiPO reject solver=hipo and solve small with IPX to 65',
}.items():
    add('periodic', name, check)

# Release matrix at ERGO-Code/highs-tests 35f76b50. Keep platform jobs distinct
# from a local consumer check. A source build is not a package test.
for os in ('linux', 'macos', 'windows'):
    for mode in ('fetch', 'install', 'build'):
        add('release', f'cmake.{os}.{mode}', f'consume via {mode} on {os}, verify linked target and solve')
    for client in ('highs-sys', 'highspy-isolation', 'nuget', 'highsmex'):
        add('release', f'{client}.{os}', {
            'highs-sys': CASES['highs-sys']['check'],
            'highspy-isolation': CASES['highspy-isolation']['check'],
            'nuget': 'pack locally and consume Highs.Native in an empty .NET project',
            'highsmex': 'static HiPO MATLAB interface: solve feasible model and verify infeasible IIS',
        }[client])
    for arch in ('x64', 'arm64'):
        for mode in ('with', 'without'):
            add('release', f'nuget.{os}.{arch}.{mode}', 'local package with Extras: require HiPO solve and log'
                if mode == 'with' else 'core package: reject HiPO, confirm IPX solves')
    for variant in {'linux': 'default hipo debug static warnings bazel musl',
                    'macos': 'default hipo debug fortran x86_64 bazel',
                    'windows': 'default hipo hipo-shared hipo-vcpkg-clang'}[os].split():
        add('release', f'smoke.{os}.{variant}', 'build variant and run applicable LP and MIP backend probes; '
            'reuse permitted unit/CTest records, never run unfiltered CTest')

for variant in ('core', 'hipo'):
    add('release', f'cmake.windows.mingw.{variant}', 'MinGW installed package consumer and solve')

for os, variants in {
    'linux': 'system:SS,SD,DS,DD bundled:SS,DS,DD generic:SS blas-libraries:SS none:DS,DD',
    'macos': 'system:SS,DS,DD',
    'windows': 'system:SS,DS bundled:SS,DS,DD bundled-msvc:SS,DS',
}.items():
    for item in variants.split():
        provider, links = item.split(':')
        for link in links.split(','):
            add('release', f'consumer.{os}.{provider}.{link}',
                'pkg-config without HiPO; solve with IPX' if provider == 'none' else
                'HiPO confirmed from install, moved, build and subproject; Linux system also pkg-config; '
                'link code = extras then core, S static, D shared')

for recipe in ('vcpkg.linux.core vcpkg.linux.extras vcpkg.windows.core vcpkg.windows.extras '
               'vcpkg.windows.static conda.linux conda.windows conda.macos-arm64 conda.highspy-linux '
               'homebrew conan.17 conan.20 nix.highs nix.highspy nix.qpsolvers nix.cvxpy nix.sleqp '
               'nix.casadi nix.or-tools').split():
    add('release', 'package.' + recipe, 'build downstream recipe with target substituted; verify package '
        'linkage and downstream checks on reviewed inputs only')

for name, check in {
    'extra-unit-tests': 'review optional external test sources and inputs; run only additional eligible cases',
    'ortools.cmake.linux': 'build OR-Tools against target via CMake; solve through interface',
    'ortools.cmake.windows': 'build OR-Tools against target via CMake; solve through interface',
    'ortools.bazel': 'build OR-Tools against target via Bazel; solve through interface',
    'wasm.highs-sys': 'build Rust bindings with local target for wasm32-unknown-emscripten',
    'wasm.highs-js': 'build JS with local target; test API and packed distribution',
    'release.ci': 'verify all required CI runs on exact commit completed successfully',
    'release.version': 'compare version declarations and HConfig templates to prior release, review differences',
    'release.options': 'compare highspy option names, types and defaults with prior release, review differences',
}.items():
    add('release', name, check)
