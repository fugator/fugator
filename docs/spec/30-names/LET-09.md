---
type: rule
id: LET-09
title: "`_` bindet nichts"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "kein eigener Code: `scan_let` (Kapitel 30) und `scan_fn` (Kapitel 50) legen an `_` keine Bindung an, `eval_let` ([[LET-05]]) und `Function` ([[FN-03]]) geben `_` keinen Wert, und [[LET-02]] und [[FN-07]] zählen `_` nicht als Namen"
---
# LET-09 `_` bindet nichts

> `_` bindet nichts, und ein `fn` mit `_` als Parameter braucht das Argument dort nicht; `(let [_ 1] 2)` ergibt 2.

P6 aus [[ADR-0036]], die Antwort auf [[NR-30]]. `korpus/21-ablauf` und `korpus/28-ledraum` schreiben `_` an die Stelle eines Namens im `let`, um den Wert eines Ausdrucks zu verwerfen, der nur seiner Wirkung wegen dasteht.

```fuga clean value=2
(let [_ 1]
  2)
```

Weil `_` nichts bindet, ist es im Körper kein Name, sondern ein Loch, und das Modell hält dort an (Kasten `holes` in [[20-expressions]]):

```fuga clean open=holes
(let [_ 1]
  _)
```

Zwei `_` im selben `let` binden nichts zweimal; [[LET-02]] („Jeder Name wird in einem `let` genau einmal gebunden.“) meldet sie nicht:

```fuga clean value=3
(let [_ 1
      _ 2]
  3)
```

Ein `fn` mit `_` als Parameter bekommt das Argument an dieser Stelle und liest es nicht; die Argumente der anderen Parameter bleiben an ihrer Stelle:

```fuga clean value=1
(let [f (fn [_] 1)]
  (f 2))
```

```fuga clean value=2
(let [f (fn [_ x] x)]
  (f 1 2))
```

Zwei `_` unter den Parametern meldet [[FN-07]] nicht, und im Körper ist `_` ein Loch:

```fuga clean value=1
(let [f (fn [_ _] 1)]
  (f 1 2))
```

```fuga clean open=holes
(let [f (fn [_] _)]
  (f 2))
```

Dass ein Aufruf das Argument an `_` weglassen darf, sagt der Satz nicht. Fehlt es, hält das Modell an wie bei jedem `fn`, dem ein Argument fehlt (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(let [f (fn [_] 1)]
  (f))
```

Den Ausdruck an `_` liest der Prüfer wie jeden anderen und meldet, was er dort findet: kern 7 Nr. 13 spricht nach [[ADR-0019]] nur vom Rechnen ([[IF-03]]). Hier steht dort ein Kreis ohne `prev` ([[CYCLE-01]]), dann keiner mehr:

```fuga finding=E-KAUSAL-01@1
(let [_ (let [x x] x)]
  2)
```

```fuga clean value=2
(let [_ (let [x 1] x)]
  2)
```

Er gehört zu keiner Bindung, sieht aber die Namen des `let` wie der Ausdruck einer Bindung an seiner Stelle: die davor mit Wert, die danach nur in `prev` ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [_ a
      a 1]
  a)
```

```fuga clean value=1
(let [a 1
      _ a]
  a)
```

Auch `_` hat seine Stelle im `let`. Der Name danach sieht in seinem Ausdruck noch den äußeren Namen und hat im Körper seinen eigenen Wert ([[LET-04]]):

```fuga clean value=2
(let [x 1]
  (let [_ 0
        x (+ x 1)]
    x))
```

Der nächste Satz von P6, „Ob der Ausdruck gerechnet wird, sagt kern 7 Nr. 13.“, wird keine eigene Regel: Er verweist nur, und ein Programm kann ihn nicht verletzen. Das Modell rechnet den Ausdruck an `_` wie den jeder Bindung, auch wenn niemand ihn braucht; für kern 7 Nr. 13 hat es noch keine Regel. Den Satz zu `for-each` trägt [[LET-15]]. Wie die Stelle einer Zelle unter `_` heißt, fragt [[NR-42]]; in `defop` fragt [[NR-48]], was `_` dort heißt.
