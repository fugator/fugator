---
type: rule
id: PURE-17
title: ":pure wird am Körper geprüft"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "[[PURE-19]]: Der Prüfer fragt den Körper, durch die Aufrufe hindurch ([[PURE-10]]), nicht die Aufrufe des Operators"
---
# PURE-17 `:pure` wird am Körper geprüft

> Geprüft wird am Körper, durch Aufrufe hindurch, auch wenn niemand den Operator aufruft.

Der zweite Satz von Z10 ([[ADR-0042]]). `kern.md` 3 Nr. 2: „`:pure` und `:gpu` am `defop` sind freiwillige, geprüfte Zusagen“; der Fehler steht in der Definition ([[PURE-20]]), und über einen Aufruf gilt derselbe Code ([[PURE-08]]).

Niemand ruft `traege` auf, und trotzdem verlangt der Satz E-REIN-06 in Zeile 3. Das Modell meldet ihn; weil niemand `traege` aufruft, hält es außerdem an, denn den Körper rechnet es nie ([[DEFOP-02]], Kasten `signatures` in [[20-expressions]]). Ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop traege [(x Int)] -> Int
...   :pure
...   (let [y (+ (prev y 0) x)]
...     y))'''))
>>> [(f.code, f.line) for f in state_under_pure(facts)]
[('E-REIN-06', 3)]
```

Durch einen Aufruf: `p` sagt `:pure` zu und ruft `zaehler` auf, der Zustand hat. Der Satz verlangt E-REIN-06 am Aufruf `(zaehler)` in Zeile 2:

```pycon
>>> facts = gather(read('''(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (defop p [] -> Int :pure (zaehler))'''))
>>> [(f.code, f.line) for f in state_under_pure(facts)]
[('E-REIN-06', 2)]
```

Mit einem Aufruf, der nie läuft, hält das Modell nicht an, und der Befund steht wieder im Körper: E-REIN-06 in Zeile 3 an der Zelle, und in Zeile 6 am Aufruf `(zaehler)`:

```fuga finding=E-REIN-06@3,E-REIN-06@6
(defop traege [(x Int)] -> Int
  :pure
  (let [y (+ (prev y 0) x)]
    y))
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop p [] -> Int :pure (zaehler))
(if false (+ (traege 1) (p)) 0)
```
