---
type: rule
id: PURE-52
title: "Lesen ist ein Eingang am Ort des Aufrufs"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "kein eigener Code: `(entered?)` außerhalb eines eigenen Zweigs ist keine Zelle ([[DEFOP-19]]), und jeder Aufruf liest an seiner Stelle ([[DEFOP-17]]); Ports kennt das Modell nicht (Kasten `ports` in [[60-islands]])"
---
# PURE-52 Lesen ist ein Eingang am Ort des Aufrufs

> Lesen ist ein Eingang am Ort des Aufrufs, kein Zustand und keine Wirkung, und verbraucht nichts: Zwei Aufrufer lesen denselben Port und sehen dasselbe, jeder mit eigenem Zustand (P.9).

Aus `kern.md` 3 Nr. 8. Ein Operator liest dort, wo er aufgerufen wird ([[DEFOP-17]]); ein `fn` dagegen dort, wo er steht ([[FN-04]]). Weil Lesen kein Zustand ist, darf ein `fn` einen Operator aufrufen, der nur liest ([[PURE-05]]).

Zwei Zähler lesen über `frisch` dasselbe Bit und sehen dasselbe, jeder mit eigenem Zustand: Im ersten Tick lesen beide true und zählen 10, danach je 1, zusammen 20, 22, 24. Verbrauchte das Lesen etwas, sähe der zweite im ersten Tick false, und es ergäbe 11:

```fuga clean value=20,22,24
(defop frisch [] -> Bool (entered?))
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) (if (frisch) 10 1))] n))
(+ (zaehler) (zaehler))
```
