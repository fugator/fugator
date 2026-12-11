---
type: rule
id: PURE-11
title: "Delegates eingebauter Operatoren bekommen die Codes des fn"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt `draw`, `filter`, `fold` und `iterate` nicht (Kasten `library` in [[20-expressions]]); für den Ort steht der Kasten `pure-places` in [[53-purity]]"
---
# PURE-11 Delegates eingebauter Operatoren bekommen die Codes des `fn`

> Slots von `draw` und die Delegates von `filter`, `fold` und `iterate`: die Codes des `fn`, wie 9.1 sagt.

Der erste Satz im sechsten Punkt der Liste zu P1 ([[ADR-0042]]). `kern.md` 9.1 nennt für jeden Delegate „kein eigener Zustand, kein `send`“ mit E-REIN-01 und E-REIN-02, und 5.3 Nr. 1: „Der Delegate ist rein“. Für `(entered?)` in einem eigenen Zweig eines Delegates erwartet F50 der Probe noch E-REIN-04; [[ADR-0032]] hat für den `fn` E-REIN-01 entschieden, und dieser Satz gibt dem Delegate von `fold` dieselben Codes.

Im Delegate von `fold` verlangt der Satz E-REIN-01 in Zeile 2. Das Modell kennt `fold` nicht:

```fuga open=library
(let [xs (list 1 2 3)]
  (fold 0 xs (fn [acc x] (+ acc (prev x 0)))))
```

F50 aus der Probe ohne seine Kopfzeilen; der Satz verlangt E-REIN-01 in Zeile 2:

```fuga open=library
(let [xs (list 1.0 2.0)
      s  (fold 0.0 xs (fn [acc x] (if (> x 1.5) (if (entered?) (+ acc 10.0) (+ acc x)) acc)))]
  (output main (fill (rel 1.0) s)))
```
