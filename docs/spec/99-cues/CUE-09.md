---
type: rule
id: CUE-09
title: "Kein Control dieses Namens"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-PORT-03
---
# CUE-09 Kein Control dieses Namens

> Steht in den geschweiften Klammern eines Presets oder hinter `:set` ein Name, der kein Control ist, meldet der Prüfer `E-PORT-03`.

Satz N9 zu P3 ([[ADR-0170]]). Wie an `(control c)` ([[PORT-18]]):

```fuga finding=E-PORT-03@4,E-PORT-03@5
(Control wobble :default 0.0 :range [0 1])
(Trigger neu)
(Presets Looks
  (Preset sturm {wobbel 0.8})
  (Preset ruhe  {wobble 0.0 neu 1.0}))
```

```fuga finding=E-PORT-03@2
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :set {h 0.5}))
```

Ein Control aus einem anderen Modul nennt, wer es mit `use` sieht:

```fuga clean value=0.0,0.0,0.5,0.5
(module haupt)
(use regler)
(Cues M (Cue 1 :set {w 0.5}))
(control w)
;; @ 2 (Go M)
;; ---
(module regler)
(Control w :default 0.0 :range [0 1])
```

```fuga finding=E-NAME-07@3
(module haupt)
(use mitte)
(Cues M (Cue 1 :set {w 0.5}))
;; ---
(module mitte)
(use regler)
;; ---
(module regler)
(Control w :default 0.0 :range [0 1])
```

## Modell

```python
@rule('CUE-09')
def no_such_control(facts):
    for c, value in pairs_in(facts.top):
        if not control_there(c.text, facts) and not from_elsewhere(c, facts):
            yield Finding('E-PORT-03', c.line, f'show hat kein Control {c.text}')
```
