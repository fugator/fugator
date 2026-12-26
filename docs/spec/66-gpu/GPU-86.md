---
type: rule
id: GPU-86
title: "Hinter :scale gilt die Zahl aus dem Tick des Bildes"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`eval_readback` in [[GPU-53]] hält neben jedem Bild die Zahl seines Ticks."
---
# GPU-86 Hinter `:scale` gilt die Zahl aus dem Tick des Bildes

> Hinter `:scale` gilt die Zahl des Ticks, aus dem das Bild kommt.

Satz N1 ([[ADR-0150]]), Karte zu [[NR-202]]. Ein `readback` gibt ein Bild aus einem Tick davor ([[GPU-55]], [[GPU-57]]). Die Grafikkarte verkleinert es, bevor sie es schickt; wer dazwischen am Regler dreht, sieht die neue Zahl erst am nächsten Bild. Im ersten Tick ist `s` 0.5 und das Bild 2 × 1 groß, also kommt im zweiten eines aus 1 × 1 an, obwohl `s` dort 1.0 ist:

```pycon
>>> run_ticks(read("""(let [spaeter (prev da false)
...       da true
...       s (if spaeter 1.0 0.5)
...       a (generate (rel 1.0) (fn [p] 1.0))]
...   (readback a 0.0 :scale s))"""), 2, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 5 gibt ein Image aus 1x1[1.0]
```

Umgekehrt kommt das Bild noch ganz an, wenn `s` erst im zweiten Tick 0.5 ist:

```pycon
>>> run_ticks(read("""(let [spaeter (prev da false)
...       da true
...       s (if spaeter 0.5 1.0)
...       a (generate (rel 1.0) (fn [p] 1.0))]
...   (readback a 0.0 :scale s))"""), 2, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 5 gibt ein Image aus 2x1[1.0;1.0]
```

Mit `:delay 2` zählt die Zahl von vor zwei Ticks, hier die 1.0 aus dem ersten; im zweiten und dritten ist sie 0.5:

```pycon
>>> run_ticks(read("""(let [t (+ (prev t 0) 1)
...       s (if (< t 2) 1.0 0.5)
...       a (generate (rel 1.0) (fn [p] 1.0))]
...   (readback a 0.0 :scale s :delay 2))"""), 3, size=(2, 1))
Traceback (most recent call last):
    ...
NotModelled: library: readback in Zeile 4 gibt ein Image aus 2x1[1.0;1.0]
```
