---
type: rule
id: PURE-49
title: "Was jeder Operator lesen darf"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "kein eigener Code: Von dem, was gelesen werden kann, kennt das Modell nur `(entered?)` ([[46-entered]]); die anderen Namen und Formen kennt es nicht (Kasten `library` in [[20-expressions]])"
---
# PURE-49 Was jeder Operator lesen darf

> Jeder Operator darf lesen: Zeit und Kontext (`now`; am Kontext des Aufrufs `tick-dt`, `tick-rate`, `(entered?)`, `random`, `new-id`; die Bezugsgröße der Island für `(rel k)`) und was in der Show einen Namen und einen Ausgang hat (Controls, Ports von Islands, die Ausgänge von Deklarationen; die Form dafür gehört NG, K22).

Der Satz nach der Überschrift „Lesen“ in `kern.md` 3 Nr. 8. Lesen macht nicht unrein ([[PURE-37]]); was ein Operator am Kontext des Aufrufs liest, liest er dort, wo er aufgerufen wird ([[DEFOP-17]]).

`frisch` liest `(entered?)` am Kontext des Aufrufs, hier in einem Zweig, der im zweiten Tick pausiert:

```fuga clean value=true,false,true,false
(defop frisch [] -> Bool (entered?))
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an (frisch) false))
```

`jetzt` liest `now`, und das ist erlaubt. Das Modell kennt `now` nicht:

```fuga clean open=library
(defop jetzt [] -> Float now)
(jetzt)
```

Ebenso die Bezugsgröße der Island über `(rel k)` ([[RASTER-18]]). Eine Größe als Ergebnis eines `defop` kennt das Modell nicht: Den Typ `Size` nennt kein Text, und an ihm hält es an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library size=2x1
(defop breite [] -> Size (rel 1.0))
(breite)
```

Ebenso ein Control: `hell` liest `helligkeit`. Das Modell kennt `Control` und `control` nicht:

```fuga clean open=library
(Control helligkeit :default 0.5 :range [0 1])
(defop hell [] -> Float (* 2.0 (control helligkeit)))
(hell)
```
