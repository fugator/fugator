---
type: rule
id: RASTER-34
title: "Kein Lifting für if und match"
status: decided
source: "E9 Regel 8"
decisions:
  - "[[ADR-0058]]"
implementation: "lifted_condition in [[GPU-30]]."
---
# RASTER-34 Kein Lifting für if und match

> Kein Lifting für `if` und `match`; pro Pixel wählt `select`.

Der Satz aus E9 Regel 8, wörtlich ([[ADR-0058]], Z1.29). `if` über ein Raster ist die Zeile `E-LIFT-01` von 9.2 ([[GPU-30]]); pro Texel wählt `select` ([[RASTER-35]]):

```pycon
>>> facts = gather(read('(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]\n  (if (< 2.5 a) a 0.0))'))
>>> [(f.code, f.line) for f in RULES['GPU-30'](facts)], typing(facts).found, facts.undetermined
([('E-LIFT-01', 2)], {}, ['raster-signatures: die Zweige des if in Zeile 2: ein Raster neben einem Wert, dessen Typ dazu der Prüfer nicht sieht'])
```

Das Modell meldet `E-LIFT-01` in Zeile 2. Ob das Raster `a` neben `0.0` in den Zweigen des `if` dazu ein Fehler ist ([[TYPE-04]]), sagen die Typen der Raster, die der Prüfer nicht kennt, und dort hält es an (Kasten `raster-signatures` in [[67-rasters]]); ein Beispiel der Sprache kann nicht beides zugleich erwarten, darum hier der Prüfer selbst mit der Regel aus [[GPU-30]].

```fuga clean value=2x2[0.0;0.0|3.0;4.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (select (< 2.5 a) a 0.0))
```

Über ein Raster ist auch `match` `E-LIFT-01` ([[GPU-30]]):

```fuga finding=E-LIFT-01@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (match a (x x)))
```
