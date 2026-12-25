---
type: rule
id: CUE-02
title: "Was eine Cue-Liste ist"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`cue_of` und `cues_of` in [[99-cues]]; wie ein Cue heißt, sagt `Cue.key`"
---
# CUE-02 Was eine Cue-Liste ist

> `(Cues l (Cue k "titel" angaben…) …)` erklärt die Cue-Liste `l`; ein Cue heißt nach seinem ersten Argument `k`, einer Zahl oder einem Namen.

Satz N2 ([[ADR-0170]]). Der Name eines Cues ist eine Zahl wie auf dem Regiezettel, auch `12.5` für einen, der später dazukam, oder ein Wort. Er zählt so, wie er dasteht: `1` und `1.0` sind zwei Cues. Einer aus einem Wort:

```fuga clean value=0.0,0.0,0.25,0.5,0.75,1.0,1.0
(Control w :default 0.0 :range [0 1])
(Cues M (Cue einlass :set {w 0.25}) (Cue 12.5 :set {w 0.5}) (Cue 1 :set {w 0.75}) (Cue 1.0 :set {w 1.0}))
(control w)
;; @ 2 (Go M :cue einlass)
;; @ 4 (Go M :cue 12.5)
;; @ 6 (Go M :cue 1)
;; @ 8 (Go M :cue 1.0)
```

Eine Angabe, die das Modell nicht kennt, hält es an, ebenso eine, die zweimal dasteht, und eine Aktion, die kein `Send` ist (W3 und P6 in [[ADR-0170]]):

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Cues M
  (Cue 1 :start [puls]) (Cue 2 :set {w 0.5} :set {w 0.25}) (Cue 3 :do [(Go M)]) (Cue "vier")
  (Cue 5 :set {w 0.5} :fade) (Cue 6 :set {w 0.5}))
```

```fuga clean open=library unfinished=2
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :recall _))
```

Eine Liste ist kein Ziel für `send` ([[PORT-15]]); ein `Go` kommt vom Pult:

```fuga finding=E-PORT-04@2
(Cues M (Cue 1))
(send 1 -> M)
```
