---
type: rule
id: CUE-60
title: "Eine Blende, die niemand sieht"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: W-HINWEIS-35
---
# CUE-60 Eine Blende, die niemand sieht

> Setzt ein Cue mit `:fade` ein Enum-Control, das ein `xfade` mit `:time` blendet, gibt der Prüfer am Cue den Hinweis `W-HINWEIS-35`.

Satz N60 zu P7, aus W9 ([[ADR-0170]]): „Lint "Cue mit `:fade` setzt ein Enum, das mit eigener Zeit geblendet wird"“. Das Bild blendet dort in seiner Zeit, nicht in der des Cues ([[CUE-29]]):

```fuga finding=W-HINWEIS-35@6 value=0.0,0.3333333730697632,0.6666667461395264,1.0,1.0,1.0
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Cues M
  (Cue 1 :set {szene (Intro)})
  (Cue 2 :set {szene (Break)})
  (Cue 3 :set {szene (Drop)} :fade 0.1))
(xfade (control szene) :time 0.05 ((Drop) 1.0) (_ 0.0))
;; @ 0 (Go M :cue 3)
```

Auch über ein Preset und einen Namen. Eine Zahl neben ihm und ein `xfade` ohne `:time` sind kein Grund:

```fuga finding=W-HINWEIS-35@4
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Presets Looks (Preset drop {szene (Drop)}))
(Cues M (Cue 1 :recall drop :fade 0.1))
(let [s (control szene)] (xfade s :time 0.05 ((Drop) 1.0) (_ 0.0)))
```

```fuga clean
(defenum Szene (Intro) (Drop) (Break))
(Control szene :default (Intro))
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {w 1.0} :fade 0.1) (Cue 2 :set {szene (Drop)} :fade 0.1))
(xfade (control szene) ((Drop) (control w)) (_ (xfade (if (> (control w) 0.5) (Some 1) (None)) :time 0.05 ((None) 0.0) (_ 1.0))))
```

## Modell

```python
def blended_by(facts, timed):
    """(the xfade, its control) for each xfade with :time, or without, whose weights come from a control with an enum that a
    cue with :fade sets."""
    enums = enums_blended(facts)
    found = [(node, weighed_by(xfade_parts(node)[0], facts)) for node in facts.notes.get('xfades', []) if (':time' in xfade_parts(node)[1]) == timed]
    return [(node, name) for node, name in found if name in enums]


@rule('CUE-60')
def fade_unseen(facts):
    names = {name for node, name in blended_by(facts, True)}
    for cue in all_cues(facts.top):
        there = names & set_by(cue, facts.top).keys() if ':fade' in cue.said else ()
        if there:
            yield Finding('W-HINWEIS-35', cue.node.line, f'{min(there)} blendet ein xfade mit :time in seiner eigenen Zeit, nicht in der hinter :fade')
```
