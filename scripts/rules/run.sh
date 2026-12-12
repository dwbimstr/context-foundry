#!/bin/bash
# The run of the rules-check-themselves test (see check.py). Cargo is called
# from here, never from Python.
#
#   run.sh RUN baseline OUT            every check once on the unchanged checkout
#   run.sh RUN links|nolinks OUT       all 20 changes against RUN/store-MODE
#
# Results go to OUT (outside Git). One change at a time; the checkout is
# restored and reindexed after each.
set -u
RUN=$1; MODE=$2; OUT=$3
HERE=$(cd "$(dirname "$0")" && pwd)
CHECK="python3 -B $HERE/check.py"
export CARGO_TARGET_DIR=$RUN/target CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$OUT"

# one_check RULE_ID FOLDER -> prints passed|failed|error; the output is kept in FOLDER
one_check() {
  local rule=$1 folder=$2 info kind bin name log result
  info=$($CHECK checkinfo "$rule"); kind=$(printf '%s' "$info" | cut -f1)
  if [ "$kind" = test ]; then
    bin=$(printf '%s' "$info" | cut -f2); name=$(printf '%s' "$info" | cut -f3)
    log=$folder/test-$bin-$name.log
    if [ ! -f "$log" ]; then
      (cd "$RUN/checkout" && cargo test --locked --offline --test "$bin" "$name" -- --exact) > "$log" 2>&1
    fi
    if grep -q '^test result: ok. 1 passed' "$log"; then result=passed
    elif grep -q '^test result: FAILED' "$log"; then result=failed
    else result=error; fi
  else
    log=$folder/pattern-$rule.log
    if $CHECK pattern "$RUN" "$rule" > "$log" 2>&1; then result=passed; else result=failed; fi
  fi
  printf '%s\t%s\n' "$result" "$(shasum -a 256 "$log" | cut -d' ' -f1)"
}

if [ "$MODE" = baseline ]; then
  mkdir -p "$OUT/baseline"; : > "$OUT/baseline/checks.tsv"
  for rule in $(python3 -B -c "import json;print(' '.join(r['id'] for r in json.load(open('$HERE/rules.json'))['rules'] if r['check']))"); do
    printf '%s\tbaseline\t%s\n' "$rule" "$(one_check "$rule" "$OUT/baseline")" >> "$OUT/baseline/checks.tsv"
  done
  cat "$OUT/baseline/checks.tsv"
  exit 0
fi

STORE=$RUN/store-$MODE
$CHECK lookups "$RUN" "$STORE" "$OUT" || exit 1
for id in B01 B02 B03 B04 B05 B06 B07 B08 B09 B10 N01 N02 N03 N04 N05 N06 N07 N08 N09 N10; do
  $CHECK begin "$RUN" "$STORE" "$OUT" "$id" || { echo "begin failed: $id"; exit 1; }
  : > "$OUT/$id/checks.tsv"
  while IFS=$'\t' read -r rule role; do
    # Without links nothing selects a check, so the not-named control is left to the linked run.
    if [ "$MODE" = nolinks ] && [ "$role" = target ]; then continue; fi
    printf '%s\t%s\t%s\n' "$rule" "$role" "$(one_check "$rule" "$OUT/$id")" >> "$OUT/$id/checks.tsv"
  done < "$OUT/$id/plan.tsv"
  $CHECK end "$RUN" "$STORE" "$OUT" "$id" "$MODE" || { echo "end failed: $id"; exit 1; }
  echo "done $id: $(tr '\n' ';' < "$OUT/$id/checks.tsv")"
done
$CHECK verdict "$OUT"
