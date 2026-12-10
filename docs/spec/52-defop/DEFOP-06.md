---
type: rule
id: DEFOP-06
title: "Nur auf oberster Ebene"
status: proposed
decisions:
  - "[[ADR-0024]]"
diagnostic: E-FORM-04
---
# DEFOP-06 Nur auf oberster Ebene

> Ein `defop` steht nur auf oberster Ebene; anderswo ist er ein Fehler.

Auf oberster Ebene steht eine Form, die in keiner anderen Form steht ([[ADR-0024]]). Die Meldung `E-FORM-04` ist neu; im Fehlerkorpus steht noch keine dafür. Im Zweig eines `if`:

```fuga finding=E-FORM-04@2
(if true
  (defop f [(x Int)] -> Int x)
  1)
```

Im Körper eines `let`, auch wenn er dort einen Namen einfangen sollte:

```fuga finding=E-FORM-04@2
(let [a 2]
  (defop mal-a [(x Int)] -> Int (* x a)))
```

Einen Namen definiert ein solcher `defop` nicht. Ein Aufruf von `mal-a` daneben, wie im Beispiel von [[ADR-0024]], ruft einen Operator, den das Modell nicht kennt (Kasten `library` in [[20-expressions]]). Der Prüfer meldet denselben Fehler und hält dort zusätzlich an:

```pycon
>>> facts = gather(read('(let [a 2]\n  (defop mal-a [(x Int)] -> Int (* x a))\n  (mal-a 21))'))
>>> list(defop_elsewhere(facts)), [u.split(':')[0] for u in facts.undetermined]
([Finding(code='E-FORM-04', line=2, text='ein defop steht nur auf oberster Ebene')], ['library'])
```

Als Argument, als Ausdruck eines Namens und im Körper eines anderen `defop`:

```fuga finding=E-FORM-04@1
(+ 1 (defop f [(x Int)] -> Int x))
```

```fuga finding=E-FORM-04@1
(let [g (defop f [(x Int)] -> Int x)]
  1)
```

```fuga finding=E-FORM-04@2
(defop f [(x Int)] -> Int
  (defop g [(y Int)] -> Int y))
(f 1)
```

Ebenso im Körper eines `fn`, im Körper eines `every-when` und in der Bedingung eines `if`:

```fuga finding=E-FORM-04@2
(let [g (fn [x]
          (defop f [(y Int)] -> Int y))]
  (g 1))
```

```fuga finding=E-FORM-04@2
(every-when true
  (defop f [(x Int)] -> Int x))
```

```fuga finding=E-FORM-04@1
(if (defop f [(x Int)] -> Int x) 1 2)
```

Auf oberster Ebene ist er in Ordnung:

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```

## Modell

```python
@rule('DEFOP-06')
def defop_elsewhere(facts):
    for node in facts.notes.get('nested-defops', []):
        yield Finding('E-FORM-04', node.line, 'ein defop steht nur auf oberster Ebene')
```
