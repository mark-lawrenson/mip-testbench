# Addendum 3 to RULE-around-on.md: the carry-over check on the first 300 seconds

Thread T-01a2aa21-9b99 proposed this on 27 December 2026 and the coordinator (T-01a29a57) accepted it with four changes, before any outcome of the count was read. It replaces check 1 of addendum 2. Check 2, line 2 and the units on the final head, stays as it is.

**Why.** Check 1 asked for 3,000 nodes on each of the 40 count files. In older 8-thread logs `neos-4531126-vouga` and `graph40-20-1rand` have no node after 300 s. A side would take an estimated 12 to 24 hours, and a run killed after 2 hours counted as not met. The new check covers the stretch of the search that the count measures, and proves less than 3,000 equal nodes would.

**Runs.** The two sides are n17 (`a8ed82ae4`) and the final head with the hook, kernel on. Each side solves the 40 count files at seed 8811 with the option off (H) and on (A), 8 threads, zero gaps, 300 s and no node limit. Both sides run on the same kind of server; both are planned on c1. Every run sets `mip_min_logging_interval = 0`. By default HiGHS leaves out a progress row that comes within 5 s of the last one, so two runs of one binary print different rows. The option changes only what is printed.

**What is compared,** for each file and arm, between the two sides:

1. **Both conclude:** status, both bounds, nodes and LP iterations are identical.
2. **Both stop at the limit:**
   - The line with the presolve reductions and the rows, columns and nonzeros of the model after presolve are identical.
   - The rows of the search log, new solutions among them, are the same in the same order up to the end of the shorter log, in every column but the time. So a row that one log has and the other lacks, before the shorter log ends, is a difference.
   - Rows printed in the last second before the limit or later aren't compared, because the clock decides them.
   - At least one row with LP iterations above 0 is common to both. The row that every solve prints at its start doesn't count.
3. **One side concludes, or point 2 finds too little to compare:** both sides run again at 600 s and are compared in the same way. A difference already seen at 300 s is final and isn't run again.

**Met** if every file and arm is alike under point 1 or 2, at 300 s or at 600 s. One exception: a file that still has too little to compare at 600 s is named and doesn't decide. At most 3 of the 40 files may be named.

**Not met** in every other case: a difference, a crash or a killed run, a pair of which only one side concludes at 600 s, more than 3 named files, or a rerun that can't be read by Monday 28 December 01:15Z. The hook then goes in off by default, and nothing is run again on the count's files or seeds.

If a commit joins at the cut on Sunday 23:00Z, the final head's side runs again on the build that e2cb names then. n17's side stands.
