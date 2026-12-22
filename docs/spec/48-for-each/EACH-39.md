---
type: rule
id: EACH-39
title: "Ein Körper, der das Bit des Elements liest, hat Zustand"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# EACH-39 Ein Körper, der das Bit des Elements liest, hat Zustand

> Ein Körper eines `for-each`, der das Bit des Elements liest, mit `(entered?)` oder über einen Aufruf, hat Zustand.

Der Satz N1 aus [[ADR-0071]]; er beantwortet [[NR-57]]. Das Bit legt der `for-each` für jedes Element an ([[EACH-14]]), und kern 4.4 Nr. 5 sagt: „Das Bit ist Zustand des umgebenden Kontexts.“ Damit gelten für den Körper alle Regeln über Zustand im Körper. Ein `:key` hat etwas, das je Element stehen bleibt, und es gibt keinen Hinweis ([[COLL-56]]):

```fuga clean value=[true|true],[false|false]
(for-each [x [1 2] :key x] (entered?))
```

„Über einen Aufruf“ heißt: über einen Operator, der `(entered?)` außerhalb seiner eigenen Zweige und Element-Körper liest und deshalb an der Aufrufstelle liest ([[DEFOP-17]]):

```fuga clean value=[true|true],[false|false]
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key x] (frisch))
```

Ein Startwert hat keinen eigenen Zustand ([[PREV-06]]). Liest ein Körper in ihm das Bit des Elements, ist das E-REIN-05 am `(entered?)`, wie in einem eigenen Zweig ([[ENTER-09]]):

```fuga finding=E-REIN-05@1
(let [a (prev a (for-each [x [1 2]] (entered?)))] a)
```

Der Befund steht in der Zeile des `(entered?)`, nicht in der des `for-each`:

```fuga finding=E-REIN-05@2
(let [a (prev a (for-each [x [1 2]]
                  (entered?)))]
  a)
```

Führt der Weg vom Startwert zum `(entered?)` in keinen Element-Körper und keinen eigenen Zweig, liest es das Bit des Kontexts um den Startwert ([[ENTER-02]]), und der Satz sagt dazu nichts:

```fuga clean value=false,false
(let [a (prev a (not (entered?)))]
  a)
```

Ebenso ein `fn` ([[FN-02]]) und ein Operator unter `:pure` ([[PURE-19]], [[PURE-10]]):

```fuga finding=E-REIN-01@1
(let [f (fn [] (for-each [x [1 2]] (entered?)))] (f))
```

```fuga finding=E-REIN-06@1
(defop frische [] -> (List Bool) :pure (for-each [x [1 2]] (entered?)))
(frische)
```

Ein Operator, dessen Körper so liest, hat Zustand ([[DEFOP-19]]); sein Aufruf im Startwert ist E-REIN-05 am Aufruf ([[PREV-09]]):

```fuga finding=E-REIN-05@2
(defop neu [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(let [a (prev a (neu))] a)
```

Steht zwischen dem Element-Körper und dem Aufruf ein `fn`, liest der Operator dort, wo der `fn` steht ([[FN-11]]), also auch im Element-Körper; das zeigt [[DEFOP-18]]. Ein eigener Zweig im Körper ist schon nach Z1 aus [[ADR-0042]] Zustand, und daran ändert der Satz nichts:

```fuga clean value=[true|false],[false|false]
(for-each [x [1 2] :key x] (if (< x 2) (entered?) false))
```

Auf oberster Ebene, wo niemand Reinheit verlangt, ändert der Satz nichts:

```fuga clean value=[true|true],[false|false]
(for-each [x [1 2]] (entered?))
```

Über Events ist ein Körper mit Zustand ein Fehler, also auch dieser: `E-ZUSTAND-01` ([[EACH-32]]). Dass die Sammlung Events sind, sieht der Prüfer am Körper noch nicht, und das Modell hält an ([[NR-54]]):

```fuga clean open=NR-54
(OscIn midi :port 9000 :out [(noten (Events Int))])
(let [noten (port midi noten)]
  (for-each [n noten] (entered?)))
```

## Modell

Wo die Regeln über Zustand fragen, zählt der Prüfer das Bit des Elements mit: im Körper eines `for-each` mit `:key` ([[64-collections]]), im Startwert (hier), im `fn` ([[FN-02]]), im Operator ([[DEFOP-19]], durch einen `fn` dazwischen [[DEFOP-18]]), unter `:pure` ([[PURE-10]]), hinter `:key` ([[COLL-58]]) und im `:init` eines Lesers ([[PORT-31]]). Der Befund steht im Startwert, im `fn` und unter `:pure` am `(entered?)`, an einem Aufruf am Aufruf. Im Startwert meldet ihn diese Regel am `(entered?)`, dessen nächster Kontext ein Element-Körper ist (`innermost_context` in [[EACH-14]]); ein eigener Zweig dazwischen ist schon [[ENTER-09]].

```python
@rule('EACH-39')
def element_bit_in_start(facts):
    prevs = facts.notes.get('prevs', [])
    for node in facts.notes.get('entered', []):
        yield from per_place(facts, [p for p in prevs if in_start_of(node.path, p) and not branch_between(p.start, node, facts)
                                     and innermost_context(p.start, node) == 'element'], node.line,
                             'E-REIN-05', 'der Startwert hat eigenen Zustand: ein Körper liest das Bit des Elements mit (entered?)')
```
