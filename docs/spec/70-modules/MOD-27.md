---
type: rule
id: MOD-27
title: "Was hinter :private stehen darf"
status: decided
diagnostic: E-MODUL-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-27 Was hinter :private stehen darf

> Hinter `:private` steht nur ein Name, den das Modul selbst definiert oder deklariert und der kein Fall ist; sonst meldet der Prüfer `E-MODUL-02`.

N27 zu F8, Karte 8 ([[ADR-0073]]).

```fuga finding=E-MODUL-02@1
(module fx :private [weich])
(defop glow [(x Float)] -> Float x)
(glow 1.0)
```

Ein Fall ist nur mit seinem Enum privat ([[MOD-28]]):

```fuga finding=E-MODUL-02@1
(module farben :private [Rot])
(defenum Farbe (Rot) (Blau))
1
```

Ein eigenes Rechenzeichen ist kein Name; hinter `:private` ist es `E-MODUL-02` ([[SIGN-02]]).

## Modell

`helfer` definiert das Modul selbst, und es ist kein Fall:

```fuga clean value=5.0
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
(glow 1.0)
```

Ein Name, den das Modul deklariert, darf hinter `:private` stehen. Für ein Control ohne `:default` sendet `show` nichts, solange kein Drehbuch seinen Fader bewegt ([[SRC-09]]):

```fuga clean value=1,1,1
(module haupt :private [helligkeit])
(Control helligkeit)
1
```

```python
@rule('MOD-27')
def private_unknown(facts):
    for m in facts.modules.program if facts.modules else ():
        form = head_of(m)
        if form is not None and not private(m) <= own_words(m, form):
            yield Finding('E-MODUL-02', form.line, 'hinter :private steht ein Name, den das Modul nicht definiert, oder ein Fall')
```
