---
type: rule
id: PURE-46
title: "Rekursion nur rein und auf der CPU"
status: decided
source: "kern 3 Nr. 6"
implementation: "[[PURE-27]] meldet Rekursion mit Zustand, [[PURE-30]] hält vor der Grenze der Tiefe an; `:gpu` kennt das Modell nicht (Kasten `options` in [[52-defop]])"
---
# PURE-46 Rekursion nur rein und auf der CPU

> Rekursion ist nur reinen Operatoren auf der CPU erlaubt; die Tiefe ist zur Laufzeit begrenzt, eine erreichte Grenze ist ein Fehlerstatus (N31.2, F19).

Der erste Satz von `kern.md` 3 Nr. 6. Was als rekursiv zählt, sagt [[PURE-25]], was ein rekursiver Operator darf, [[PURE-26]] und [[PURE-27]]. Der Nachtrag vom 02.12.2026 macht aus dem Fehlerstatus einen Fehler ohne Wert ([[PURE-47]]); wo die Grenze liegt, sagen [[PURE-29]] bis [[PURE-32]] und [[PURE-59]].

Rein ist Rekursion erlaubt:

```fuga clean value=8
(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

Mit Zustand ist sie E-REKURSION-01, hier an der Zelle in Zeile 2 ([[PURE-27]]). Weil `summe` an zwei Stellen aufgerufen wird, eine davon in einem Zweig, hält das Modell außerdem an (Kasten `instances` in [[52-defop]]); das Beispiel steht deshalb als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop summe [(n Int)] -> Int
...   (+ (prev n 0) (if (< n 1) 0 (summe (- n 1)))))
... (summe 2)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 2)]
```

Auf der GPU ist sie nicht erlaubt; welchen Code das hat, sagt der Satz nicht. Das Modell kennt `:gpu` nicht:

```fuga open=options
(defop hoch [(n Int)] -> Int :gpu (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

Die Tiefe ist zur Laufzeit begrenzt. Unter der Grenze rechnet das Modell; `(tief 3)` braucht vier Aufrufe im Kreis ([[PURE-30]]):

```fuga clean value=3
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 3)
```

Eine Rekursion ohne Ende erreicht die Grenze, und der Satz verlangt dort einen Fehler ([[PURE-47]]). So tief rechnet das Modell nicht, und es hält an (Kasten `depth` in [[53-purity]]):

```fuga clean open=depth
(defop f [(x Int)] -> Int (f x))
(f 1)
```
