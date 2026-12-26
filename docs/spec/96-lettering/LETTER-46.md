---
type: rule
id: LETTER-46
title: "Die Namen liegen in text"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-46 Die Namen liegen in text

> `Font`, `Layout`, `layout`, `extent`, `draw-text`, `text` und `hud` liegen in `text`.

Satz N46 zu W4 ([[ADR-0161]]), im Modul, das [[TEXT-01]] dafür aufgehoben hat. Ein Name geht mit dem Vorsatz seines Moduls und ohne `use` ([[MOD-05]], [[MOD-21]]):

```pycon
>>> picture('(use text :as t)\n(t/text "a" :size 2.0)', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
>>> picture('(use text :as t)\n(t/hud (t/draw-text (t/layout "a" :size 2.0)) "")', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
```

```fuga clean value=1.0
(use text :as t)
(t/Font schrift :file "a.ttf")
(defop breite [(l t/Layout)] -> Float (let [e (t/extent l)] e.x))
(breite (t/layout "a" :font schrift :size 1.0))
```

```fuga finding=E-NAME-07@2 size=4x2
(use media :as m)
(m/text "a")
```

Nennt ein Programm etwas Eigenes so, meint der Name das Eigene:

```fuga clean value="a!"
(defop text [(s String)] -> String (str s "!"))
(text "a")
```

```fuga finding=E-TYP-09@3
(defrecord Layout (n Int))
(let [k (Layout :n 1)]
  (extent k))
```

## Modell

```python
LETTERING = ('Font', 'Layout', 'layout', 'extent', 'draw-text', 'text', 'hud')
LIBRARY_MODULES['text'].update(LETTERING)
LIBRARY_NAMES.extend(LETTERING)
```
