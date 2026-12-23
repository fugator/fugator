---
type: rule
id: INCR-11
title: "Werte auf der GPU gelten als geändert"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
implementation: "`value_of` in [[INCR-10]]"
---
# INCR-11 Werte auf der GPU gelten als geändert

> Ein Wert auf der GPU und ein undurchsichtiger Wert aus nativem Code gelten als geändert, sobald sie neu gerechnet oder geliefert wurden.

Der sechste Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Das Modell vergleicht Raster nicht; es zählt jedes Raster, das neu gerechnet oder geliefert wurde, als geändert. Eine Zelle liefert ihren Wert in jedem Tick neu (P4); was ein Raster aus einer Zelle liest, läuft deshalb in jedem Tick, auch wenn das Raster bitweise dasselbe bleibt:

```fuga clean value=[2x1[0.5;0.5]|2x1[0.5;0.5]],[2x1[0.5;0.5]|2x1[0.5;0.5]] size=2x1
(let [b (prev b (generate (rel 1.0) (fn [p] 0.5)))]
  [b b])
```

```pycon
>>> report('''(let [b (prev b (generate (rel 1.0) (fn [p] 0.5)))]
...   [b b])''', ticks=2, size=(2, 1))
L L  [b b]
```

Auf der CPU stünde der Verbraucher, weil sein Eingang bitweise derselbe ist ([[INCR-10]]). Ein kleines Ergebnis auf der GPU, das ein Verbraucher mitrechnet, gilt nicht für sich als neu gerechnet ([[INCR-33]]). Einen Wert aus nativem Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]]).
