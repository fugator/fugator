---
type: rule
id: FADE-38
title: "Derselbe Operator in zwei Zweigen"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "der Kasten `instances` in [[52-defop]]"
---
# FADE-38 Derselbe Operator in zwei Zweigen

> Steht derselbe Operator mit Zustand in zwei Zweigen, sind es zwei Instanzen; das Modell hält dort weiter am Kasten `instances` ([[DEFOP-04]]).

Z6 ([[ADR-0070]]), aus kern 4.5 Nr. 5: „Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt (S5, W01).“

```fuga clean open=instances
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 5) (B) (A)))]
  (xfade s ((A) (zaehler)) ((B) (zaehler))))
```
