---
type: rule
id: GPU-76
title: "Die Folge, in der der Text rechnet"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, misst die Engine an ihrer eigenen Referenz auf der CPU."
---
# GPU-76 Die Folge, in der der Text rechnet

> Für die Argumente eines Vergleichs zählt die Abweichung jedes Schritts in der Folge, in der der Text rechnet; was ein Treiber umordnet oder zusammenfasst, zählt nicht dazu.

Satz N23 ([[ADR-0129]]), ohne Karte, aus der Antwort auf der Karte zu [[NR-100]] genau an der Grenze. [[AN-03]] lässt einer Rechnung mit `Float` auch umgeordnete und zusammengefasste Schritte. Für das, was in einen Vergleich geht, gilt das nicht: Ein umgeordneter Schritt kann beliebig weit neben dem des Textes liegen, und dann kippte der Vergleich nicht nur an der Grenze. Hier nimmt der Text 10 Milliarden weg und gibt sie wieder dazu; dazwischen verschwindet die 0.1, und in der Folge des Textes kommt nie wieder 0.1 heraus. Ein Treiber, der (x − b) + b zu x kürzt, gäbe 1, und das darf keine GPU:

```fuga clean value=gpu[0]
(let [b  10000000000.0
      ps (pool Float :capacity 1 :init (fn [i] 0.1))]
  (count (filter ps (fn [x] (= (+ (- x b) b) x)))))
```

Dass Treiber so kürzen, ist gemessen: Mesa 25.2.8 (llvmpipe) macht aus (a − b) + b ein a, der Übersetzer für Direct3D auf Windows aus (a / b) · b ebenso (22.12.2026, PR 399). Die Engine muss es an solchen Stellen verhindern.
