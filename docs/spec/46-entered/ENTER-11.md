---
type: rule
id: ENTER-11
title: "Ein Startwert im langsameren Kontext"
status: proposed
decisions:
  - "[[ADR-0035]]"
implementation: "kein eigener Code. Was ENTER-08 festhält, merkt sich der Körper bei seinem Lauf (`note_run`), und ein `(entered?)` im Körper vergleicht damit (`held`), auch eines in einem Startwert; liegt ein Zweig dazwischen, liest es dessen Bit (ENTER-01, ENTER-10)"
---
# ENTER-11 Ein Startwert im langsameren Kontext

> Auch für `(entered?)` in einem Startwert im Körper eines `every-when` gilt ein Eintritt bis zum nächsten Lauf des Körpers.

Das war die Frage [[NR-20]], und [[ADR-0035]] hat sie so beantwortet. Ein Startwert rechnet nur, wenn die Zelle seines `prev` leer ist ([[PREV-01]]): beim ersten Mal und nach einem Reset. Ob er dann einen Eintritt sieht, hängt am Lauf des Körpers wie bei einem `(entered?)` direkt im Körper ([[ENTER-08]]), und nicht daran, wann der Startwert zuletzt rechnete.

In den Beispielen mit Reset zählt `n` die Läufe des Körpers ([[EVERY-04]]), und der Reset löst bei einem bestimmten Lauf aus. Läse seine Bedingung einen Namen von außerhalb des Körpers, etwa den Zähler der Ticks wie in den Programmen von [[ADR-0035]], gäbe `check` den Hinweis aus [[EVERY-15]].

Im Beispiel pausiert der Zweig im zweiten Tick und tritt im dritten wieder ein; der Körper läuft in jedem Tick, in dem der Zweig läuft. Im vierten Tick, beim dritten Lauf, leert ein Reset die Zelle von `e`, und der Startwert rechnet. Den Eintritt aus dem dritten Tick hat der Lauf im dritten gesehen, im vierten gilt er nicht mehr. Wäre der Startwert der Leser, ergäbe sich `true,false,true,true,true`:

```fuga clean value=true,false,true,false,false
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when true
        (let [n (+ (prev n 0) 1)]
          (reset-when (= n 3)
            (let [e (prev e (entered?))]
              e))))
      false))
```

Rechnet der Startwert im ersten Lauf nach dem Eintritt, sieht er ihn, auch wenn der Eintritt in einem Tick ohne Lauf geschah. Hier läuft der Körper im ersten und im vierten Tick. Im vierten, beim zweiten Lauf, leert der Reset die Zelle, und der Startwert sieht den Eintritt aus dem dritten Tick. Wer nur den Tick ansähe, in dem der Startwert rechnet, bekäme dort `false`:

```fuga clean value=true,false,true,true,true
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when (= t 4)
        (let [n (+ (prev n 0) 1)]
          (reset-when (= n 2)
            (let [e (prev e (entered?))]
              e))))
      false))
```

Ohne Reset rechnet ein Startwert nur beim ersten Lauf, und der sieht den Eintritt, mit dem der Kontext begann:

```fuga clean value=true,false,false
(every-when true
  (let [e false]
    (prev e (entered?))))
```

Stehen zwei `every-when` ineinander, ist der Leser der innere Körper, in dem der Startwert steht ([[ENTER-08]]). Im Beispiel läuft der äußere Körper in jedem Tick, in dem der Zweig läuft, der innere nur im ersten und im vierten. Den Eintritt aus dem dritten Tick hat der äußere Körper im dritten gesehen, der innere erst im vierten, und dort sieht ihn der Startwert. Wäre der äußere Körper der Leser, ergäbe sich `true,false,true,false,false`:

```fuga clean value=true,false,true,true,true
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when true
        (every-when (= t 4)
          (let [n (+ (prev n 0) 1)]
            (reset-when (= n 2)
              (let [e (prev e (entered?))]
                e)))))
      false))
```

Liegt zwischen dem Körper und dem Startwert ein Zweig, liest `(entered?)` dessen Bit ([[ENTER-02]]), und ein Eintritt ist einer in diesen Zweig. Ob der Zweig eintritt, misst sich am vorigen Lauf des Körpers ([[ENTER-10]]); einen Eintritt in ihn gibt es also nur in einem Lauf, und er gilt nur in diesem. Im Beispiel steht der Startwert im ersten Zweig eines `(if true …)`, in einem Körper, der wie im zweiten Beispiel im ersten und im vierten Tick läuft. Der Zweig ist bei jedem Lauf aktiv und tritt nur beim ersten ein; dass der äußere Zweig im dritten Tick wieder eintritt, sieht `(entered?)` hier nicht. Anders als im zweiten Beispiel ergibt der Startwert im vierten Tick deshalb `false`. Zählte das Bit des Zweigs Ticks statt Läufe, wie die andere Lesart von [[ENTER-10]], ergäbe sich dort `true`:

```fuga clean value=true,false,true,false,false
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when (= t 4)
        (let [n (+ (prev n 0) 1)]
          (if true
              (reset-when (= n 2)
                (let [e (prev e (entered?))]
                  e))
              false)))
      false))
```

Auch der Eintritt in einen solchen Zweig gilt nur in dem Lauf, in dem er geschieht. Hier läuft der Körper in jedem Tick, und der Zweig tritt beim ersten Lauf ein. Beim zweiten Lauf leert ein Reset im Zweig die Zelle von `e`, und der Startwert rechnet; der Eintritt gilt nicht mehr, und der Reset macht ihn nicht neu ([[ENTER-07]]). Gälte ein Eintritt bis zum Lauf nach dem, in dem er geschah, sähe der Startwert ihn im zweiten Tick, und es ergäbe sich `true,true,true,true`:

```fuga clean value=true,false,false,false
(every-when true
  (let [n (+ (prev n 0) 1)]
    (if true
        (reset-when (= n 2)
          (let [e (prev e (entered?))]
            e))
        false)))
```
