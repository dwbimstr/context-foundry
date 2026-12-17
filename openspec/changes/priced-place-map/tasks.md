# Tasks

Nothing here starts without the owner's go and a signed preregistration.

## 1. Does a map predict where work lands?

Pass and kill lines (missing-principle study, restated in the novelty study's first-week table), fixed before any run:

- Pass: the map arm is at least 15 points above the bare arm on top-5 recall of the places a held-out commit touches, saves at least 25% of requests, and its cost per task is below plain tools with cache reads priced.
- Kill: the map arm is within 5 points of the bare arm, or saves less than 10% of requests.

- [ ] 1.1 The owner signs the preregistration, or changes it.
- [ ] 1.2 Write the scoring script and commit it before the run. Fix the 2,000 commits and the 200 held out by commit id.
- [ ] 1.3 Build the map from the 1,800 commits by co-change count only. Record its bytes.
- [ ] 1.4 Score the three arms. Price each with cache reads at list prices.
- [ ] 1.5 Receipt in `docs/validation.md` with per-commit rows. Report and stop.

## 2. Serve the map

Built only if group 1 passes.

- [ ] 2.1 Failing test: the map's bytes are identical across two launches of one store.
- [ ] 2.2 The command that writes it and the launch option that serves it.
- [ ] 2.3 One paired run on the ten frozen tasks, `check.py` unchanged.

## 3. Receipt

- [ ] 3.1 `scripts/gates.sh` once, receipt in `docs/validation.md`. Review is in-session self-review.
