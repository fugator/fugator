---
type: rule
id: PORT-52
title: "Keine Deklaration heißt main, show oder system"
status: proposed
diagnostic: E-NAME-05
decisions:
  - "[[ADR-0150]]"
---
# PORT-52 Keine Deklaration heißt main, show oder system

> Eine Deklaration heißt nicht `main`, `show` oder `system`, sonst meldet der Prüfer `E-NAME-05`; nur ein `Output` in einer `Venue` darf `main` heißen.

Satz N13 ([[ADR-0150]]), Karte zu [[NR-156]]. Für Islands sagt es [[ISLAND-15]]. Mit `(AudioOut main)` meinte `(output main 0.5)` den Ton oder das Bild; jedes Ziel heißt nur einmal. Der Prüfer liest `main` weiter als das Bild, und `0.5` ist keines:

```fuga finding=E-NAME-05@1,E-TYP-09@2
(AudioOut main)
(defisland gong :tick 48000 :block 256 (output main 0.5))
1
```

```fuga finding=E-NAME-05@1
(Control show :default 0.5)
(control show)
```

```fuga finding=E-NAME-05@1
(Trigger system)
(fired? system)
```

Mit einem anderen Namen geht dasselbe:

```fuga clean value=1
(AudioOut boxen)
(defisland gong :tick 48000 :block 256 (output boxen 0.5))
1
```

Auch in einer `Venue` gilt es. Nur ihr Bild-Ausgang darf `main` heißen, denn ihn meint der Name dort ([[DEVICE-72]]):

```fuga finding=E-NAME-05@1 open=library
(Venue Foyer (AudioOut main))
(ok? main)
```

```fuga finding=E-NAME-05@1
(Venue Foyer (Output show :display 1))
1
```

```fuga clean value=() effects=1x1[1.0]->main size=1x1
(Venue Foyer (Output main :display 1))
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

## Modell

```python
@rule('PORT-52')
def declared_like_built_in(facts):
    screens = [e for e in in_venues(facts.top) if e.items[0].text == 'Output']
    for t in declaring(facts.top) + screens:
        name = text_of(t.items[1])
        if name in ('show', 'system') or name == 'main' and t not in screens:
            yield Finding('E-NAME-05', t.line, f'eine Deklaration heißt nicht {name}')
```
