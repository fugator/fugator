---
type: rule
id: RASTER-78
title: "Hinter :resize steht im Text, wie umgerechnet wird"
status: proposed
diagnostic: E-GROESSE-03
decisions:
  - "[[ADR-0129]]"
---
# RASTER-78 Hinter `:resize` steht im Text, wie umgerechnet wird

> Zeigt der Text nicht, dass hinter `:resize` `:nearest` oder `:reset` steht, ist es `E-GROESSE-03`.

Satz N13 ([[ADR-0129]]), Karte zu [[NR-106]]. Was der Text zeigt, liest der Prüfer wie in [[RASTER-73]]: das Keyword selbst, durch einen Namen, den ein `let` bindet, und in jedem Zweig eines `if` oder `match`. Was ein Aufruf gibt, zeigt er nicht, auch wenn im Lauf `:nearest` herauskäme. Ein Loch hinter `:resize` ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]). Hier zeigt der Text es nicht:

```fuga finding=E-GROESSE-03@2 size=2x1
(let [art (fn [k] k)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (art :nearest))]
  s)
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [art :nearest
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

Ebenso wenig zeigt er, was ein Parameter bringt:

```fuga finding=E-GROESSE-03@2 size=2x1
(defop spur [(k Keyword)] -> Float
  (let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize k)] 1.0))
(spur :nearest)
```

Wer im Lauf zwischen beiden wählen will, schreibt ein `if`, dessen Zweige sie zeigen; ein Zweig, der es nicht zeigt, genügt für den Befund:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c :nearest :reset))]
  s)
```

```fuga finding=E-GROESSE-03@3 size=2x1
(let [art (fn [k] k)
      c (< 1 0)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if c :nearest (art :reset)))]
  s)
```

## Modell

```python
def resizes_unwritten(trees):
    """The prev behind whose :resize the text shows a hole, also through a name: they are unfinished (HOLE-05)."""
    facts = facts_of(trees)
    return dict.fromkeys((UNWRITTEN, node.path) for node in facts.notes.get('resizes', []) if any(is_blank(v) for v in values_shown(node.items[4], facts)))


TYPED.append(resizes_unwritten)
IN_TEXT['prev'] = {':resize': 'ein Wort'}


@rule('RASTER-78')
def resize_not_shown(facts):
    for node in facts.notes.get('resizes', []):
        shown = values_shown(node.items[4], facts)
        if None in shown and not not_resizes(shown):      # another value the text shows RASTER-73 reports
            yield Finding('E-GROESSE-03', node.items[4].line, 'der Text zeigt nicht, dass hinter :resize :nearest oder :reset steht')
```
