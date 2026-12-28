---
type: rule
id: LAG-31
title: "Was `play` meldet"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "keiner: Wie lange ein Tick braucht, misst der Host"
---
# LAG-31 Was `play` meldet

> Lässt eine Island Ticks aus, meldet `play` es: welche Island, wie viele von wie vielen Ticks, wie lange einer braucht und wie viel Zeit er hat, und nach einem Swap, seit welchem.

Satz M1 ([[ADR-0181]]). 6.6 Punkt 3 will die Zeiten „je Island, Ausdruck und Pass“; die Meldung nennt den teuersten Ausdruck oder Pass:

```
main kommt nicht mit: 26 von 60 Bildern in der Sekunde, eines braucht 38 ms statt 16,7, seit Swap 4
  am längsten braucht raymarch in Zeile 31: 29 ms
klang: 12 von 188 Blöcken in der Sekunde verpasst
main kommt wieder mit
```
