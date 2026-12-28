# Drawn MIPs with tiny coefficients and a planted optimum

`gen.py COUNT SEED TAG...` draws a point and multipliers first, in decimals. The sides and the costs follow from them, so the optimum of every model is known exactly. Models have coefficients of 1e-8 to 1e-16, columns without bounds, and values up to 1e10. `PRES=on` turns presolve on. A tag names a build at `~/w/fresh/highs-TAG`, and `U` is the released 1.16.1. Wrong models are kept in `feas/` next to the script.

- `false-ray-11-2628.mps`: `4576b70e1` called it "infeasible or unbounded" (PRE-65). The optimum is 347.065.
- `false-ray-13-911.mps`: `ed9be6525` and 1.16.1 call it "infeasible or unbounded" with presolve. The optimum is -166919.16.
- `small-pivot.mps`: ends "Unknown" without presolve on `4576b70e1`, because the refinement of the multipliers stops too early (LP-113). The optimum is 0.
- `lost/`: five models that `c999e5c54` ends "Unknown" with the right point (PRE-65, LP-112). The numbers are the seed and the index of the model.
