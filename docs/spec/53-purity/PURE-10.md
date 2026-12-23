---
type: rule
id: PURE-10
title: "Über einen Aufruf steht der Befund am Aufruf"
status: decided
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

Liest `(entered?)` das Bit eines Elements, hat der Körper des `for-each` Zustand ([[EACH-39]]). Unter `:pure` ([[PURE-19]]) steht der Befund dann am `(entered?)` im Körper selbst und am Aufruf, der dorthin führt:

```fuga finding=E-REIN-06@1
(defop neu [] -> (List Bool) :pure (for-each [x [1 2]] (entered?)))
(neu)
```

```fuga finding=E-REIN-06@2
(defop neu [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(defop rein [] -> (List Bool) :pure (neu))
(rein)
```

Ruft der Körper `frisch` aus [[DEFOP-17]] selbst im Element-Körper auf, ist das Bit Zustand des Operators ([[DEFOP-18]]), und der Befund steht am Aufruf in Zeile 2. Steht dazwischen ein `fn`, liest `frisch` dort, wo der `fn` steht, das Bit des Elements, und der Körper hat Zustand ([[EACH-39]]):

```fuga finding=E-REIN-06@2
(defop frisch [] -> Bool (entered?))
(defop d [] -> (List Bool) :pure (for-each [x [1 2]] (frisch)))
(d)
```

```fuga finding=E-REIN-06@2
(defop frisch [] -> Bool (entered?))
(defop d [] -> (List Bool) :pure (for-each [x [1 2]] (let [g (fn [] (frisch))] (g))))
(d)
```

Auch wo der Name eines Operators, der liest, ohne Aufruf in einem eigenen Zweig steht ([[FN-16]]); der Befund steht am Namen:

```fuga finding=E-REIN-06@3
(defop frisch [] -> Bool (entered?))
(defop d [] -> Bool :pure
  (if true (let [g frisch] (g)) false))
(d)
```

## Modell

Im `fn` und im Startwert setzen [[FN-12]], [[FN-13]], [[PREV-09]] und [[DEFOP-18]] den Befund an den Aufruf, mit dem Weg, den der Prüfer ableitet ([[DEFOP-19]], [[DEFOP-17]]). Für den Körper eines Operators, unter `:pure` ([[PURE-19]]) und bei Rekursion ([[PURE-27]]), sammelt der Prüfer die Stellen hier: jede Zelle im Körper und jeden Aufruf im Körper, der zu einer Zelle anderswo führt. Ein Weg, der über den Operator selbst zurückführt, zählt nicht; was er dort fände, steht schon an einer Zelle oder an einem Aufruf des Körpers. Jeder Aufruf steht einmal da ([[PURE-57]]): Führt er zu einer Zelle, mit dem Weg dorthin, sonst als das Bit eines eigenen Zweigs oder Element-Körpers ([[DEFOP-18]]). Ebenso steht er im `fn` ([[FN-12]], [[FN-13]]) und im Startwert ([[PREV-09]]) nur einmal da. Das Bit eines Elements, das ein Körper liest, ist eine Zelle wie die anderen ([[EACH-39]], [[DEFOP-19]]).

```python
def sites_of_state(defop, facts):
    """Where a finding about the state of the defop stands: (line, what), at each cell in its body and once at each call that leads to a cell."""
    sites = [(line, f'{what} in Zeile {line}') for line, what in cells_in_body(defop, facts)]
    for call, callee in calls_and_names(facts):
        if lies_in(call.path, defop.path):
            way = way_to_cell(callee, facts, (id(defop),))
            if way is not None:
                sites.append((call.line, way))
            elif bit_of_call(defop, call, callee, facts):
                sites.append((call.line, f'{callee.items[1].text} liest (entered?) in einem eigenen Zweig oder Element-Körper in Zeile {call.line}'))
    return sites
```
