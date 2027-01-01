# measure.sh: runs each program with both allocators, in turns. Reads the programs beside it.
cd "$(dirname "$0")"
for turn in 1 2; do
  for p in b10 b40 n20 show-ines show-ole a2-bild-wellen; do for of in system mi; do ./own-$of gpu programs/$p.fuga 32x18 120; done; done
  for p in h1-atem c1-aufrufe-300 d1-controls-inseln show-jonas bindings-1000; do for of in system mi; do ./own-$of cpu programs/$p.fuga 32x18 300; done; done
done
