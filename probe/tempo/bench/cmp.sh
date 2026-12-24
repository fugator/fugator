#!/bin/bash
# cmp.sh NEW TICKS ARGS -- FILES: base and new in turn, the best of all rounds
new=$1; ticks=$2; shift 2
for i in 1 2 3; do /tmp/bench-base --ticks $ticks --warm 5 "$@" | sed 's/^/alt /'; $new --ticks $ticks --warm 5 "$@" | sed 's/^/neu /'; done | awk '/ min /{k=$2; m=$4; d=$6; if(!(($1,k) in b)||m<b[$1,k]) b[$1,k]=m; if(!(($1,k) in e)||d<e[$1,k]) e[$1,k]=d; n[k]=1} END{for(k in n) printf "%-24s min %8.3f -> %8.3f  (x%.2f)   median %8.3f -> %8.3f\n",k,b["alt",k],b["neu",k],b["alt",k]/b["neu",k],e["alt",k],e["neu",k]}' | sort
