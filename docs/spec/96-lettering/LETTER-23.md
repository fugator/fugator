---
type: rule
id: LETTER-23
title: "Ziffern gleicher Breite"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`advance` in [[LETTER-24]]: In der Probeschrift ist mit `:natural` die 1 halb so breit, sonst jede Ziffer gleich breit"
---
# LETTER-23 Ziffern gleicher Breite

> Mit `:digits :fixed` nimmt `layout` die Ziffern gleicher Breite, wenn die Schrift solche hat, mit `:digits :natural` die, die sie sonst hat; ohne Angabe gilt `:fixed`.

Satz N23 zu P5 ([[ADR-0161]]). Eine Uhr in der Mitte ruckelt so nicht. In der Probeschrift ist mit `:natural` die 1 halb so breit:

```fuga clean value=Satz[1.0|1@-1.0/-0.5|2@0.0/-0.5]
(layout "12" :size 1.0)
```

```fuga clean value=Satz[1.0|1@-0.75/-0.5|2@-0.25/-0.5]
(layout "12" :size 1.0 :digits :natural)
```

```fuga clean value=Satz[1.0|1@-1.0/-0.5|2@0.0/-0.5]
(layout "12" :size 1.0 :digits :fixed)
```

```pycon
>>> first_value('(extent (layout "11" :size 1.0))'), first_value('(extent (layout "11" :size 1.0 :digits :natural))')
('(2.0 1.0)', '(1.0 1.0)')
```
