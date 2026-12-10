---
type: rule
id: DEFOP-12
title: "Klein und nicht def…"
status: proposed
decisions:
  - "[[ADR-0040]]"
diagnostic: E-NAME-04
---
# DEFOP-12 Klein und nicht `def…`

> Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`; sonst meldet der Prüfer `E-NAME-04` an der Definition.

kern 1.4: "Eine Deklaration ist ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf", und "Kleingeschriebenes `def…` bleibt den Definitionen des Kerns vorbehalten."

```fuga finding=E-NAME-04@1
(defop Stroke [(x Int)] -> Int x)
(Stroke 1)
```

```fuga finding=E-NAME-04@1
(defop deform [(x Int)] -> Int x)
(let [a (deform 1)]
  a)
```

Auch ein Name aus Zeichen wie `+` beginnt nicht mit einem Kleinbuchstaben:

```fuga finding=E-NAME-04@1
(defop + [(a Int) (b Int)] -> Int a)
(+ 1 2)
```

Der Befund steht an der Definition, auch wo der Name in der nächsten Zeile steht:

```fuga finding=E-NAME-04@1
(defop
  Stroke [(x Int)] -> Int x)
(Stroke 1)
```

Mit einem Kleinbuchstaben am Anfang hat das Programm keinen Befund. Was danach kommt, prüft der Satz nicht, auch kein `def` in der Mitte:

```fuga clean value=1
(defop strich [(x Int)] -> Int x)
(strich 1)
```

```fuga clean value=2
(defop undef [(x Int)] -> Int x)
(undef 2)
```

```fuga clean value=3
(defop xAchse [(x Int)] -> Int x)
(xAchse 3)
```

## Modell

```python
@rule('DEFOP-12')
def defop_name_lower(facts):
    """A defop is named with a lowercase letter first and not def… (kern 1.4)."""
    for node, b in facts.notes.get('defops', []):
        if not b.name[:1].islower() or b.name.startswith('def'):
            yield Finding('E-NAME-04', node.line, f"Der Name des defop '{b.name}' beginnt nicht mit einem Kleinbuchstaben oder beginnt mit def")
```
