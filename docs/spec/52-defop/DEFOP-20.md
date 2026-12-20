---
type: rule
id: DEFOP-20
title: "`prev` auf einen Namen, den der Körper nicht bindet"
status: decided
decisions:
  - "[[ADR-0067]]"
  - "[[ADR-0080]]"
---
# DEFOP-20 `prev` auf einen Namen, den der Körper nicht bindet

> Blickt ein `prev` im Körper eines Operators auf einen Namen, den der Körper nicht bindet, gibt es wie beim `fn` eine Zelle je Name, dort, wo der Name definiert ist, und der Operator liest sie nur und bleibt rein.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Eine Zelle je Name, dort wo er definiert ist, wie beim fn; der Operator liest nur und bleibt rein.“, aus [[ADR-0067]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Die Antwort auf [[NR-64]] ([[ADR-0067]]). Der Satz gilt für ein `prev` im Körper eines Operators auf einen Namen, den der Körper nicht bindet: einen Wert des Kontexts wie `tick-dt`, einen Namen aus der Show wie ein Control oder den Namen eines Operators. Die Zelle eines solchen `prev` liegt dort, wo der Name definiert ist, wie bei einem `prev` in einem `fn` auf einen äußeren Namen ([[DEFOP-16]]), und es bleibt eine Zelle je Name (kern 4.1 Nr. 3). Sie ist keine Zelle des Operators, und er hat durch sie keinen Zustand ([[DEFOP-19]]). Zwei Operatoren, die `(prev slider 0.0)` lesen, sehen also dasselbe.

`p` hat keinen Zustand, und ein `fn` darf ihn aufrufen. Wo `tick-dt` definiert ist, kennt das Modell nicht, und am `prev` darüber hält es an (Kasten `time-values` in [[60-islands]]):

```fuga clean open=time-values
(defop p [] -> Duration (prev tick-dt (seconds 0.0)))
(let [f (fn [] (p))]
  (f))
```

Ebenso darf ein Startwert ihn aufrufen, und `:pure` schließt ihn nicht aus ([[PREV-09]], [[PURE-16]]):

```fuga clean open=time-values
(defop p [] -> Duration :pure (prev tick-dt (seconds 0.0)))
(let [a (prev a (p))]
  a)
```

Ebenso mit einem Control, das das Modell nicht kennt:

```fuga clean open=library
(defop delta [] -> Float (- slider (prev slider 0.0)))
(let [f (fn [] (delta))]
  (f))
```

Auf den Namen eines Operators legt `prev` keine Zelle des Operators an. Rekursiv ist `q` trotzdem, denn sein Körper benutzt seinen Namen; ohne Zustand ist das nicht E-REKURSION-01 ([[PURE-27]]). Dass der Name eines Operators dort nicht stehen darf (kern 3 Nr. 4), meldet der Prüfer der Typen: Die Zelle ist nach ihrem Startwert ein `Int`, und `q` ist eine Funktion ([[PREV-12]], [[ADR-0063]]):

```fuga finding=E-TYP-05@1
(defop q [] -> Int (prev q 0))
(q)
```

Über einem Ausdruck ohne Namen bleibt es eine Zelle am Ort des `prev`, auch wenn der Ausdruck nur `tick-dt` liest ([[DEFOP-15]]); dann hat `p` Zustand:

```pycon
>>> facts = gather(read('(defop p [] -> Duration (prev (+ tick-dt (seconds 0.0)) (seconds 0.0)))\n(let [f (fn [] (p))]\n  (f))'))
>>> [(x.code, x.line) for x in stateful_call_in_fn(facts)]
[('E-REIN-01', 2)]
```

## Modell

Als Zelle des Operators zählt der Prüfer einen solchen `prev` nicht (`cells_in_body` in [[DEFOP-19]]); auch im Körper eines `fn` im Operator nicht. Wo die Zelle am Ort des Namens liegt, rechnet das Modell nicht: An `tick-dt`, `tick-rate` und `now`, deren Werte es kennt, aber nicht den Ort ihrer Definition, hält es an (Kasten `time-values` in [[60-islands]]), an einem Control und an einem Namen, den das Programm nicht bindet, ebenso (Kasten `library`); der Name eines Operators als Wert in einer Zelle ist `E-TYP-05` ([[PREV-12]]). Weil das Programm unten `tick-dt` liest und der Aufruf `(q)` als nicht klein zählt ([[INCR-18]]), hält das Modell dort auch am Kasten `rates` in [[71-incremental]] an.

```python
def foreign_prevs(defop, facts):
    """The prevs in the body of the defop on a name the body does not bind: no cells of the defop; their cell lies where the name is defined."""
    names = [b for node, b in facts.notes.get('defops', [])]
    return [p for p in facts.notes.get('prevs', []) if lies_in(p.place, defop.path) and p.target is not None
            and (p.target.binding is None or p.target.binding in names or not lies_in(p.target.binding.place, defop.path))]
```

```pycon
>>> facts = gather(read('(defop p [] -> Duration (prev tick-dt (seconds 0.0)))\n(defop q [] -> Int (prev q 0))\n(defop r [(x Int)] -> Int (let [f (fn [] (prev tick-dt (seconds 0.0)))] x))\n(do (p) (q))'))
>>> [len(foreign_prevs(d, facts)) for d in facts.top[:3]], [way_to_cell(d, facts) for d in facts.top[:3]], facts.undetermined
([1, 1, 1], [None, None, None], ['time-values: prev über tick-dt in Zeile 1', 'time-values: prev über tick-dt in Zeile 3', 'rates: ob (q) in Zeile 4 in jedem Tick läuft'])
```
