# Downstream checks

Run from the testbench root after building the candidate. Use a clean source
checkout and a fresh output directory for each invocation. The default Linux
checks use Python 3.9+, `cc`, `c++`, `ldd`, the installed CLI, headers and
library, and the harness required by `toolchain/preflight.sh`.

```sh
sha=$(git -C "$CANDIDATE_SRC" rev-parse HEAD)
for n in 1 8; do
    ./ci integration --prefix "$(dirname "$MT_CANDIDATE")/install" \
        --revision "$sha" --threads "$n" --out "out/integration-$sha-$n" || exit $?
done
```

Run alongside the existing allowed unit and CTest checks. `./ci quick` tests
the adapter protocol only. Neither command schedules a release or changes a
benchmark. `--list` prints the contracts without running them. `--case ID`
can be repeated for diagnostics; a subset never certifies a tier.

Each run generates its own small models and checks their names before invoking
an adapter. No upstream fixture, corpus, extra unit archive or CTest list is
loaded. The ring LP has optimum 65. The odd-cycle MIP has root bound −15.5
and integer optimum −15. Check the first relaxation with the analytic centre
disabled: an unrelated IPX call would otherwise look like a root solve. A
build with both IPMs needs GDB, permission to trace a child and unstripped
symbols to identify the root backend. Callback submissions must return the
generated incumbent, including every coordinate, before the node limit.

## What the tiers cover

The [upstream workflows](https://github.com/ERGO-Code/highs-tests/tree/35f76b50ca3bc61845a22c7ae9af9d01270b4892/.github/workflows)
define the scope. No redistribution licence was apparent at that revision.
These are independently written checks with synthetic inputs. One job can
exercise several contracts, and a contract in [cases.py](cases.py) does not
mean there is a runnable implementation for every platform.

| Upstream workflow family | Contracts and limits |
| --- | --- |
| smoke, callbacks | `dev`: LP and root MIP backend selection, native and C interrupts, logging getters and incumbent submission. `periodic` adds HiPO, Python, C# and callback overhead. `release` checks supplied build variants, not a fresh build of every toolchain. |
| cmake-fetch, cmake-find, cmake-find-build, hipo-consumer | `periodic`: Linux CMake source, installed, relocated and build-tree consumers plus pkg-config. `release`: platform, BLAS and linkage cells. S/D denote static/shared extras then core. |
| interfaces, nuget-hipo | `periodic`: Fortran, highs-sys, CVXPY and both highspy/OR-Tools import orders. `release`: platform checks and local NuGet pack and consume, with and without Extras. Import isolation does not test building OR-Tools against HiGHS. |
| packagers, repositories, highsmex, ortools-bazel, ortools-cmake, wasm | `release`: inventory only for downstream recipes, MATLAB, OR-Tools source builds and WebAssembly. No automatic downloads of their test sets. |
| extra-unit-tests | Blocked pending source, licence and input clearance. Never substitute unfiltered CTest. |
| pre-release, release-checks | `release`: saved workflow results, version files and highspy option comparisons. No workflow dispatch or publishing. Review the required workflow list separately: a saved response only proves the runs it contains. |

`--tier periodic` and `--tier release` include earlier tiers. The C++ adapter
is Linux-only. Supply `MT_HIGHS_SOURCE` and `MT_HIGHS_BUILD` for the matching
source and CMake build, and `MT_HIGHSPY` for an interpreter with the target
wheel, OR-Tools and CVXPY. Use a shared install, CMake 3.21+, pkg-config,
gfortran, Cargo with libclang, and .NET 8. Source consumers rebuild HiGHS.
Cargo and .NET may restore dependencies. Python wheel checks clear the native
library path so the wheels resolve their own libraries.

Use `--quiet-host` only on an isolated timing host. Otherwise overhead checks
stay untested. This is a callback regression screen, not a speedup verdict.
HiPO and no-extras checks require different builds. Run matching cases on
each build and retain each result separately. A single Linux run cannot turn
the whole matrix green. Bundled BLAS needs `MT_OPENBLAS_SOURCE`, NuGet Extras
needs `MT_DOTNET_BUILD`, and release comparisons need `MT_RELEASE_BASE` (full
previous SHA), `MT_PREVIOUS_HIGHSPY` and `MT_INTEGRATION_CI` (complete saved
Actions runs JSON for this head). Differences require review in `comparison.txt`.

## Adapter and evidence

For Rust use `--target rust --adapter /absolute/path/to/adapter`. The runner
calls the executable with `ID WORKDIR`, setting `MT_INTEGRATION_MODELS`,
`MT_INTEGRATION_THREADS`, `MT_INTEGRATION_PREFIX` and `MT_INTEGRATION_REVISION`.
Pass the models directory and case ID to shared callback clients, in that
order. The adapter must check the target identity and assertion and print one
JSON object on stdout, for example:

```json
{"status":"pass","solver":"libhighs.so revision=335906cf3","evidence":"Interrupted after 1 callback"}
```

Keep diagnostics on stderr. `results.jsonl` records each result and
`summary.json` reports counts and elapsed seconds. Exit 0 requires a pass for
every applicable case. Only the other port's native cases are excluded and
counted separately as `off_target`. A failure, timeout or malformed response
returns 1. Missing prerequisites (`blocked`), unavailable capabilities
(`unsupported`) or omitted checks (`untested`) leave the run incomplete and
return 2 in the absence of failures. Do not count these as passes.
