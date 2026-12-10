---
type: rule
id: ENTER-03
title: "Oberste Ebene"
status: proposed
source: "kern 4.4 Nr. 4 (E7); neu eingespielter Code und `:resume` stehen als Kästen im Kapitel"
---
# ENTER-03 Oberste Ebene

> Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume`.

Der Satz geht in der Quelle weiter: "was ein Swap als Eintritt zählt, regelt E16 Regel 6". Das Modell kennt weder Swap noch `:resume` (Kästen `swap-entry` und `resume-entry` im Kapitel); in ihm ist `(entered?)` auf oberster Ebene nur im ersten Tick wahr.

```fuga clean value=true,false,false
(entered?)
```

```fuga clean value=1,2,2
(if (entered?) 1 2)
```

Der Wert lässt sich festhalten wie jeder andere:

```fuga clean value=false,true,false
(let [e (entered?)]
  (prev e false))
```

## Modell

Die oberste Ebene läuft in jedem Tick. Ihr Bit hält fest, dass sie schon lief; jedes `(entered?)`, das ausgewertet wird, schreibt es. Ein `(entered?)` auf oberster Ebene wird, wenn überhaupt, schon im ersten Tick ausgewertet: Außerhalb jedes Zweigs rechnet alles in jedem Tick außer einem Startwert, und den rechnet ein Leser außerhalb jedes Zweigs nur im ersten Tick, weil die Zelle danach einen Wert hält ([[PREV-01]]). Im Körper eines `reset-when`, das sie leeren könnte, und im Körper eines `every-when` hält das Modell vorher an.

```python
def top_level_runs(run):
    run.fresh[(TOP, ENTRY)] = True
```
