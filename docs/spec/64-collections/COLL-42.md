---
type: rule
id: COLL-42
title: "iterate-until ohne :max ist ein Fehler"
status: decided
diagnostic: E-SCHLEIFE-01
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# COLL-42 `iterate-until` ohne `:max` ist ein Fehler

> Ein `iterate-until` ohne `:max` ist `E-SCHLEIFE-01` (F10).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ohne `:max` ist es `E-SCHLEIFE-01` (F10).“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der dritte Satz von Z11 ([[ADR-0052]]); „es“ ist `iterate-until` aus dem Satz davor ([[COLL-40]]), und kern 5.3 Nr. 1 sagt „`:max` ist Pflicht“:

```fuga finding=E-SCHLEIFE-01@1
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)))
```

```fuga clean value=4
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)) :max 10)
```

## Modell

```python
@rule('COLL-42')
def until_without_max(facts):
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'iterate-until' and ':max' not in call_parts(node)[1]:
            yield Finding('E-SCHLEIFE-01', node.line, 'iterate-until braucht :max')
```
