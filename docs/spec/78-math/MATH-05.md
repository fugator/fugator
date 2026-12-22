---
type: rule
id: MATH-05
title: "Welche Operatoren sich als klein ausweisen"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "`not_small` in [[INCR-18]] nimmt jeden Namen, dessen Rechnung das Modell kennt, als klein"
---
# MATH-05 Welche Operatoren sich als klein ausweisen

> Die Operatoren dieses Teils außer `paper-grain` weisen sich als klein aus.

Satz N5 zu P1 ([[ADR-0107]]). Klein ist auf der CPU unter anderem eine Rechnung „ohne nativen Code, der sich nicht als klein ausweist“ ([[INCR-15]]); jeder dieser Operatoren rechnet feste Arbeit je Aufruf, auch `fbm` mit höchstens 12 Oktaven ([[MATH-39]]). `paper-grain` nimmt der Satz aus, weil es nicht auf der CPU rechnet: Auf der GPU ist „feste Arbeit je Texel“ klein ([[INCR-15]]), und die leistet es, auch wenn sie ein ganzes Raster füllt.

Ob im Körper eines `for-each` etwas je Element stehen bleibt, hängt daran ([[INCR-18]]): Ist der Körper klein, ändert `:key` nichts, und der Prüfer sagt es ([[COLL-56]]):

```fuga finding=W-HINWEIS-01@1 value=[0.25|-0.5]
(for-each [i [0 1] :key i] (noise2 (vec2 (+ (float i) 0.5) 0.5)))
```

```fuga finding=W-HINWEIS-01@1 value=[0.0|1.0]
(for-each [i [0 1] :key i] (smoothstep 0.0 1.0 (float i)))
```

Mit `paper-grain` im Körper ist es nicht anders: Feste Arbeit je Texel ist klein, `:key` ändert nichts. Dass dort je Element ein Raster entsteht, sagt `W-KOSTEN-01` ([[GPU-68]]):

```fuga finding=W-HINWEIS-01@3,W-KOSTEN-01@3 size=2x2
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (count (for-each [i [1 2] :key i] (paper-grain bild 0.5))))
```
