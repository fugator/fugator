---
type: rule
id: LET-10
title: "Vergebene Namen"
status: proposed
decisions:
  - "[[ADR-0040]]"
diagnostic: E-NAME-04
---
# LET-10 Vergebene Namen

> Bindet ein Programm an irgendeiner Stelle den Namen einer der siebzehn Kernformen aus kern 1.1, auch als Namen eines `defop`, meldet der Prüfer `E-NAME-04` an der Bindung.

Die siebzehn sind `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`, `fn`, `let`, `if`, `match`, `for-each`, `prev`, `reset-when`, `every-when` und `catch` (kern 1.1 mit dem Nachtrag vom 02.12.2026). Die Meldung `E-NAME-04` ist neu; im Fehlerkorpus steht sie noch nicht.

```fuga finding=E-NAME-04@1
(let [if 5]
  if)
```

Mit einem anderen Namen hat das Programm keinen Befund:

```fuga clean value=5
(let [iff 5]
  iff)
```

Vergeben ist der Name auch, wo das Modell die Form nicht kennt:

```fuga finding=E-NAME-04@1
(let [match 5]
  match)
```

```fuga finding=E-NAME-04@2
(let [a 1
      catch 2]
  a)
```

Am Kopf eines Aufrufs meint ein solcher Name deshalb immer die Form ([[20-expressions]]). Der Prüfer meldet nur die Bindung, auch wo das `let` den Namen erst nach dem Aufruf bindet; ein Vorwärtsverweis ist der Aufruf nicht:

```fuga finding=E-NAME-04@1
(let [if 5]
  (if false 1 2))
```

```fuga finding=E-NAME-04@2
(let [a (if false 1 2)
      if 5]
  a)
```

An irgendeiner Stelle heißt: auch als Parameter eines `fn` oder eines `defop` und in einem `let` im Körper eines `defop`.

```fuga finding=E-NAME-04@1
(let [f (fn [if] if)]
  (f 1))
```

```fuga finding=E-NAME-04@1
(defop f [(let Int)] -> Int let)
(f 1)
```

```fuga finding=E-NAME-04@2
(defop f [(x Int)] -> Int
  (let [prev x]
    prev))
(f 1)
```

Auch als Name eines `defop`; das Beispiel dazu steht bei [[DEFOP-08]], denn `defop` kommt erst mit [[52-defop]] ins Modell.

Keine der siebzehn sind `frame`, das kern 1.1 getrennt führt, `try` aus dem Nachtrag und die Köpfe der Umschreibungen aus kern 1.2 ([[LET-11]]), ebenso die Namen aus kern 1.3 ([[LET-08]]):

```fuga clean value=1
(let [frame 1]
  frame)
```

```fuga clean value=true
(let [entered? true]
  entered?)
```

Ein Feld eines Records ist keine Bindung ([[READ-11]]).

## Modell

```python
@rule('LET-10')
def binds_core_form(facts):
    for b in facts.bindings:
        if b.name in CORE_FORMS:
            yield Finding('E-NAME-04', b.line, f"'{b.name}' ist der Name einer Kernform; kein Programm bindet ihn")
```
