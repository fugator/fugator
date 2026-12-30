exe=$1; v=$2; mkdir -p w
run() { p=$1; shift; echo "-- $p $v"
  "$exe" run "$@" --pictures w/$v-$p $p.fuga 2>&1 | grep -v '^device\|^tick\|^picture'
  for x in pl-$p-*.png; do n=${x#pl-$p-}; if [ -f "$x" ]; then cmp $x w/$v-$p/$n; fi; done; }
export FUGATOR_WAITS=1
case $v in split) export FUGATOR_SPLIT=1;; pass) export FUGATOR_PASS=1;; esac
for p in "e --size 64x64 --ticks 1" "h --size 53x6 --ticks 1" "f --size 64x64 --ticks 1" "k --size 64x64 --ticks 1" "g --size 320x200 --ticks 4"; do
  set -- $p; [ $v = late ] && export FUGATOR_LATE=w/late-$1; run $p; done
[ $v = late ] && python cmp.py late
true
