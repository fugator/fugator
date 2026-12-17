---
type: rule
id: FADE-40
title: "Übergänge im GPU-Körper"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "folgt aus [[GPU-17]] und den Regeln des GPU-Körpers in [[66-gpu]] und [[67-rasters]], angewandt auf das, wofür `xfade`, `every` und `retain` stehen"
---
# FADE-40 Übergänge im GPU-Körper

> `xfade` und `every` dürfen in einem GPU-Körper stehen, wo ihre Umschreibung stehen darf, und `retain`, wo ein Operator mit Zustand stehen darf.

Aus P14 ([[ADR-0070]]); den Satz verlangt die Karte 2 des Pakets Raster und GPU, deren Antwort weiter sagte: „Jede neue Form sagt in einem eigenen Satz, ob sie auf die GPU darf.“ ([[ADR-0058]]). Ohne `:time` steht ein `xfade` im Delegate von `generate` wie ein `if` ([[GPU-17]]):

```fuga clean value=2x1[0.25;0.75] size=2x1
(defenum Look (Hell) (Dunkel))
(let [l (Hell)]
  (generate (rel 1.0) (fn [p] (xfade l ((Hell) p.uv.x) ((Dunkel) 0.0)))))
```

Mit `:time` hat es Zustand, und der Delegate von `generate` rechnet je Texel ohne Zustand ([[GPU-31]]); ein `fn` hat keinen ([[FN-02]]):

```fuga finding=E-LIFT-02@3,E-REIN-01@3 size=2x1
(defenum Look (Hell) (Dunkel))
(let [l (Hell)]
  (generate (rel 1.0) (fn [p] (xfade l :time 1.0 ((Hell) p.uv.x) ((Dunkel) 0.0)))))
```
