---
type: rule
id: NUM-20
title: "Die Funktionen der Bibliothek geben ihr genaues Ergebnis, gerundet"
status: proposed
decisions:
  - "[[ADR-0129]]"
---
# NUM-20 Die Funktionen der Bibliothek geben ihr genaues Ergebnis, gerundet

> Auf der CPU geben `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` und `pow` ihr genaues Ergebnis, gerundet zur nächsten `Float` und bei Gleichstand zu der mit gerader letzter Stelle.

Satz N18 ([[ADR-0129]]), Karte zu [[NR-77]]. Welche Funktion jeder Name ist, sagen [[MATH-09]] bis [[MATH-14]]; dieser Satz sagt ihr Bit, wie [[NUM-11]] das der Grundrechenarten und [[LIB-20]] das der Wurzel. Das Bit folgt damit aus einem Satz und nicht aus einer Bibliothek: Jede richtige Umsetzung gibt dasselbe, auf jedem Rechner und auf jedem Weg. Das Argument ist schon eine `Float`; `0.42` ist also die `Float`, die 0,42 am nächsten liegt ([[NUM-10]]).

Der genaue Sinus liegt hier 0,02 Einheiten der letzten Stelle unter der Mitte zwischen zwei Nachbarn; die `sinf` von glibc 2.39 gibt den falschen von beiden ([[NR-77]]):

```fuga clean value=0.3465620279312134
(sin 25.486645)
```

Auch beim größten Argument zählt der genaue Winkel, nicht ein gerundeter Rest:

```fuga clean value=-0.5218765139579773
(sin 340282346638528859811704183484516925440.0)
```

Und beim kleinsten: Der Sinus der kleinsten Zahl über 0 ist sie selbst, und ihr Logarithmus ist gewöhnlich:

```fuga clean value=1.401298464324817e-45
(sin 0.000000000000000000000000000000000000000000001)
```

```fuga clean value=-103.2789306640625
(log 0.000000000000000000000000000000000000000000001)
```

Ein genaues Ergebnis in der Mitte zwischen zwei Nachbarn gibt nur `pow` ([[MATH-14]]): 4097² ist 16785409, und in binary32 gibt es dort nur die geraden Zahlen.

```fuga clean value=16785408.0
(pow 4097.0 2.0)
```

Was über jeder `Float` liegt, rundet zu Unendlich, wie nach [[NUM-11]] (Kasten `non-finite` in [[20-expressions]]), und was weit unter der kleinsten liegt, zu 0.0:

```fuga clean open=non-finite
(exp 89.0)
```

```fuga clean value=2.403116477763444e+38
(exp 88.375)
```

```fuga clean value=0.0
(exp -200.0)
```

Auf der GPU gilt, was WGSL zusagt ([[AN-03]]), wie bei [[NUM-11]]. Was andere Operatoren der Bibliothek aus diesen Funktionen machen, etwa `rotate`, sagen ihre Sätze Schritt für Schritt.

## Modell

`exactly_rounded` rechnet mit ganzen Zahlen: Ein Wert v steht für v/one, und one wächst, bis kein Zweifel bleibt. Jeder Schritt darunter rundet auf eine Einheit ab. Was sich dabei ansammelt, bleibt weit unter `slack` Einheiten, das sind 2²⁷⁷: höchstens etwa 2¹⁴⁰ bei einem Winkel nahe 2¹²⁸ und 2¹⁷⁰ bei `pow`, wo das Ergebnis noch eine `Float` ist.

```python
import functools
import math


def exactly_rounded(what, value):
    """The Float nearest to the real number value(one) / one. value misses that number by less than slack units, so
    the answer stands once both ends of this doubt round to the same Float; until then it computes finer. It would
    never end at a number in the middle between two Floats; only pow gives one, and there short_power helps."""
    one = slack = scaled(INFINITY)
    while True:
        v = value(one)
        low, high = (rounded(abs(w), one, w != abs(w), what) for w in (v - slack, v + slack))
        if low == high:
            return high
        one *= one


def fixed(x, one):
    """The Float x in units of 1/one, exactly: one is a power of two and at least 2**277."""
    num, den = x.as_integer_ratio()
    return num * one // den


def series(first, after):
    """The terms of a series down to the first that is less than a unit; after(n, term) gives term n."""
    terms = [first]
    while terms[-1]:
        terms.append(after(len(terms), terms[-1]))
    return terms


def powers(x, one):
    """The terms x**n / n! for x >= 0."""
    return series(one, lambda n, term: term * x // (n * one))


def angle(y, x, one):
    """The angle of the point (x, y) for y >= 0, by Euler's series: a = sin a * (1 + 1/3 (1 - cos a) + 1*2/(3*5)
    (1 - cos a)**2 + ...), which from 0 to a quarter turn halves each term."""
    r = math.isqrt(x * x + y * y)
    bend = r - abs(x)
    a = sum(series(one * y // r, lambda n, term: term * n * bend // ((2 * n + 1) * r)))
    return a if x == abs(x) else pi_at(one) - a


@functools.lru_cache
def pi_at(one):
    return 4 * angle(one, one, one)


def circle(x, one):
    """(cos x, sin x) for x >= 0: the quarter turns in x and the power series of what is left."""
    turns, rest = divmod(x, pi_at(one) // 2)
    terms = powers(rest, one)
    c, s = (sum(terms[n::4]) - sum(terms[n + 2::4]) for n in (0, 1))
    for _ in range(turns % 4):
        c, s = -s, c
    return c, s


def e_to(x, one):
    """e to the x. An x beyond what e takes to infinity or to 0 counts only that far."""
    whole = sum(powers(min(abs(x), one * one.bit_length()), one))
    return whole if x == abs(x) else one * one // whole


def ln_ratio(small, big, one):
    """The logarithm of big/small, at most 2, by the series of artanh."""
    z = one * (big - small) // (big + small)
    odd = series(z, lambda n, p: p * z * z // (one * one))
    return 2 * sum(p // (2 * n + 1) for n, p in enumerate(odd))


def ln_at(x, one):
    """The logarithm of x > 0: that of the power of two above x, less that of what is missing to it."""
    size = x.bit_length()
    return (size - one.bit_length() + 1) * ln_ratio(1, 2, one) - ln_ratio(x, 2**size, one)


def short_power(x, y):
    """x > 0 to the y as a fraction (num, den), where y becomes a whole number n by taking square roots of x. From
    2 * 139 on, n gives no number in the middle between two Floats: the power is 1, too large, too small or too long."""
    (num, den), (n, parts) = x.as_integer_ratio(), abs(y).as_integer_ratio()
    while parts > 1 and math.isqrt(num)**2 == num and math.isqrt(den)**2 == den:
        num, den, parts = math.isqrt(num), math.isqrt(den), parts // 2
    if parts == 1 and n < scaled(INFINITY).bit_length():
        return (num**n, den**n) if y == abs(y) else (den**n, num**n)
```
