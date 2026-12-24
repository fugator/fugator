---
type: rule
id: EFFECT-01
title: "Was eine Wirkung ist"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "`send`, `emit` und `output` kennt das Modell ([[62-effects]], [[EFFECT-02]]); `Save` kennt es nicht (Kasten `library` in [[20-expressions]]). Ob ein Operator eine Wirkung enthält, leitet es nicht ab; seine Wirkungen legt der Tick dort ab, wo er aufgerufen wird ([[EFFECT-15]])"
---
# EFFECT-01 Was eine Wirkung ist

> Wirkungen sind `send`, `output`, `emit` und `Save`, dazu der Aufruf eines Operators, der eine davon enthält, und eines nativen Operators, an dem "sendet" angegeben ist.

Aus P3 ([[ADR-0041]]), als Satz N8. kern 1.3 nannte "Wirkungen: `send`, `output`, `Save` (E2, E6; die vollständige Liste gehört zu NG)."; `emit` kommt dazu ([[EFFECT-02]]). "sendet" ist eine abgeleitete Eigenschaft (kern 9.4): Für einen `defop` leitet der Compiler sie aus dem Körper ab, nativer Code gibt sie an; ein Wort dafür gibt es an einem `defnative` noch nicht, und ohne eines sendet er nichts ([[NATIVE-39]]). Was D3 (`run`) und K23 (`drive`) einführen, sagt bei seiner Entscheidung, ob es eine Wirkung ist; von den Schritten eines Ablaufs ist keiner eine, außer er enthält eine ([[ADR-0134]]); wie `Save` geschrieben wird und welchen Typ es hat, sagt NK.

`send`, `output` und `emit` vor dem letzten Ausdruck eines Körpers: Nach dem Satz sind alle drei Wirkungen. Dort stehen dürfen sie, weil sie den Typ `Unit` haben ([[LET-12]]): `send` nach der Karte zu F2, wie [[LET-12]] zeigt, `output`, weil K4 den Körper von 01-julia eine Folge nach [[LET-05]] nennt und dort ein `output` vor dem letzten Ausdruck steht, und `emit`, weil nach der Karte zu F4 `(defop warne [(text String)] -> Unit (emit (Warn text)))` gültig ist. Der Wert ist 2. `p` ist ein Ausgang von `main` ([[PORT-32]]). Das Modell kennt `fill`, `rgb` und `Warn` nicht (Kasten `library` in [[20-expressions]]) und hält am Ziel von `emit` an (Kästen `emit-hint` und `builtin-targets` in [[62-effects]]):

```fuga clean open=library size=2x1
(let [a 2]
  (send a -> p)
  (output main (fill (rel 1.0) (rgb 1.0 0.0 0.0)))
  (emit (Warn "x"))
  a)
```

Der Aufruf eines Operators, der `emit` enthält, ist selbst eine Wirkung. Vor dem letzten Ausdruck darf er stehen, weil `warne` den Typ `Unit` liefert; ein Aufruf, der etwas anderes liefert, ist dort ein Fehler, auch wenn er eine Wirkung ist (das letzte Beispiel von [[LET-12]]). Das Modell hält an `system` an:

```fuga clean open=builtin-targets
(defop warne [(text String)] -> Unit
  (emit (Warn text)))
(let [a 2]
  (warne "x")
  a)
```
