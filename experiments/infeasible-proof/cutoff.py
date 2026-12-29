#!/usr/bin/env python3
"""Exploratory: infeasible models made of permitted corpus files, by a row that asks for a better objective than there is.

cutoff.py OUT BINARY LIMIT FILE...     FILE is a permitted .mps file that `mip-torture import` accepts

Solves each file with BINARY. If it is optimal, writes
  <name>-lp<k>.mps   objective better than the LP relaxation's by 10^-k of it: the root LP has no point
  <name>-ip<k>.mps   objective better than the optimum by 10^-k of it: often only the tree can prove that
  <name>-mid<p>.mps  objective at p% of the way from the LP bound to the optimum: the root LP has a point, the MIP has none
The optima are the solver's, not proven, so each model is only as infeasible as the gap is wide.
"""
import os, re, subprocess, sys, tempfile

POWERS = tuple(map(float, os.environ.get("POWERS", "2,4,5").split(",")))
IP = os.environ.get("IP", "1") == "1"
MID = tuple(int(p) for p in os.environ.get("MID", "").split(",") if p)
HARNESS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../target/release/mip-torture")


def solve(binary, path, limit, *options):
    with tempfile.NamedTemporaryFile("w", suffix=".opt") as file:
        file.write("threads = 1\nmip_rel_gap = 1e-9\nmip_abs_gap = 1e-9\n" + "".join(f"{o}\n" for o in options))
        file.flush()
        log = subprocess.run([binary, "--time_limit", str(limit), "--options_file", file.name, path], capture_output=True, text=True).stdout
    status = re.findall(r"(?:Status|Model status)\s*:?\s{1,}(\S.*)", log)
    value = re.findall(r"(?:Primal bound|Objective value)\s*:?\s+(\S+)", log)
    return (status or ["?"])[-1].strip(), float(value[-1]) if value else None


def with_row(lines, sense_max, offset, side):
    """The same model with the row `objective <= side` (or `>=` for a maximisation)."""
    objective = next(line.split()[1] for line in lines if line.split()[:1] == ["N"])
    out, section = [], None
    for line in lines:
        if line and not line[0].isspace():
            if section == "ROWS":
                out.append(f" {'G' if sense_max else 'L'} zcut")
            if section == "RHS":
                out.append(f" RHS zcut {side - offset!r}")
            section = line.split()[0]
        out.append(line)
        words = line.split()
        if section == "COLUMNS" and len(words) >= 3 and "'MARKER'" not in words:
            for name, value in zip(words[1::2], words[2::2]):
                if name == objective:
                    out.append(f" {words[0]} zcut {value}")
    return out


def main():
    out, binary, limit, files = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4:]
    os.makedirs(out, exist_ok=True)
    for path in files:
        name = os.path.basename(path).removesuffix(".mps")
        if not subprocess.run([HARNESS, "permitted"], input=name, capture_output=True, text=True).stdout.strip():
            sys.exit(f"{name} is not permitted")
        text = subprocess.run([HARNESS, "import", path], capture_output=True, text=True)
        if text.returncode:
            print(f"{name}: not imported")
            continue
        lines = text.stdout.splitlines()
        sense_max = any(line.split() == ["MAX"] for line in lines)
        objective = next(line.split()[1] for line in lines if line.split()[:1] == ["N"])
        rhs = [w for w in (line.split() for line in lines) if len(w) == 3 and w[0] == "RHS" and w[1] == objective]
        offset = -float(rhs[0][2]) if rhs else 0.0
        plain = f"{out}/.{name}.mps"
        relaxed = f"{out}/.{name}.lp.mps"
        open(plain, "w").write("\n".join(lines) + "\n")
        open(relaxed, "w").write("\n".join(line for line in lines if "'MARKER'" not in line) + "\n")
        found = {}
        for kind, source, powers in (("lp", relaxed, POWERS), ("ip", plain, (2, 4) if IP else ())):
            if kind == "ip" and not IP and not MID:
                continue
            status, value = solve(binary, source, limit)
            if status != "Optimal" or value is None:
                print(f"{name} {kind}: {status}")
                continue
            found[kind] = value
            for power in powers:
                room = max(1.0, abs(value)) * 10.0**-power
                side = value + room if sense_max else value - room
                open(f"{out}/{name}-{kind}{power:g}.mps", "w").write("\n".join(with_row(lines, sense_max, offset, side)) + "\n")
        for part in MID if len(found) == 2 else ():
            side = found["lp"] + part / 100 * (found["ip"] - found["lp"])
            open(f"{out}/{name}-mid{part}.mps", "w").write("\n".join(with_row(lines, sense_max, offset, side)) + "\n")
        os.unlink(plain), os.unlink(relaxed)


main()
