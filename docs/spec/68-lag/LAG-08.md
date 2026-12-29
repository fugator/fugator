---
type: rule
id: LAG-08
title: "Im Bildtakt und im Sample-Takt"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`next_run` der `Clock` in [[60-islands]] mit `caught_up` aus [[LAG-03]]"
---
# LAG-08 Im Bildtakt und im Sample-Takt

> Von mehreren fälligen Ticks rechnet eine Island im Bildtakt nur den letzten, und eine Island im Sample-Takt von mehreren fälligen Blöcken nur den letzten, wenn sie kein `:max-catchup` hat.

Satz R8 ([[ADR-0181]]). „Bildtakt braucht nichts“ (E13), mit und ohne Bildschirm. `main` steht ab ihrem Tick 1 für eine Zehntelsekunde; danach sind 1 bis 7 fällig, und sie rechnet 7:

```fuga finding=W-KOSTEN-02@2 value=[0|1],[7|2],[8|3]
(let [n (+ (prev n 0) 1)]
  [(round-int (* 60.0 (seconds now))) n])
;; @ 2 :stands 0.1
```

Eine Island mit `:tick :display` ebenso ([[LAG-24]]). Die Sendezeit eines solchen Ticks bleibt der Beginn seines Rechnens ([[ISLAND-24]]).

Eine Island im Blocktakt gehört nicht dazu. Ihre Ticks liegen auf einem festen Raster ([[ISLAND-21]]), und sie holt nach wie eine auf ihm ([[LAG-02]]). Diese hat 120 Ticks in der Sekunde und steht ab dem ersten für eine Zwanzigstelsekunde; die Ticks 1 bis 7 rechnet sie danach alle:

```pycon
>>> island_values("""(defisland ohr :tick (block 4 :of 480) :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n) (round-int (* 120.0 (seconds now)))))
... ;; @ 1 :stands 0.05""", 'ohr', 9)
[0, 1, 2, 3, 4, 5, 6, 7, 8]
```

Die Ticks eines Blocks beginnen zusammen ([[ISLAND-22]]), also fällt ein Block ganz aus oder gar nicht, und als seine Zeit zählt die seines ersten Samples. Mit einer Zehntelsekunde Aufholen käme jeder Block eine Zehntelsekunde zu spät und fiele nach [[LAG-07]] weg: Die Island rechnete mit voller Last und schwiege. Hier hat ein Block vier Samples und dauert 0,04 Sekunden. Die Island steht ab dem Beginn des zweiten für 0,1 Sekunden; fällig sind danach der zweite, der dritte und der vierte:

```pycon
>>> text = """(defisland klang :tick 100 :block 4 {} :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n) (round-int (* 100.0 (seconds now)))))
... ;; @ 4 :stands 0.1"""
>>> island_values(text.format(''), 'klang', 12)
[0, 1, 2, 3, 12, 13, 14, 15, 16, 17, 18, 19]
>>> island_values(text.format(':max-catchup 0.06'), 'klang', 12)
[0, 1, 2, 3, 8, 9, 10, 11, 12, 13, 14, 15]
```
