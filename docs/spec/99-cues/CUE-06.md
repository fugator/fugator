---
type: rule
id: CUE-06
title: "Zweimal dasselbe Preset"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-01
---
# CUE-06 Zweimal dasselbe Preset

> Haben zwei Presets eines Programms denselben Namen, meldet der Prüfer am zweiten `E-CUE-01`.

Satz N6 zu P3 ([[ADR-0170]]). Auch in zwei Deklarationen `Presets`, denn `:recall` nennt nur das Preset:

```fuga finding=E-CUE-01@3
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset sturm {w 0.8}) (Preset ruhe {w 0.0}))
(Presets Mehr (Preset sturm {w 0.5}))
```

Ein Operator oder ein Fall, der so heißt, stört nicht:

```fuga clean value=0.0,0.0,0.5,0.5
(defenum Wetter (Sturm))
(defop sturm [] -> Float 1.0)
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset sturm {w (* 0.5 (sturm))}))
(Cues M (Cue 1 :recall sturm))
(control w)
;; @ 2 (Go M)
```

## Modell

```python
def named_presets(trees):
    """(the Preset, its name) of a program, also of one that is written otherwise (FIND-12)."""
    return [(p, p.items[1].text) for tree in lists_of(trees, 'Presets') for p in lists_of(tree.items[2:], 'Preset')]


@rule('CUE-06')
def preset_twice(facts):
    for p in later_ones(named_presets(facts.top)):
        yield Finding('E-CUE-01', p.line, f'es gibt schon ein Preset {p.items[1].text}')
```
