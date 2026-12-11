---
type: rule
id: PORT-30
title: "Ein Control ohne :default"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-PORT-02
---
# PORT-30 Ein Control ohne :default

> Hat ein Control keinen `:default`, gilt vor der ersten Nachricht aus `show` dasselbe wie an einem Wert-Port.

Aus F6, Folge 2 ([[ADR-0056]]), als Satz N15: Ohne `:init` am Leser ist es `E-PORT-02` ([[PORT-07]]). Ob `:default` Pflicht ist, entscheidet NK. Was `show` für ein Control ohne `:default` sendet, solange das Pult nichts gibt, kennt das Modell nicht (Kasten `library`).

```fuga finding=E-PORT-02@2
(Control c)
(control c)
```

```fuga clean
(Control c)
(control c :init 0.5)
```

```pycon
>>> island_values('''(Control c)
... (control c :init 0.5)''', 'main', 3, faders={'c': {0: 0.3}})
[0.5, 0.3, 0.3]
```
