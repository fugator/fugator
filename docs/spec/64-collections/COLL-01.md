---
type: rule
id: COLL-01
title: "Die Operatoren über Sammlungen gehören zur Bibliothek"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-01 Die Operatoren über Sammlungen gehören zur Bibliothek

> Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek und nehmen die Arten, die kern 5 und E11 ihnen nennen.

N24 ([[ADR-0052]], P11). Welche Arten das sind, zeigt die Tabelle unter P11 im Dokument des Pakets. `count` nimmt eine Liste, eine `Seq` oder einen Pool; über einen Pool zählt es die belegten Plätze ([[COLL-18]]). Hier ist der Pool an den Plätzen 0 und 2 belegt:

```fuga clean value=3
(count [7 7 7])
```

```fuga clean value=4
(count (range 4))
```

```fuga clean value=2
(count (filter (pool Int :capacity 4 :domain :cpu :init (fn [i] i))
               (fn [p] (= (mod p 2) 0))))
```

Ein Name hat eine Signatur (K1 Regel 4); dass ein Name über mehrere Arten geht, ist hier die Ausnahme, die P11 nennt. Die Signaturen selbst kennt das Modell nicht. Es weiß von jedem Operator nur, wie viele Argumente er nimmt und welche Angaben (die Tabelle `OPERATIONS` in [[64-collections]]). Weicht ein Aufruf davon ab, sagen die Typen, was gilt, und das Modell hält an (Kasten `signatures` in [[20-expressions]]). Mit zwei Zahlen nennt kern 5 `range` nicht:

```fuga clean open=signatures
(range 0 6)
```

Ebenso an einer Angabe, die der Operator nicht nimmt; so schreibt `26-schwarm` noch `:empty` an `mean` (Z13):

```fuga clean open=signatures
(count [1 2] :empty 0)
```

Und an einer Angabe ohne Wert oder zweimal:

```fuga clean open=signatures
(iterate 1 3 (fn [s i] (* s 2)) :max)
```

## Modell

```python
@rule('COLL-01')
def operation_signatures(facts):
    """Where a call does not fit the table, the types decide, and the model does not know them."""
    for node in facts.notes.get('operations', []):
        head = node.items[0].text
        count, words, delegates = OPERATIONS[head]
        args, options = call_parts(node)
        if count is not None and len(args) != count and not with_delegate(node):
            not_modelled('signatures', f'{head} in Zeile {node.line} mit {len(args)} Argumenten')
        for word in options:
            if word not in words:
                not_modelled('signatures', f'die Angabe {word} an {head} in Zeile {node.line}')
        if head == 'pool' and (':capacity' not in options
                               or (':overflow' in options and text_of(options[':overflow']) != ':ring')):
            not_modelled('signatures', f'pool in Zeile {node.line} ohne :capacity oder mit :overflow anders als :ring')
    return []
```
