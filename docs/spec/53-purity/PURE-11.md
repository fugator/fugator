---
type: rule
id: PURE-11
title: "Delegates eingebauter Operatoren bekommen die Codes des fn"
status: decided
diagnostic: E-REIN-01
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
implementation: "kein eigener Code für `filter`, `fold`, `iterate` und die Slots von `draw`: Ihre Delegates sind `fn`, und [[FN-02]] gibt jedem `fn` die Codes; für den Ort steht der Kasten `pure-places` in [[53-purity]]"
---
# PURE-11 Delegates eingebauter Operatoren bekommen die Codes des `fn`

> Die Slots von `draw` und die Delegates von `filter`, `fold` und `iterate` bekommen die Codes des `fn`, wie 9.1 sagt.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Slots von `draw` und die Delegates von `filter`, `fold` und `iterate`: die Codes des `fn`, wie 9.1 sagt.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der erste Satz im sechsten Punkt der Liste zu P1 ([[ADR-0042]]). `kern.md` 9.1 nennt für jeden Delegate „kein eigener Zustand, kein `send`“ mit E-REIN-01 und E-REIN-02, und 5.3 Nr. 1: „Der Delegate ist rein“. Für `(entered?)` in einem eigenen Zweig eines Delegates erwartet F50 der Probe noch E-REIN-04; [[ADR-0032]] hat für den `fn` E-REIN-01 entschieden, und dieser Satz gibt dem Delegate von `fold` dieselben Codes.

Im Delegate von `fold` verlangt der Satz E-REIN-01 in Zeile 2, und das Modell meldet es:

```fuga finding=E-REIN-01@2
(let [xs (list 1 2 3)]
  (fold 0 xs (fn [acc x] (+ acc (prev x 0)))))
```

Im Slot `:fragment` von `draw` ebenso ([[ADR-0094]]):

```fuga finding=E-REIN-01@2 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
  :fragment (fn [f i] (rgb (prev f.x 0.0) 0.0 0.0)))
```

Ein Delegate, der nur rechnet, bleibt sauber:

```fuga clean value=6
(fold 0 (list 1 2 3) (fn [acc x] (+ acc x)))
```

F50 aus der Probe ohne seine Kopfzeilen; der Satz verlangt E-REIN-01 in Zeile 2:

```fuga
(let [xs (list 1.0 2.0)
      s  (fold 0.0 xs (fn [acc x] (if (> x 1.5) (if (entered?) (+ acc 10.0) (+ acc x)) acc)))]
  (output main (fill (rel 1.0) s)))
```

Das Modell meldet E-REIN-01 in Zeile 2. `fill` kennt es nicht (Kasten `library` in [[20-expressions]]), `output` auch nicht (Kasten `outputs` in [[62-effects]]), und an ihnen hält es dazu an; ein Beispiel der Sprache kann nicht beides zugleich erwarten, darum hier der Prüfer selbst mit der Regel aus [[FN-02]]:

```pycon
>>> f50 = '''(let [xs (list 1.0 2.0)
...       s  (fold 0.0 xs (fn [acc x] (if (> x 1.5) (if (entered?) (+ acc 10.0) (+ acc x)) acc)))]
...   (output main (fill (rel 1.0) s)))'''
>>> facts = gather(read(f50))
>>> [(f.code, f.line) for f in RULES['FN-02'](facts)], [u.split(':')[0] for u in facts.undetermined]
([('E-REIN-01', 2)], ['library', 'outputs'])
```

Seit das Modell `fold` kennt ([[ADR-0052]]), meldet der Treiber des Korpus diesen Fehler auch in der Datei der Probe, dort in Zeile 8. [[ADR-0042]] hält darum unter `expects` fest, dass F50 dort E-REIN-01 nach diesem Satz bekommt, wie [[ADR-0037]] es vorsieht.
