---
type: rule
id: DEFOP-12
title: "Klein und nicht def…"
status: decided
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

Auch ein Name aus Zeichen wie `+` beginnt nicht mit einem Kleinbuchstaben; ein eigenes Rechenzeichen, mit einem Typ des Programms, ist ausgenommen ([[SIGN-01]], [[SIGN-02]]):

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

Auf oberster Ebene ist ein Aufruf mit einem großgeschriebenen Kopf eine Deklaration ([[TICK-05]]) und kein Ausdruck, auch wo der Kopf ein `defop` ist. Was in ihr steht, bekommt keinen Befund dazu:

```fuga finding=E-NAME-04@1
(defop Stroke [(x Int)] -> Int x)
(Stroke (prev 1))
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

Heißt ein `defop` wie eine Kernform, die mit `def` beginnt, verstößt er auch gegen [[LET-10]], und der Prüfer meldet `E-NAME-04` zweimal: nach [[LET-10]] am Namen, nach diesem Satz an der Definition. Am Kopf von `(defrecord 1)` steht die Kernform, die das Modell nicht kennt, und den `defop` ruft niemand auf; das Modell hält deshalb an. Die Sitzung zeigt, welche Regel welchen Befund gibt:

```pycon
>>> facts = gather(read('(defop defrecord [(x Int)] -> Int x)\n(defrecord 1)'))
>>> [(f.code, f.line) for f in binds_core_form(facts)], [(f.code, f.line) for f in defop_name_lower(facts)]
([('E-NAME-04', 1)], [('E-NAME-04', 1)])
>>> facts = gather(read('(defop\n  defrecord [(x Int)] -> Int x)\n(defrecord 1)'))
>>> [(f.code, f.line) for f in binds_core_form(facts)], [(f.code, f.line) for f in defop_name_lower(facts)]
([('E-NAME-04', 2)], [('E-NAME-04', 1)])
```

## Modell

```python
OWN_SIGN = '; ein eigenes Rechenzeichen hat zwei positionelle Parameter ohne Typvariable, bei - auch einen, und an einem davon einen Typ des Programms'


@rule('DEFOP-12')
def defop_name_lower(facts):
    """A defop is named with a lowercase letter first and not def… (kern 1.4)."""
    for node, b in facts.notes.get('defop-names', []):
        if not is_sign(b.name) and (not b.name[:1].islower() or b.name.startswith('def')):
            yield Finding('E-NAME-04', node.line, f"Der Name des defop '{b.name}' beginnt nicht mit einem Kleinbuchstaben oder beginnt mit def"
                          + (OWN_SIGN if b.name in ('+', '-', '*', '/') else ''))
```
