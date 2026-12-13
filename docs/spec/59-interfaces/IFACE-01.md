---
type: rule
id: IFACE-01
title: "Wer `=` von selbst hat"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell rechnet `=` nur zwischen Zahlen gleicher Art und kennt weder Records noch Enums noch `derive` (Kasten `interfaces` in [[59-interfaces]])"
---
# IFACE-01 Wer `=` von selbst hat

> Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.

Aus F3, Antwort A ([[ADR-0036]]). Zwei Zahlen vergleicht das Modell schon:

```fuga clean value=true
(= 1 1)
```

Zwei `Bool` vergleichen ebenso von selbst, und der Wert ist `false`. Das Modell rechnet `=` nur zwischen Zahlen und hält an:

```fuga clean open=signatures
(= true false)
```

Strings und Keywords ebenso; beide Werte sind `true`. Das Modell kennt weder Strings noch Keywords als Werte und hält schon dort an:

```fuga clean open=values
(= "a" "a")
```

```fuga clean open=values
(= :a :a)
```

Eine `Id` hat kein Literal; sie kommt etwa aus `id-of`, ist nach `kern.md` 4.6 Nr. 1 "vergleichbar, als Schlüssel erlaubt" und hängt nur an den Argumenten (Nr. 2). Der Wert ist `true`; das Modell kennt `id-of` nicht:

```fuga clean open=library
(= (id-of 1) (id-of 1))
```

Ein Enum vergleicht von selbst; der Wert ist `true`:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(= (Ruhe) (Ruhe))
```

Zwei Records vergleicht `=` erst nach `(derive Eq Dot)`; ohne ist es ein Fehler mit dem Vorschlag `(derive Eq Dot)`:

```fuga clean open=library
(defrecord Dot (id Int) (x Float))
(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))
```

Mit `derive` ist der Wert `true`:

```fuga clean open=library
(defrecord Dot (id Int) (x Float))
(derive Eq Dot)
(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))
```
