---
type: rule
id: CUE-07
title: "Kein Preset dieses Namens"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-CUE-02
---
# CUE-07 Kein Preset dieses Namens

> Nennt `:recall` kein Preset, meldet der Prüfer `E-CUE-02`.

Satz N7 zu P3 ([[ADR-0170]]). Verschrieben, und ein Preset, das selbst nicht stimmt, meldet nur sich:

```fuga finding=E-CUE-02@4 open=library
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset sturm {w 0.8}) (Preset ruhe w 0.5))
(Cues M
  (Cue 1 :recall strum)
  (Cue 2 :recall ruhe))
```

Das Preset darf in einer anderen Deklaration stehen und nach dem Cue kommen:

```fuga clean
(Control w :default 0.0 :range [0 1])
(Cues M (Cue 1 :recall sturm))
(Presets Looks (Preset sturm {w 0.8}))
```

## Modell

```python
@rule('CUE-07')
def no_such_preset(facts):
    there = {name for p, name in named_presets(facts.top)}
    for cue in all_cues(facts.top):
        name = cue.said.get(':recall')
        if name is not None and name.text not in there and not from_elsewhere(name, facts):
            yield Finding('E-CUE-02', name.line, f'es gibt kein Preset {name.text}')
```
