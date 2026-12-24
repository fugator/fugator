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

Wo eine `Seq` ankommt, leitet der Prüfer ab, auch an einem Parameter ([[COLL-69]]) und an einem `if`, dessen einer Zweig eine gibt ([[COLL-70]]; Abschnitt „Wo eine `Seq` ankommt“ in [[64-collections]]).

```python
@rule('COLL-65')
def append_to_seq(facts):
    for node in facts.notes.get('operations', []):
        args = call_parts(node)[0]
        with place(facts):
            for line in seq_lines(args[0], args[0].line, facts) if node.items[0].text == 'append' and args else []:
                yield Finding('E-SAMMLUNG-08', line, 'eine Seq als Ziel von append; sie erst an eine leere Liste hängen')
```

Ein Ziel, das nur ein Zweig zur `Seq` macht, und ein Parameter, den das Programm neben einer `Seq` hat:

```fuga finding=E-SAMMLUNG-08@1
(let [c true] (append (if c (range 3) [1]) [2]))
```

```fuga clean value=[5|1|0|1]
(let [f (fn [xs] (append xs [1]))]
  (append (f [5]) (range 2)))
```
