---
type: rule
id: EACH-30
title: "prev im for-each über Events ist ein Fehler"
status: dropped
source: "befunde E3"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und dort hält das Modell an (Kasten `signatures` in [[20-expressions]])"
---
# EACH-30 `prev` im `for-each` über Events ist ein Fehler

> `prev` im `for-each` über `(Events T)` ist ein Fehler.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[EACH-31]] sagt dasselbe genauer, mit [[EACH-32]]. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der Satz aus E3 in `korpus/befunde.md`, wörtlich. kern 4.5 Nr. 4 sagt „Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).“; wo kern anders lautet als die Befunde, gilt deren Wortlaut, und Z15 macht ihn zur Regel ([[ADR-0052]]). Welcher Fehler es ist und was außer `prev` darunter fällt, sagen [[EACH-31]] und [[EACH-32]]. Ein Event lebt nur einen Tick; ein Zustand, der ihm folgen soll, hat nichts, woran er hängt. Das Modell hält am Port an, denn `stift` ist ein Gerät und keine Island des Programms (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [pen (port stift pen)]
  (for-each [e pen] (prev e 0)))
```
