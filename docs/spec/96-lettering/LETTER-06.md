---
type: rule
id: LETTER-06
title: "Hinter :font steht keine Schrift"
status: decided
decisions:
  - "[[ADR-0161]]"
diagnostic: E-DATEI-03
---
# LETTER-06 Hinter :font steht keine Schrift

> Steht hinter `:font` nicht der Name einer Deklaration `Font`, meldet der Prüfer `E-DATEI-03`.

Satz N6 zu P1 ([[ADR-0161]]), wie bei `texture` und `audio` ([[FILE-76]]). Die Meldung nennt, was es gibt:

```fuga finding=E-DATEI-03@2 size=4x2
(Image logo :file "logo.png")
(text "a" :font logo)
```

```pycon
>>> facts = gather(read('(Font schrift :file "a.ttf")\n(Image logo :file "logo.png")\n(layout "a" :font logo)'))
>>> [f.text for f in no_font(facts)]
['hinter :font steht logo, keine Font; es gibt schrift']
>>> [f.text for f in no_font(gather(read('(layout "a" :font logo)')))]
['hinter :font steht logo, keine Font']
```

Ein Pfad, ein `if` und der Name eines Werts sind keine Deklaration; ein `Font` ist kein Wert:

```fuga finding=E-DATEI-03@1
(layout "a" :font "assets/Inter.ttf")
```

```fuga finding=E-DATEI-03@3
(Font a :file "a.ttf")
(Font b :file "b.ttf")
(layout "a" :font (if true a b))
```

```fuga finding=E-DATEI-03@2
(let [s "a"]
  (layout "a" :font s))
```

Mit dem Vorsatz eines Moduls geht es wie bei jeder Deklaration ([[MOD-21]]), fehlt das Modul, meldet es nur `E-MODUL-01` ([[MOD-52]]), und einen Namen, den nur ein anderes Modul erklärt, meldet auch hinter `:font` `E-NAME-07` ([[MOD-23]]):

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(module haupt)
(use technik :as t)
(layout "a" :font t/schrift :size 1.0)
;; ---
(module technik)
(Font schrift :file "a.ttf")
```

```fuga finding=E-MODUL-01@1
(use technik)
(layout "a" :font schrift)
```

```fuga finding=E-NAME-07@3
(module haupt)
(use technik :as t)
(layout "a" :font t/fett)
;; ---
(module technik)
(Font schrift :file "a.ttf")
```

```fuga finding=E-NAME-07@7
(module haupt)
(use technik :as t)
(Font schrift :file "a.ttf")
(t/titel)
;; ---
(module technik)
(defop titel [] -> Layout (layout "a" :font schrift))
```

An einer Deklaration, die der Prüfer nicht kennt, hält er an:

```fuga open=library
(Letters schrift :source "a.ttf")
(layout "a" :font schrift)
```

## Modell

```python
@rule('LETTER-06')
def no_font(facts):
    for node in facts.notes.get('fonts', []):
        written = call_parts(node)[1][':font']
        name = text_of(written)
        known = declaration_of(name, facts) is None or of_known_kind(name, facts)
        if kind_of(name, facts) != 'Font' and known and not is_blank(written) and not from_outside(node, name, facts):
            there = ', '.join(given_name(tree) for tree in fonts(facts))
            yield Finding('E-DATEI-03', node.line, f'hinter :font steht {name}, keine Font' + (f'; es gibt {there}' if there else ''))
```
