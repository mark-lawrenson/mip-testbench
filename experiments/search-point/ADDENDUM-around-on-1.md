# Addendum 1 to RULE-around-on.md

The coordinator (T-01a29a57) wrote this on 26 December 2026, before any run of the count, after thread T-01a2aa21-9b99 asked about two points. Everything else in the rule stands unchanged.

1. **Integrals.** HiGHS prints the primal-dual integral with two decimals, so a pair of 0.01 and 0.02 would score log 0.5. A pair where neither arm concluded therefore scores the log of (A's integral + 1) over (H's integral + 1). Like the 10 s added to times, this can only shrink a difference.
2. **Entry.** The detector counts work, and the screen counts clock time. A pair also enters the count if H's 15 s screen log shows a critical path of 10 counted seconds or more, even if H concluded within 10 s of clock time. Entry is decided from H's screen alone, before A runs. A and H take the same path until the detector fires, so this choice can't favour either arm.

Removed files, as 9b99 listed them before any run: none. No file of `pool26.txt` and none of the 19 files STR-14 has used is among the 40.
