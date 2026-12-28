#!/bin/bash
# share.sh S K: worker K of share S of 4; goes on behind a program that hangs, at most three times
f=$RUNNER_TEMP/next-$1-$2; o=$RUNNER_TEMP/out-$1-$2.txt; date -u > $o
for i in 1 2 3 4; do timeout 100m python hunt/share.py . $1 $2 $f >> $o 2>&1; r=$?; echo "ended $r $(date -u)" >> $o; [ $r = 7 ] || break; done
