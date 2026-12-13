---
type: rule
id: PURE-07
title: "Abgeleitet wird am Text"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine eigene: Im `fn` meldet das Modell eine Zelle auch in einem Zweig, der nie läuft ([[FN-02]]); ob ein Operator Zustand hat, leitet es nicht ab (Kasten `derived` in [[52-defop]])"
---
# PURE-07 Abgeleitet wird am Text

> Abgeleitet wird am Text, auch in Zweigen, die nie laufen: `(let [f (fn [] (if false (zaehler) 0))] (f))` ist E-REIN-01.

Z6 ([[ADR-0042]]), mit `(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))`. Für den Prüfer hat [[ADR-0019]] dasselbe entschieden: Er meldet auch, was in einem toten Zweig steht. Ob ein Operator Zustand hat, hängt so nur am Text, nicht an den Werten eines Laufs.

Der Satz verlangt E-REIN-01 am Aufruf `(zaehler)` in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [f (fn [] (if false (zaehler) 0))]
  (f))
```

Steht die Zelle selbst im toten Zweig, meldet das Modell es schon:

```fuga finding=E-REIN-01@1
(let [f (fn [x] (if false (prev x 0) x))]
  (f 1))
```
