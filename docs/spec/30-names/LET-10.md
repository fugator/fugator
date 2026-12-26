---
type: rule
id: LET-10
title: "Vergebene Namen"
status: decided
decisions:
  - "[[ADR-0040]]"
diagnostic: E-NAME-04
---
# LET-10 Vergebene Namen

> Bindet ein Programm an irgendeiner Stelle den Namen einer der siebzehn Kernformen aus kern 1.1, auch als Namen eines `defop`, meldet der Prüfer `E-NAME-04` an der Bindung.

Die siebzehn sind `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`, `fn`, `let`, `if`, `match`, `for-each`, `prev`, `reset-when`, `every-when` und `catch` (kern 1.1 mit dem Nachtrag vom 02.12.2026). Die Meldung `E-NAME-04` ist neu; im Fehlerkorpus steht sie noch nicht. Eine achtzehnte Kernform, `sequence`, kam später dazu; dass auch ihr Name vergeben ist, sagt [[STEP-01]], und zu einer neunzehnten, `states`, [[STATES-01]]. Jede der siebzehn gibt den Befund, in einem `let` gebunden:

```pycon
>>> siebzehn = 'module use defop defrecord defenum definterface instance defisland fn let if match for-each prev reset-when every-when catch'.split()
>>> len(siebzehn), [n for n in siebzehn if [f.code for f in binds_core_form(gather(read(f'(let [{n} 1] 1)')))] != ['E-NAME-04']]
(17, [])
```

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

Ebenso die Namen, die `for-each` bindet, vor einer Sammlung wie hinter `:index`:

```fuga finding=E-NAME-04@1
(for-each [prev [1 2]] prev)
```

```fuga finding=E-NAME-04@1
(for-each [x [1 2] :index if] x)
```

Und die Namen, die `match` bindet; `match` kennt das Modell noch nicht, es hält dort an (Kasten `library` in [[20-expressions]]) und meldet nichts.

Auch als Name eines `defop`. Dann steht der Befund am Namen, wie bei einem `let` und einem Parameter, auch wo der Name in der Zeile nach `(defop` steht; [[DEFOP-12]] meldet dagegen an der Definition. Am Kopf eines Aufrufs bleibt `if` die Form, und den `defop` ruft niemand auf; was der Prüfer dort sonst meldet und warum das Modell anhält, steht bei [[DEFOP-08]]:

```pycon
>>> [(f.code, f.line) for f in binds_core_form(gather(read('(defop if [(x Int)] -> Int x)\n(if 1)')))]
[('E-NAME-04', 1)]
>>> [(f.code, f.line) for f in binds_core_form(gather(read('(defop\n  if [(x Int)] -> Int x)\n(if 1)')))]
[('E-NAME-04', 2)]
```

Keine der siebzehn sind `frame`, das kern 1.1 getrennt führt, `try` aus dem Nachtrag und die Köpfe der Umschreibungen aus kern 1.2 ([[LET-11]]), ebenso die Namen aus kern 1.3 ([[LET-08]]):

```fuga clean value=1
(let [frame 1]
  frame)
```

```fuga clean value=true
(let [entered? true]
  entered?)
```

```pycon
>>> [n for n in 'frame try when hold-when every xfade derive |> entered? sum rising'.split() if list(binds_core_form(gather(read(f'(let [{n} 1] 1)'))))]
[]
```

Ein Feld eines Records ist keine Bindung ([[READ-11]]).

Der Befund steht am Namen, auch bei einem Parameter eines `defop`, der in der nächsten Zeile steht:

```fuga finding=E-NAME-04@2
(defop f [(
      if
      Int)] -> Int 1)
(f 1)
```

In jedem Modul eines Programms gilt dasselbe ([[70-modules]]); `(if true 1 2)` in Zeile 3 bleibt die Kernform:

```fuga finding=E-NAME-04@6
(module haupt)
(use weg)
(if true 1 2)
;; ---
(module weg)
(defop if [(_ Int)] -> Int 1)
```

In einer Form, in der der Prüfer nichts prüft ([[FIND-10]]), steht der Befund nicht:

```fuga finding=E-FORM-03@1
(for-each [x] (defop if [] -> Int 1))
```

Steht nur der `defop` selbst am falschen Ort, liest der Prüfer seinen Namen ([[FIND-11]]):

```fuga finding=E-FORM-04@1,E-NAME-04@1
(let [y (defop if [] -> Int 1)] 1)
```

In einem Muster ist auch `defop` ein Fall und keine Definition; falsch ist nur der Name, den es bindet:

```fuga finding=E-NAME-04@1 open=library
(match (Some 1) ((defop let) 1) (_ 2))
```

```fuga finding=E-NAME-04@2 open=library
(let [l (Some (Some 1))]
  (xfade l :time 1.0 ((Some (defrecord let)) 1.0) (_ 2.0)))
```

## Modell

```python
@rule('LET-10')
def binds_core_form(facts):
    for b in facts.bindings:
        if b.name in CORE_FORMS and not unchecked(node_at(facts, b.place), facts, False):
            yield Finding('E-NAME-04', b.line, f"'{b.name}' ist der Name einer Kernform; kein Programm bindet ihn")
```
