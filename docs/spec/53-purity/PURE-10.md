---
type: rule
id: PURE-10
title: "Über einen Aufruf steht der Befund am Aufruf"
status: proposed
decisions:
  - "[[ADR-0042]]"
---
# PURE-10 Über einen Aufruf steht der Befund am Aufruf

> Kommt der Zustand über einen Aufruf, steht der Befund am Aufruf und nennt den Weg, wie nf-abschluss 4 Punkt 8 es für eingeschränktes Lesen sagt: „Der Fehler steht am Aufruf und nennt den Weg.“

Der zweite Satz der Empfehlung zu P2 ([[ADR-0042]]). Direkt steht der Befund in der Zeile der Zelle ([[PURE-34]]). `nf-abschluss.md` Abschnitt 4 Punkt 8 gibt ein Beispiel für den Weg: „`a` ruft `kick` auf; `kick` liest Events von `(port ohr beat)`“. Der Satz nennt den Zustand. Für eine Wirkung und für Gelesenes sagt die Übersicht der kleinen Fragen dasselbe für die Zeile, mit ihrer Empfehlung zu P2: „wo die Zelle, die Wirkung oder das Gelesene entsteht, oder am Aufruf, der dorthin führt“. Dass der Fehler dann den Weg nennt, sagt `nf-abschluss.md` Abschnitt 4 Punkt 8 für Gelesenes.

Direkt steht E-REIN-01 in der Zeile der Zelle:

```fuga finding=E-REIN-01@2
(let [f (fn [x]
          (prev x 0))]
  (f 1))
```

Über einen Aufruf verlangt der Satz E-REIN-01 in Zeile 4 am Aufruf `(zaehler)`, nicht in Zeile 2 an der Zelle, und der Satz der Meldung nennt `zaehler` und die Zelle in Zeile 2:

```fuga finding=E-REIN-01@4
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)]
    n))
(let [f (fn [] (zaehler))]
  (f))
```

Über zwei Aufrufe steht er am ersten, `(stufe)` in Zeile 3, und nennt `stufe`, `zaehler` und die Zelle:

```fuga finding=E-REIN-01@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop stufe [] -> Int (* 2 (zaehler)))
(let [f (fn [] (stufe))]
  (f))
```

Wie viele Befunde ein Aufruf bekommt, der auf mehr als einem Weg zu Zustand führt, sagt der Satz nicht; das Modell gibt ihm einen ([[PURE-57]]).

Liest `(entered?)` das Bit eines Elements, ist offen, ob das Zustand ist ([[NR-57]]), und damit, ob dort ein Befund steht. Unter `:pure` ([[PURE-19]]) hält das Modell daran an, im Körper selbst und über einen Aufruf:

```fuga clean open=NR-57
(defop neu [] -> (List Bool) :pure (for-each [x [1 2]] (entered?)))
(neu)
```

```fuga clean open=NR-57
(defop neu [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(defop rein [] -> (List Bool) :pure (neu))
(rein)
```

Ruft der Körper `frisch` aus [[DEFOP-17]] selbst im Element-Körper auf, ist das Bit Zustand des Operators ([[DEFOP-18]]), und der Befund steht am Aufruf in Zeile 2. Steht dazwischen ein `fn`, liest `frisch` dort, wo der `fn` steht, das Bit des Elements, und das Modell hält an:

```fuga finding=E-REIN-06@2
(defop frisch [] -> Bool (entered?))
(defop d [] -> (List Bool) :pure (for-each [x [1 2]] (frisch)))
(d)
```

```fuga clean open=NR-57
(defop frisch [] -> Bool (entered?))
(defop d [] -> (List Bool) :pure (for-each [x [1 2]] (let [g (fn [] (frisch))] (g))))
(d)
```

## Modell

Im `fn` und im Startwert setzen [[FN-12]], [[FN-13]], [[PREV-09]] und [[DEFOP-18]] den Befund an den Aufruf, mit dem Weg, den der Prüfer ableitet ([[DEFOP-19]], [[DEFOP-17]]). Für den Körper eines Operators, unter `:pure` ([[PURE-19]]) und bei Rekursion ([[PURE-27]]), sammelt der Prüfer die Stellen hier: jede Zelle im Körper und jeden Aufruf im Körper, der zu einer Zelle anderswo führt. Ein Weg, der über den Operator selbst zurückführt, zählt nicht; was er dort fände, steht schon an einer Zelle oder an einem Aufruf des Körpers. Jeder Aufruf steht einmal da ([[PURE-57]]): Führt er zu einer Zelle, mit dem Weg dorthin, sonst als das Bit eines eigenen Zweigs oder Element-Körpers ([[DEFOP-18]]). Ebenso steht er im `fn` ([[FN-12]], [[FN-13]]) und im Startwert ([[PREV-09]]) nur einmal da. Wo eine Stelle nur über das Bit eines Elements Zustand hätte, im Körper selbst oder über einen Aufruf, ist offen, ob sie eine ist ([[NR-57]]), und der Prüfer hält dort an.

```python
def sites_of_state(defop, facts):
    """Where a finding about the state of the defop stands: (line, what), at each cell in its body and once at each call that leads to a cell."""
    sites = [(line, f'{what} in Zeile {line}') for line, what in cells_in_body(defop, facts)]
    for call, callee in operator_calls(facts):
        if lies_in(call.path, defop.path):
            way = way_to_cell(callee, facts, (id(defop),))
            if way is not None:
                sites.append((call.line, way))
            elif bit_of_call(defop, call, callee, facts):
                sites.append((call.line, f'{callee.items[1].text} liest (entered?) in einem eigenen Zweig oder Element-Körper in Zeile {call.line}'))
            elif way_to_element_bit(callee, facts, (id(defop),)) is not None:
                leave_open(facts, 'NR-57', f'ob der Aufruf in Zeile {call.line} im Körper von {defop.items[1].text} Zustand hat: {way_to_element_bit(callee, facts, (id(defop),))}')
    for e in element_bits(defop, facts):
        leave_open(facts, 'NR-57', f'({e.items[0].text}) in Zeile {e.line} liest das Bit eines Elements im Körper von {defop.items[1].text}')
    return sites
```
