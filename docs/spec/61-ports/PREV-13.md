---
type: rule
id: PREV-13
title: "prev über Events ist ein Fehler"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-ZUSTAND-01
implementation: "`prev_over_events` in [[PREV-13]] meldet ein `prev`, dessen Ziel der Form oder dem Typ nach Events sind (`has_events` in [[61-ports]]); sieht der Prüfer es keinem von beiden an, hält das Modell zu Beginn eines Ticks an, wenn eine Zelle, die das `prev` liest, Events aus einem früheren trägt (`carried_events` in [[PORT-05]])"
---
# PREV-13 `prev` über Events ist ein Fehler

> Ist `e` in `(prev e start)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.

Aus F7, Antwort 1 ([[ADR-0099]], ohne Karte; beantwortet [[NR-86]]): Events „leben einen Tick“ (`kern.md` 5.1), und eine Zelle trägt sie nicht in einen späteren. Der Satz ist eine Ausnahme von [[PREV-01]]; er steht in [[61-ports]] neben [[PORT-05]], weil der Prüfer erst dort sieht, ob ein Ausdruck Events gibt. Wer Events über Ticks braucht, faltet sie mit `fold` in eine Liste, wie die Meldung zu F08 im Fehlerkorpus es sagt, oder sammelt sie mit `gather` (E14). Den Code nimmt der Satz von [[EACH-32]], dessen Meldung schon sagt, dass Events einen Tick leben.

`takt` sendet mit 120 Hz in jedem Tick ein Event:

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (count (prev es (list Int))))
```

Auch wo das `prev` nie rechnet ([[ADR-0019]]):

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (port takt e)]
  (if false (count (prev es (list Int))) 0))
```

Ebenso über einen Eingang mit `:read :all`:

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 120 :out [(n Int :init 0)] (send 1 -> n))
(defisland a :tick 60 :in [(n Int :from takt :read :all)] (count (prev n (list Int))))
```

Ein `prev` über die Zahl der Events ist gültig:

```fuga clean value=0,0,2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [n (count (port takt e))]
  (prev n 0))
```

Hinter einem Aufruf sagt es der Typ:

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [x] x)
      es (f (port takt e))]
  (count (prev es (list Int))))
```

Ebenso, wo das `prev` nie rechnet:

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [x] x)
      es (f (port takt e))]
  (if false (count (prev es (list Int))) 0))
```

Und ebenso über einem Ausdruck ohne Namen, dessen Zelle das `prev` selbst schreibt, neben der Warnung zu diesem Ausdruck ([[PREV-09]]):

```fuga finding=E-ZUSTAND-01@3,W-ZUSTAND-03@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [x] x)]
  (count (prev (f (port takt e)) (list Int))))
```

Was `merge` ergibt, hat für den Prüfer des Modells jeden Typ ([[73-library]]). Dort meldet er nichts; das Modell hält zu Beginn des zweiten Ticks an, wenn die Zelle, die das `prev` liest, Events aus dem ersten trägt (Kasten `signatures` in [[20-expressions]]):

```fuga open=signatures ticks=2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (merge (port takt e) (port takt e))]
  (count (prev es (list Int))))
```

```fuga open=signatures ticks=2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (merge (port takt e) (port takt e))]
  (if false (count (prev es (list Int))) 0))
```

```fuga open=signatures ticks=2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (prev (merge (port takt e) (port takt e)) (list Int)))
```

Was ein Loch noch sagen wird, können Events sein oder nicht ([[TYPE-35]]); dann hat das `prev` keinen Befund:

```fuga finding=W-ZUSTAND-03@2 value=_,_ unfinished=2,2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(prev (fold _ (port takt e) (fn [a x] a)) _)
```

Steht ein solches `prev` über einem Ausdruck ohne Namen im Zweig eines `if`, der nicht läuft, schreibt niemand seine Zelle, und das Modell gibt einen Wert, wo der Satz `E-ZUSTAND-01` verlangt; ein bekannter Mangel ([[PORT-05]]).

## Modell

```python
@rule('PREV-13')
def prev_over_events(facts):
    heads = island_heads(facts.top)
    for p in facts.notes.get('prevs', []):
        if has_events(p.of, facts, heads) is True:
            yield Finding('E-ZUSTAND-01', p.line, 'ein prev trüge Events in einen späteren Tick; Events leben einen Tick. '
                                                 'Sammle sie mit fold in eine Liste im prev.')
```
