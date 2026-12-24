---
type: rule
id: INCR-31
title: "Hinweis in einer Funktion, die nativer Code je Element aufruft"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
---
# INCR-31 Hinweis in einer Funktion, die nativer Code je Element aufruft

> Steht etwas, das nicht klein ist, in einer Funktion, die nativer Code je Element aufruft, gibt `check` den Hinweis `W-KOSTEN-03`.

Neuer Wortlaut N4 nach `kern.md` 9.3 und `nf-abschluss.md` Abschnitt 5, Punkt 11, ohne neue Bedeutung ([[ADR-0085]]). Wenn nativer Code eine Funktion aufruft, bleibt in ihr nichts stehen ([[INCR-21]]); was darin nicht klein ist, läuft deshalb bei jedem Aufruf. Ob ein `defnative` eine Funktion je Element aufruft, sagt keine Angabe; das Modell hält an ihm an (Kasten `native-code` in [[89-native]]):

```fuga clean open=native-code
(defnative sortiere-nach [(xs (List Int)) (rang (Fn [Int] Int))] -> (List Int)
  :crate "fugator-test" :symbol "sortiere_nach")
(sortiere-nach [3 1 2] (fn [x] (fold 0 (range x) (fn [a i] (+ a i)))))
```
