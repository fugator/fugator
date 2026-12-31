---
type: rule
id: FADE-33
title: "Geteilt wird nur, was `xfade` bekommt"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`timed` in [[FADE-29]]"
---
# FADE-33 Geteilt wird nur, was `xfade` bekommt

> Ein Eintrag mit dem Gewicht 0 fällt weg, und die übrigen, geteilt durch ihre Summe, sind die Gewichte, die `xfade` bekommt; gespeichert bleiben sie ungeteilt.

Die Antwort A auf Karte 3 ([[ADR-0070]], P5). Geteilt wird in der Folge der Fälle im Enum. `d` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 und 4 und `(C)` ab 5; mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]). Im fünften Tick sind gespeichert `(A)` 0.25, `(B)` 0.25 und `(C)` 0.25, und `xfade` bekommt je 0.3333333432674408; im sechsten ist nur `(C)` mit 0.5 gespeichert, und `xfade` bekommt 1:

```fuga clean value=1.0,1.0,1.25,1.5,2.3333332538604736,4.0,4.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((A) 1.0) ((B) 2.0) ((C) 4.0)))
```

So endet eine unterbrochene Blende, sobald die alten Gewichte 0 erreichen, früher als nach t Sekunden.

Über eine Zeit ohne Ende ist jeder Schritt 0. So bleibt das Gewicht von `(B)` 0, `(B)` fällt weg, und was in seinem Zweig scheitert, rechnet nicht:

```fuga clean value=1.0,1.0,1.0,1.0
(defenum E (A) (B))
(let [t (+ (prev t 0) 1)
      e (if (< t 3) (A) (B))]
  (xfade e :time (/ 1.0 0.0) ((A) 1.0) ((B) (raise "b"))))
```
