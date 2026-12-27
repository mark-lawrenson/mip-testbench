#!/usr/bin/python3
"""A stand-in solver that solves nothing: it answers "limit" at once."""
import sys
for line in sys.stdin:
    w = line.split()
    if len(w) >= 3: print("done", w[1], "status=limit", flush=True)
