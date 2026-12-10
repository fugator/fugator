---
type: rule
id: ENTER-11
title: "Ein Startwert im langsameren Kontext"
status: proposed
decisions:
  - "[[ADR-0035]]"
implementation: "kein eigener Code. Was ENTER-08 festhält, merkt sich der Körper bei seinem Lauf (`note_run`), und jedes `(entered?)` im Körper vergleicht damit (`held`), auch eines in einem Startwert"
---
# ENTER-11 Ein Startwert im langsameren Kontext

> Auch für `(entered?)` in einem Startwert im Körper eines `every-when` gilt ein Eintritt bis zum nächsten Lauf des Körpers.

Das war die Frage [[NR-20]], und [[ADR-0035]] hat sie so beantwortet. Ein Startwert rechnet nur, wenn die Zelle seines `prev` leer ist ([[PREV-01]]): beim ersten Mal und nach einem Reset. Ob er dann einen Eintritt sieht, hängt am Lauf des Körpers wie bei jedem `(entered?)` im Körper ([[ENTER-08]]), und nicht daran, wann der Startwert zuletzt rechnete.

Im Beispiel pausiert der Zweig im zweiten Tick und tritt im dritten wieder ein; der Körper läuft in jedem Tick, in dem der Zweig läuft. Im vierten Tick leert ein Reset die Zelle von `e`, und der Startwert rechnet. Den Eintritt aus dem dritten Tick hat der Lauf im dritten gesehen, im vierten gilt er nicht mehr. Wäre der Startwert der Leser, ergäbe sich `true,false,true,true,true`:

```fuga clean value=true,false,true,false,false
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when true
        (reset-when (= t 4)
          (let [e (prev e (entered?))]
            e)))
      false))
```

Rechnet der Startwert im ersten Lauf nach dem Eintritt, sieht er ihn, auch wenn der Eintritt in einem Tick ohne Lauf geschah. Hier läuft der Körper im ersten und im vierten Tick. Im vierten leert der Reset die Zelle, und der Startwert sieht den Eintritt aus dem dritten Tick. Wer nur den Tick ansähe, in dem der Startwert rechnet, bekäme dort `false`:

```fuga clean value=true,false,true,true,true
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when (= t 4)
        (reset-when (= t 4)
          (let [e (prev e (entered?))]
            e)))
      false))
```

Ohne Reset rechnet ein Startwert nur beim ersten Lauf, und der sieht den Eintritt, mit dem der Kontext begann:

```fuga clean value=true,false,false
(every-when true
  (let [e false]
    (prev e (entered?))))
```
