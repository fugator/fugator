---
type: rule
id: EVERY-21
title: "n in every und pulse-every"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-FORM-03
implementation: "`count_in_text` in [[EVERY-21]] meldet jedes `(pulse-every n)`, auch mit `:phase`, dessen `n` keine ganze Zahl im Text ist, mindestens 1; `(every n k)` kommt als `(every-when (pulse-every n) k)` dorthin ([[REWRITE-01]])"
---
# EVERY-21 `n` in `every` und `pulse-every`

> In `(every n k)` und `(pulse-every n)` ist `n` eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`.

Aus F8, Antwort 1 ([[ADR-0099]], ohne Karte; beantwortet [[NR-88]]): Der Korpus schreibt `n` nur als `256`, und wer später einen Wert braucht, bekommt ihn, ohne dass ein Programm bricht. Ein Code für alles, `E-FORM-03`, weil der Satz die Schreibweise verlangt, wie [[FADE-23]] für `:inactive`.

```fuga clean value=1,1,3,3
(let [t (+ (prev t 0) 1)]
  (every 2 t))
```

```fuga finding=E-FORM-03@1
(pulse-every 0)
```

```fuga finding=E-FORM-03@1
(every -1 1)
```

Ein Name ist keine Zahl im Text, auch wo sein Wert sich nie ändert:

```fuga finding=E-FORM-03@1
(let [n 2] (every n 1))
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (every (if (< t 3) 1 2) t))
```

Eine Zahl, die keine ganze ist, und ein Wert anderer Art haben denselben Code:

```fuga finding=E-FORM-03@1
(every 2.0 1)
```

```fuga finding=E-FORM-03@1
(pulse-every true)
```

Eins ist erlaubt; dann ist `pulse-every` in jeder Aktivierung wahr ([[EVERY-14]]):

```fuga clean value=true,true,true
(pulse-every 1)
```

## Modell

```python
@rule('EVERY-21')
def count_in_text(facts):
    for node in facts.notes.get('pulses', []):
        if (len(node.items) == 2 or phased(node)) and not counted(node.items[1]):
            yield Finding('E-FORM-03', node.line, f'n ist in every und pulse-every eine ganze Zahl im Text, mindestens 1, nicht {text_of(node.items[1])}')
```
