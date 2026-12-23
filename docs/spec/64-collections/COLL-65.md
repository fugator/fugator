---
type: rule
id: COLL-65
title: "Eine Seq ist kein Ziel von append"
status: decided
diagnostic: E-SAMMLUNG-08
decisions:
  - "[[ADR-0071]]"
---
# COLL-65 Eine `Seq` ist kein Ziel von `append`

> Eine `Seq` als Ziel von `append` ist `E-SAMMLUNG-08`.

Der Satz N10 aus [[ADR-0071]]; er beantwortet [[NR-71]] (Karte 3, 15.12.2026). Die Tabelle unter P11 im Dokument des Pakets Sammlungen gibt der `Seq` an `append` nur die Rolle des Angehängten ([[COLL-01]]), und unter F4 steht als Grund: „an eine `Seq`, die nichts speichert, hängt man nichts an.“ Am Typ allein sieht man es nicht, denn eine `Seq` hat den Typ einer Liste ([[COLL-06]]); dass dort eine `Seq` ankommt, leitet der Compiler ab:

```fuga finding=E-SAMMLUNG-08@1
(append (range 3) [1])
```

Auch in einem Zweig, der nicht läuft ([[IF-03]]):

```fuga finding=E-SAMMLUNG-08@1
(if false (append (range 3) [1]) [5])
```

Wer an eine Folge anhängen will, hängt sie erst an eine leere Liste:

```fuga clean value=[0|1|2|1]
(append (append (list Int) (range 3)) [1])
```

Als Angehängtes ist eine `Seq` erlaubt, und gespeichert ist sie eine Liste ([[COLL-08]]):

```fuga clean value=[9|0|1]
(append [9] (range 2))
```

```fuga clean value=[0|1|2|9],[0|1|2|9]
(let [xs (prev xs (range 3))] (append xs [9]))
```

Falsch ist das Ziel, also steht der Befund dort ([[FIND-07]]):

```fuga finding=E-SAMMLUNG-08@2
(append
  (range 3)
  [1])
```

## Modell

Der Prüfer meldet den Fehler, wo der Text zeigt, dass das Ziel eine `Seq` ist (Abschnitt „Was der Text über eine Sammlung zeigt“ in [[64-collections]]). Wo er es nicht sieht, an einem Parameter, am Zustand eines `fold` oder `iterate`, am Binder eines `for-each` oder an einem `if`, dessen einer Zweig eine `Seq` gibt und dessen anderer eine Liste, hält er an [[NR-89]] an, sobald das Programm irgendwo mit `range` oder `bounded` eine `Seq` bildet, denn im Modell entsteht eine nur an ihnen und über einer `Seq` ([[COLL-09]]). Damit hält er auch an, wo keine `Seq` das Ziel erreicht.

```python
@rule('COLL-65')
def append_to_seq(facts):
    operations = facts.notes.get('operations', [])
    seqs = [n for n in operations if n.items[0].text in ('range', 'bounded')]
    for node in operations:
        args = call_parts(node)[0]
        kinds = kinds_of(args[0], facts) if node.items[0].text == 'append' and args else set()
        if kinds == {'seq'}:
            yield Finding('E-SAMMLUNG-08', args[0].line, 'eine Seq als Ziel von append; sie erst an eine leere Liste hängen')
        elif 'seq' in kinds or None in kinds and seqs:
            leave_open(facts, 'NR-89', f'append in Zeile {node.line}: das Ziel kann eine Seq sein')
```

Ein Ziel, das nur ein Zweig zur `Seq` macht, und ein Parameter, den das Programm neben einer `Seq` hat:

```fuga clean open=NR-89
(let [c true] (append (if c (range 3) [1]) [2]))
```

```fuga clean open=NR-89
(let [f (fn [xs] (append xs [1]))]
  (append (f [5]) (range 2)))
```
