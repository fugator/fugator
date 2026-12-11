---
type: rule
id: NUM-05
title: "Int, wo ein Float erwartet wird"
status: proposed
decisions:
  - "[[ADR-0017]]"
---
# NUM-05 `Int`, wo ein `Float` erwartet wird

> Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.

Ein `Int` mischt sich nicht mit einem `Float`. In `(+ n 0.5)` wird für `n` ein `Float` erwartet ([[NUM-07]]); ist `n` ein `Int`, ist das ein Fehler. Hier ist `n` aber kein `Int`: Nach [[TYPE-02]] legen sein Ausdruck und jeder Gebrauch den Typ eines Namens zusammen fest, `n` ist ein `Float`, und die beiden Programme ergeben 1.5 und `false`. Ein Fehler nach diesem Satz ist dagegen `(+ (prev x 0) 0.5)`, denn die Zelle ist ein `Int` ([[PREV-07]], [[PREV-08]]). Das Modell kennt die Typen noch nicht und hält an, statt zu rechnen (Kasten `signatures` in [[20-expressions]]).

```fuga clean open=signatures
(let [n 1]
  (+ n 0.5))
```

```fuga clean open=signatures
(let [n 1]
  (< n 0.5))
```

Den Typ einer Zelle bestimmt ihr Startwert allein (`kern.md` 3 Nr. 7, [[PREV-07]]). Hier ist der Startwert 0.5, und die Zelle soll eine 1 halten; ob die 1 nach [[NUM-08]] ein `Float` ist oder das Programm ein Fehler, fragt [[NR-45]]. Weil das Modell keine Typen kennt, hält es an, wo eine Zelle einmal einen `Int` und einmal einen `Float` hält, und ebenso bei einem `Bool` und einer Zahl (unten): Am Ende jedes Ticks vergleicht es jede Zelle mit dem, was sie davor hielt und was ein `prev` in diesem Tick aus ihr gelesen hat ([[TICK-01]], [[PREV-02]]). Der Prüfer warnt hier außerdem nach [[PREV-05]]; ohne diese Regel ergäbe das Programm 0.5, 1, 1, 1.

```fuga finding=W-ZUSTAND-03 open=signatures ticks=1
(prev 1 0.5)
```

Ebenso hält es an, wo ein Name oder der Wert des Programms von einem Tick zum nächsten zwischen `Int` und `Float` wechselt; ein Name eines `let` hat eine Zelle wie ein `prev` ([[LET-05]]). Nach [[IF-01]] haben beide Zweige eines `if` denselben Typ, und nach [[TYPE-04]] ist die `1` dann ein `Float`: `(if c 1 0.5)` ist ein `Float`. In den folgenden drei Programmen hält das Modell schon im ersten Tick an, weil es den Zweig, der nicht läuft, probeweise mitrechnet ([[IF-01]]); ohne diese Probe hielte es im zweiten Tick an.

```fuga clean open=signatures ticks=2
(let [c (not (prev c true))
      v (if c 1 0.5)]
  7)
```

```fuga clean open=signatures ticks=2
(let [c (not (prev c true))]
  (if c 1 0.5))
```

Das gilt auch, wenn der Zustand dazwischen neu beginnt: Im zweiten Tick beginnt hier der Teil im `reset-when` neu, und `v` hielte dort einen `Float`, wo es im ersten Tick einen `Int` hielt.

```fuga clean open=signatures ticks=2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2)
    (let [v (if (= t 1) 1 0.5)]
      7)))
```

Den Vergleich mit dem vorigen Tick braucht das Modell trotzdem, denn die Probe sieht die Art eines Zweigs nicht, wo sie an etwas anderem anhält als an den Signaturen ([[IF-01]]). In den nächsten zwei Programmen teilt sie in beiden Ticks durch 0.0 (Kasten `non-finite`): Im ersten Tick läuft der erste Zweig und gibt einen `Int`, im zweiten läuft der zweite und gibt einen `Float`. Erst am Ende des zweiten Ticks sieht das Modell, dass `v` einmal einen `Int` und einmal einen `Float` hielt:

```fuga clean open=signatures ticks=2
(let [s (+ (prev s 0.0) 1.0)
      v (if (< s 1.5)
          (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
          (/ 1.0 (- s 1.0)))]
  7)
```

Ebenso, wenn `v` im zweiten Tick in einem `reset-when` neu beginnt:

```fuga clean open=signatures ticks=2
(let [s (+ (prev s 0.0) 1.0)]
  (reset-when (< 1.5 s)
    (let [v (if (< s 1.5)
              (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
              (/ 1.0 (- s 1.0)))]
      7)))
```

Ebenso prüft das Modell den Wert des Programms über alle Ticks. Hier teilt die Probe wieder in beiden Ticks durch 0.0, und keine Zelle wechselt ihre Art; der Wert des Programms ist im ersten Tick der `Int` 1 und im zweiten der `Float` 1.0:

```fuga clean open=signatures ticks=2
(let [s (+ (prev s 0.0) 1.0)]
  (if (< s 1.5)
    (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
    (/ 1.0 (- s 1.0))))
```

Ebenso hält das Modell an, wo eine Zelle, ein Name oder der Wert des Programms einmal ein `Bool` und einmal eine Zahl ist. Hier ist die Zelle von `(prev x true)` nach [[PREV-07]] ein `Bool`, und `x` ist an die `1` gebunden. Das ist unter beiden Antworten, die [[NR-45]] nennt, ein Fehler: Nach A müsste `x` ein `Bool` sein, nach B kommt ein `Int` in eine Zelle vom Typ `Bool`. Den Fehler findet der Prüfer erst, wenn er Typen kennt; bis dahin ist das Programm nicht bestimmt, statt true, 1, 1, 1 zu ergeben:

```fuga clean open=signatures
(let [x 1
      y (prev x true)]
  y)
```

Das gilt auch, wo der Wert des Programms die Art nicht wechselt, sondern nur eine Zelle:

```fuga clean open=signatures ticks=1
(let [x 1
      y (prev x true)]
  7)
```

Was ein `prev` gelesen hat, merkt sich das Modell nur für den Tick, in dem es gelesen wurde. Ein Programm, das danach läuft, sieht es nicht, auch wenn sein `let` an derselben Stelle steht und denselben Namen bindet:

```pycon
>>> run_program(read('(let [b (prev a 0) a 1] b)'), 1)
[0]
>>> run_program(read('(let [a 0.5] a)'), 1)
[0.5]
```

## Modell

Das ersetzt die Prüfung der Typen nur zum Teil und fällt weg, sobald das Modell Typen kennt. `one_kind` dient auch [[NUM-06]]: Ohne Typen sieht das Modell nicht, welcher der beiden Werte erwartet war. Es unterscheidet die drei Arten von Werten, die [[20-expressions]] kennt. Eine Funktion steht im Modell nur als Ausdruck eines Namens im `let` und dieser Name nur am Kopf eines Aufrufs (Kasten `function-values` in [[50-fn]]); so hält keine Zelle einmal eine Funktion und einmal etwas anderes.

```python
KIND_NAMES = {bool: 'Bool', int: 'Int', float: 'Float'}


def one_kind(values, what):
    """What holds a value of one kind at one time and of another at another time is not determined: which of them was expected, the types say."""
    kinds = sorted({KIND_NAMES[type(v)] for v in values if type(v) in KIND_NAMES})
    if len(kinds) > 1:
        not_modelled('signatures', f'{what} ist einmal ein ' + ', einmal ein '.join(kinds))
```
