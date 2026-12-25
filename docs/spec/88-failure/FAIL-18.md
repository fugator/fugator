---
type: rule
id: FAIL-18
title: "Was im Text steht"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`failed(…)` mit diesem Text, wo das Modell den Operator rechnet; das Loch in `value_at`, die Tiefe in [[PURE-59]], die Größe in [[RASTER-24]], das Mischen in [[DRAW-96]]"
---
# FAIL-18 Was im Text steht

> Scheitert ein Operator der Bibliothek mit `!`, ist `text` sein Name; an einem Loch ist es `"_"`, an der Grenze der Tiefe `"depth"`, an zwei Rastern verschiedener Größe `"size"`, an einer Art zu mischen, die es nicht gibt, `"blend"`.

Satz S7b zu P7 ([[ADR-0125]]). Der letzte Teil ist im Bau dazugekommen, weil [[DRAW-96]] inzwischen `draw` scheitern lässt; dort steht das Beispiel dazu. Ein Programm kann den Text anzeigen, also muss er überall derselbe sein:

```fuga clean value="at!"
(match (catch (at! [1 2] 5)) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value="last!"
(match (catch (last! (list Int))) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value="_" unfinished=1
(match (catch (+ 1 _)) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value="depth"
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(match (catch (tief 1000)) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value="size" size=4x2
(let [k 0.25]
  (match (catch (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0))))
    ((Ok v) "ok")
    ((Err f) f.text)))
```
