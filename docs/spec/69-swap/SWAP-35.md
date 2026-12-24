---
type: rule
id: SWAP-35
title: "Was ein Moved sagt"
status: decided
decisions:
  - "[[ADR-0144]]"
---
# SWAP-35 Was ein Moved sagt

> `(Moved [alt] [neu])` steht auf oberster Ebene der neuen Fassung und ist ein Zuordnungshinweis: Was die Stelle `[alt]` in der alten Fassung nennt, ist das, was die Stelle `[neu]` in der neuen nennt.

Satz 1 ([[ADR-0144]]), nach N8 („`(Moved alt neu)` und `(Keep stelle)` sind Deklarationen und nennen eine einzelne Stelle“). Wer `t` in `takt` umbenennt, sagt dem Swap, welche Zelle `takt` ist, und sie zählt weiter, jetzt in Zehnern:

```fuga clean value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 10)] takt)
```

Ohne ihn verlöre der Swap die Zelle; er wird abgelehnt, und die alte Fassung läuft weiter ([[SWAP-01]]). Dass es die alte ist, zeigt der Schritt:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(let [takt (+ (prev takt 0) 10)] takt)
```

In der ersten Fassung eines Programms gibt es nichts zuzuordnen, und ein `Moved` sagt dort nichts:

```fuga clean value=1,2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)] takt)
```

Anders geschrieben ist es keines. Es hat zwei Stellen, jede ein Vektor, der mit einem Namen beginnt:

```fuga finding=E-FORM-03@1,E-FORM-03@2,E-FORM-03@3,E-FORM-03@4,E-FORM-03@5,E-FORM-03@6,E-FORM-03@7
(Moved [main t])
(Moved main.t main.takt)
(Moved [] [main takt])
(Moved [main t] [main 3])
(Moved [main (Sturm 1.5)] [main takt])
(Moved [main for-each (key true) n] [main n])
(Moved [main for-each (key) n] [main n])
1
```

```fuga finding=E-FORM-04@1
[1 (Moved [main t] [main takt])]
```

```fuga finding=E-FORM-04@2
(let [takt (+ (prev takt 0) 1)
      m (Moved [main t] [main takt])]
  takt)
```

## Modell

```python
@rule('SWAP-35')
def hint_not_written_as_one(facts):
    for node in facts.notes.get('moved', []):
        if len(node.path) > 1:
            yield Finding('E-FORM-04', node.line, 'ein Moved steht nur auf oberster Ebene')
        elif not well_written(node):
            yield Finding('E-FORM-03', node.line, 'Moved ist nicht als (Moved [stelle] [stelle]) geschrieben')
```
