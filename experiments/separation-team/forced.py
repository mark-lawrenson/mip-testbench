"""forced.py TREE   makes the forced build out of the twin: every call of a separator gets a team, and helpers sleep and leave at random, with no variable to set. It never lands."""
import sys
from pathlib import Path
p = Path(sys.argv[1]) / "highs/mip/HighsRowTeam.cpp"; s = p.read_text()
for name, var in (("all", "TEAMALL"), ("chaos", "TEAMCHAOS")):
    a = f'bool HighsRowTeam::{name}() {{ static const bool c = std::getenv("{var}") != nullptr; return c; }}'
    assert s.count(a) == 1, a
    s = s.replace(a, f"bool HighsRowTeam::{name}() {{ return true; }}")
p.write_text(s); print("forced build made")
