---
type: rule
id: INCR-30
title: "Kein Hinweis im Körper eines every-when"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "keiner, wie [[INCR-28]]"
---
# INCR-30 Kein Hinweis im Körper eines every-when

> Im Körper eines `every-when` gibt `check` den Hinweis `W-KOSTEN-02` nicht.

Neuer Wortlaut N3, Karte F3b, Antwort A ([[ADR-0085]]). `every-when` ist das Mittel für Rechnungen, die nur ab und zu laufen sollen (`kern.md` 7 Nr. 20). Von Hand: In 18-klang, Zeile 87, gibt `(every 256 (rms-of verlauf))` keinen Hinweis, auch wenn `verlauf` die Rate „in jedem Tick“ hat. Das Modell hält an `now` an, auch im Körper eines `every-when`:

```fuga clean open=time-values
(every-when true (fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x now)))))
```
