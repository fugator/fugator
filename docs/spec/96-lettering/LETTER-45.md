---
type: rule
id: LETTER-45
title: "Eine Zeile ohne Text"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-45 Eine Zeile ohne Text

> Hat `s` keinen Wert, ist `(hud b s)` das Bild `b`.

Satz N45 zu P8 ([[ADR-0161]]), nach der Entscheidung vom 02.12.2026 (`ne-abschluss.md` 5.2b, Präzisierung 10). Ein Fehler in dieser Zeile hält das Bild nicht an. Mit drei Namen und dem fünften gibt es `b` ohne Zeile und ohne Feld:

```pycon
>>> picture('''(let [namen ["Anna" "Ben" "Cem"] bild (generate (rel 1.0) (fn [p] (rgb 1.0 1.0 1.0)))]
...   (hud bild (at! namen 5)))''', 2, 1)
'2x1[1.0;1.0]'
```

An einem Loch ist es dasselbe ([[HOLE-01]]):

```pycon
>>> picture('(hud (generate (rel 1.0) (fn [p] (rgb 1.0 1.0 1.0))) _)', 2, 1)
'2x1[1.0;1.0]'
```

Hat `b` keinen Wert, hat `hud` auch keinen ([[FAIL-02]]):

```fuga clean value=_ size=4x2
(hud (text (raise "weg")) "a")
```

Was an `hud` hängt, bleibt also nicht stehen, wenn nur `s` fehlt, und `check` gibt den Hinweis `W-HINWEIS-30` nur für `b` ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@4 size=1x1
(Venue saal (Output wand :display 1))
(let [namen ["Anna"]]
  (output wand (hud (text "a") (at! namen 1)))
  (output wand (hud (text (at! namen 1)) "a")))
```

## Modell

```python
def way_to_hud(node, k, facts):
    """What lacks behind the picture of a hud leads nowhere (way_on in 88-failure)."""
    return ([], [], []) if k == 2 and built_in(node, facts) == 'hud' else None


WAYS.append(way_to_hud)
```
