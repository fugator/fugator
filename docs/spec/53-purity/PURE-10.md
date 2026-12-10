---
type: rule
id: PURE-10
title: "Über einen Aufruf steht der Befund am Aufruf"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell leitet nicht ab, ob ein Operator Zustand hat (Kasten `derived` in [[52-defop]]); direkt steht der Befund schon in der Zeile der Zelle ([[FN-02]], [[PREV-06]])"
---
# PURE-10 Über einen Aufruf steht der Befund am Aufruf

> Kommt der Zustand über einen Aufruf, steht der Befund am Aufruf und nennt den Weg, wie nf-abschluss 4 Punkt 8 es für eingeschränktes Lesen sagt: „Der Fehler steht am Aufruf und nennt den Weg.“

Der zweite Satz der Empfehlung zu P2 ([[ADR-0042]]). Direkt steht der Befund in der Zeile der Zelle ([[PURE-34]]). `nf-abschluss.md` Abschnitt 4 Punkt 8 gibt ein Beispiel für den Weg: „`a` ruft `kick` auf; `kick` liest Events von `(port ohr beat)`“. Der Satz nennt den Zustand. Für eine Wirkung und für Gelesenes sagt die Übersicht der kleinen Fragen dasselbe für die Zeile, mit ihrer Empfehlung zu P2: „wo die Zelle, die Wirkung oder das Gelesene entsteht, oder am Aufruf, der dorthin führt“. Dass der Fehler dann den Weg nennt, sagt `nf-abschluss.md` Abschnitt 4 Punkt 8 für Gelesenes.

Direkt steht E-REIN-01 in der Zeile der Zelle:

```fuga finding=E-REIN-01@2
(let [f (fn [x]
          (prev x 0))]
  (f 1))
```

Über einen Aufruf verlangt der Satz E-REIN-01 in Zeile 4 am Aufruf `(zaehler)`, nicht in Zeile 2 an der Zelle, und der Satz der Meldung nennt `zaehler` und die Zelle in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)]
    n))
(let [f (fn [] (zaehler))]
  (f))
```

Über zwei Aufrufe steht er am ersten, `(stufe)` in Zeile 3, und nennt `stufe`, `zaehler` und die Zelle. Das Modell hält an, auch weil ein `defop` einen anderen aufruft ([[NR-34]]):

```fuga open=derived
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop stufe [] -> Int (* 2 (zaehler)))
(let [f (fn [] (stufe))]
  (f))
```
