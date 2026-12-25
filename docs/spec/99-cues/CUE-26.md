---
type: rule
id: CUE-26
title: "Was springt"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`way_between` in [[99-cues]] gibt für einen solchen Typ None, und `bring` in [[CUE-25]] setzt den Fader dann gleich"
---
# CUE-26 Was springt

> Hat der Typ eines Controls kein `Lerp` und ist er kein Enum, gilt dasselbe.

Satz N26 zu P1 ([[ADR-0170]]). Eine ganze Zahl, ein `Bool`, ein Text und ein Record ohne `Lerp` haben kein Dazwischen; sie gelten ab dem `Go`:

```fuga clean value=[1|0|0|0],[1|0|0|0],[5|1|1|0]
(defrecord Name (text String))
(Control n :default 1)
(Control an :default false)
(Control titel :default (Name :text "Ruhe"))
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {n 5 an true titel (Name :text "Sturm") w 1.0} :fade 0.05))
(let [t (control titel)]
  [(control n) (if (control an) 1 0) (if (= t.text "Sturm") 1 0) (round-int (control w))])
;; @ 2 (Go M)
```
