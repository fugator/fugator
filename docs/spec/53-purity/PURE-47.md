---
type: rule
id: PURE-47
title: "Eine erreichte Grenze ist ein Fehler ohne Wert"
status: proposed
source: "kern 3 Nr. 6 (Nachtrag vom 02.12.2026, NE)"
implementation: "noch keine: Die Grenze hat im Modell keine Zahl (Kasten `depth` in [[53-purity]]), und es kennt kein Scheitern (Kasten `failure` in [[50-fn]])"
---
# PURE-47 Eine erreichte Grenze ist ein Fehler ohne Wert

> Das ist ein Fehler; der Ausdruck hat in diesem Tick keinen Wert.

Der Nachtrag vom 02.12.2026 zu `kern.md` 3 Nr. 6 (NE); „das“ ist eine erreichte Grenze der Tiefe ([[PURE-46]]). Die Tiefe ist zur Laufzeit begrenzt; der Fehler entsteht beim Rechnen, und was den Wert braucht, hat in diesem Tick auch keinen, außer `catch` oder `try` fängt es ([[PURE-29]]).

`(tief 100000)` erreicht jede Grenze unter 100 000; der Ausdruck hat dann keinen Wert, und `(+ 1 …)` auch nicht. Das Modell hält beim fünften Aufruf an ([[PURE-30]]):

```fuga clean open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(+ 1 (tief 100000))
```
