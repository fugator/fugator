---
type: rule
id: CUE-61
title: "Gewichte unter einem Namen"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: W-HINWEIS-36
---
# CUE-61 Gewichte unter einem Namen

> Ist das erste Argument eines `xfade` ohne `:time` ein Name, den ein `let` an ein Enum-Control bindet, das ein Cue mit `:fade` setzt, gibt der Prüfer am `xfade` den Hinweis `W-HINWEIS-36`.

Satz N61 zu P7 ([[ADR-0170]]). Dann springt das Bild beim `Go`, und niemand sieht am Text, warum ([[CUE-29]]):

```fuga finding=W-HINWEIS-36@4 value=0.0,0.0,1.0,1.0
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues M (Cue 1 :set {szene (Drop)} :fade 0.1))
(let [s (control szene) t s] (xfade t ((Drop) 1.0) (_ 0.0)))
;; @ 2 (Go M)
```

Ohne eine Blende an dem Control ist nichts verloren, und ein Name für etwas anderes ist keiner:

```fuga clean
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues M (Cue 1 :set {szene (Drop)}))
(let [s (control szene)] (xfade s ((Drop) 1.0) (_ 0.0)))
```

## Modell

```python
@rule('CUE-61')
def weights_lost(facts):
    for node, name in blended_by(facts, False):
        first = xfade_parts(node)[0]
        if is_name(first):
            yield Finding('W-HINWEIS-36', node.line, f'{first.text} ist der einfache Wert von {name}: Das Bild springt beim Go; schreib (xfade (control {name}) …)')
```
