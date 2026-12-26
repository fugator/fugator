---
type: rule
id: CUE-01
title: "Was ein Preset ist"
status: decided
decisions:
  - "[[ADR-0170]]"
implementation: "`preset_of` und `presets_in` in [[99-cues]] lesen die Deklaration; was ein Cue daraus nimmt, rechnet `set_by` in [[CUE-19]]"
---
# CUE-01 Was ein Preset ist

> `(Presets name (Preset p {c v …}) …)` erklärt Presets; ein Preset `p` hat für jedes genannte Control `c` den Wert `v`.

Satz N1 ([[ADR-0170]]). Ein Preset ist ein Look: Werte für einige Controls. Für sich tut es nichts; ein Cue ruft es ab ([[CUE-19]]):

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.800000011920929|0.10000000149011612],[0.800000011920929|0.10000000149011612]
(Control w :default 0.0 :range [0 1])
(Control h :default 0.0 :range [0 1])
(Presets Looks
  (Preset ruhe  {w 0.25})
  (Preset sturm {w 0.8 h 0.1}))
(Cues M (Cue 1 :recall sturm))
[(control w) (control h)]
;; @ 2 (Go M)
```

Was anders dasteht, kennt das Modell nicht, auch dasselbe Control zweimal; die Einträge daneben liest es:

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Presets Looks
  (Preset a {w}) (Preset b {w 0.1 w 0.2}) (Preset c w 0.5) (Preset d [w 0.5]) (Preset e {w 0.5}))
(Cues M (Cue 1 :recall e))
```

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset a {w}) (Preset b {w 0.5}))
```

```fuga open=library
(Control w :default 0.0 :range [0 1])
(Presets)
(do (Presets Looks (Preset a {w 0.5})) 1)
```
