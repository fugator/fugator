---
type: rule
id: SRC-09
title: "Ein Control ohne :default"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`control_value` in [[72-sources]] gibt nichts, solange `fader_of` ([[SRC-16]]) für ein Control ohne `:default` keinen Wert hat, und `show_sends` sendet dann nichts"
---
# SRC-09 Ein Control ohne `:default`

> Für ein Control ohne `:default` sendet `show` nichts, bis sein Fader einen Wert hat.

Aus P3 ([[ADR-0090]]), als Satz N9. Was der Leser vor der ersten Nachricht liest, sagt [[PORT-30]]: sein `:init`. Ohne `:init` am Leser bleibt es `E-PORT-02`.

Der Fader von `c` steht ab Tick 2 von `show` auf 0.5. `licht` liest ihn in Tick 3:

```pycon
>>> text = '''(Control c)
... (defisland licht :tick 120 (control c :init 0.25))
... ;; @ 2 c 0.5'''
>>> island_values(text, 'licht', 4)
[0.25, 0.25, 0.25, 0.5]
```

`main` liest dieselbe Nachricht in ihrem Tick 2 ([[ISLAND-03]]):

```fuga clean value=0.25,0.25,0.5
(Control c)
(control c :init 0.25)
;; @ 2 c 0.5
```

Ohne Drehbuch bekommt der Leser nichts:

```fuga clean value=0.25,0.25,0.25
(Control c)
(control c :init 0.25)
```
