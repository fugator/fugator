---
type: rule
id: DRAW-04
title: "Eine Kurve weitergeben ist kein Lesen"
status: decided
decisions:
  - "[[ADR-0092]]"
implementation: "kein eigener Code: Kein Operator dieses Pakets rechnet aus einer Kurve; wer es täte, wie `length-of` oder `points`, gehört der Bibliothek, und dort hält das Modell an (Kasten `library` in [[20-expressions]]). Eine Bindung, ein Feld, eine Sammlung und ein Ergebnis rechnen nichts aus ihrem Wert. In einem GPU-Körper ist eine Kurve auch weitergegeben ein Fehler ([[GPU-24]], [[GPU-28]])."
---
# DRAW-04 Eine Kurve weitergeben ist kein Lesen

> Eine Geometrie weiterzugeben, in eine Bindung, ein Feld, eine Sammlung oder als Ergebnis, ist kein Lesen; lesen heißt, aus ihr etwas zu rechnen.

Satz N6, die Antwort A auf Karte K6 ([[ADR-0092]]): „Weitergeben ist kein Lesen“. Er sagt, was [[GPU-39]] mit Lesen meint. Der Delegate von `fold` legt die Kurve in eine Liste, ohne aus ihr etwas zu rechnen; das ist kein Fehler:

```fuga clean value=1
(count (fold (list (Curve Vec2)) [(curve [(vec2 0.0 0.0)])] (fn [acc k] (append acc [k]))))
```

Auch über eine Bindung im Delegate:

```fuga clean value=1
(count (fold (list (Curve Vec2)) [(curve [(vec2 0.0 0.0)])] (fn [acc k] (let [j k] (append acc [j])))))
```

Ebenso in ein Feld, wie SZ-16 in Zeile 46 einen `Stroke` baut, und als Ergebnis eines `fn`:

```fuga clean value=2
(defrecord Spur (k (Curve Vec2)) (n Int))
(let [f (fn [k] (Spur :k k :n 2))
      s (f (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)]))]
  s.n)
```

Aus einer Kurve etwas zu rechnen, etwa ihre Länge, ist Lesen; im Delegate ist es ein Fehler ([[GPU-39]]). Das Modell hält an `length-of`, das zur Bibliothek gehört:

```fuga clean open=library
(let [ks [(curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])]]
  (count (filter ks (fn [k] (< 1.0 (length-of k))))))
```
