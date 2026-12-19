---
type: rule
id: INCR-04
title: "Ein Fehler existiert nur, wo jemand den Wert braucht"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 13"
implementation: "kein eigener Code: Was niemand braucht, rechnet das Modell nicht ([[INCR-01]], [[IF-02]]); was der Prüfer findet, meldet er trotzdem ([[IF-03]])"
---
# INCR-04 Ein Fehler existiert nur, wo jemand den Wert braucht

> Ein Fehler in etwas, das in diesem Tick niemand braucht, existiert in diesem Tick nicht.

Der vierte Satz von kern 7 Nr. 13, wörtlich ([[ADR-0085]]). Er spricht vom Rechnen; was der Prüfer findet, meldet er auch dort, wo niemand den Wert braucht ([[IF-03]], [[ADR-0019]]). Das Modell kennt kein Scheitern (Kasten `failure` in [[50-fn]]); an einem Wert, der nicht endlich ist, hält es an. In den Ticks 1 und 2 braucht niemand `x`, dessen Wert dort nicht endlich wäre; in Tick 3 und 4 braucht `main` ihn, und dort ist er endlich:

```fuga clean value=0.0,0.0,3.4028234663852886e+38,3.4028234663852886e+38
(let [n (+ (prev n 0) 1)
      x (* 340282346638528859811704183484516925440.0 (if (< n 3) 2.0 1.0))]
  (if (< n 3) 0.0 x))
```

Von Hand, mit einem Operator der Bibliothek, der scheitert: Scheitert `(teuer)` in `(let [n (+ (prev n 0) 1) x (teuer)] (if (< n 3) 0 x))`, gibt es in den Ticks 1 und 2 keine Meldung, und der Wert ist 0; in Tick 3 fehlt der Wert von `main`, und der Fehler wird gemeldet (`nf-abschluss.md`, „Durchgespielt“). Das Modell hält dort am Kasten `library`:

```fuga clean open=library
(let [n (+ (prev n 0) 1)
      x (teuer)]
  (if (< n 3) 0 x))
```
