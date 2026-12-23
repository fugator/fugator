#!/bin/bash
# lost.sh BINARIES PROGRAMS: every way to lose the device, at many places; says what must not be: a panic that ends
# the program, a hang, other bits.
bins=$1 programs=$2
bad=0
for how in REMOVE_AT_SUBMIT REMOVE_AFTER_SUBMIT DROP_FROM REMOVE_AT_PIPELINE; do
  for n in 1 2 3 4 5 6 7 8; do
    out=$(env $how=$n timeout 60 "$bins/fugator-gpu" run probe/a.fuga --ticks 5 --size 3x1 --json 2> err.txt); code=$?
    echo "$how=$n exit $code $(echo "$out" | grep -o '"stops": "[^"]*"') | $(echo "$out" | tr -d '\r\n' | grep -o 'Int(\[[^]]*\])\|raster<[^>]*>' | tr '\n' ' ') | $(grep '^lost' err.txt | cut -c1-200)"
    [ $code -gt 2 ] && { bad=1; tail -5 err.txt; }
  done
done
for how in REMOVE_AT_SUBMIT REMOVE_AFTER_SUBMIT DROP_FROM REMOVE_AT_PIPELINE; do
  for n in 9 23 40 67 101 150 222 340 511 700; do
    out=$(env $how=$n timeout 120 "$bins/compare" "$programs" 2>&1); code=$?
    counted=$(echo "$out" | grep 'with other bits' | cut -c1-150)
    echo "$how=$n compare exit $code | $(echo "$out" | grep -o '[0-9]* stop only with the GPU: lost GPU') | $counted"
    [ $code -gt 1 ] && { bad=1; echo "$out" | tail -5; }
    echo "$counted" | grep -q ', 0 with other bits' || bad=1
  done
done
exit $bad
