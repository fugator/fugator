---
type: rule
id: DEFOP-19
title: "Wann ein Operator Zustand hat"
status: proposed
source: "kern 3 Nr. 1"
---
# DEFOP-19 Wann ein Operator Zustand hat

> Ob ein Operator Zustand hat, leitet der Compiler ab: Er hat Zustand, wenn in seinem Körper eine Zelle entsteht (`prev` auf eigene Namen, `every-when`, `(entered?)` in einem eigenen Zweig, `for-each` mit Zustand im Körper, nativer Zustand) oder wenn er einen Operator mit Zustand aufruft.

Der zweite Satz von kern 3 Nr. 1; den ersten trägt [[DEFOP-02]], und Z16 von [[ADR-0042]] macht jeden entschiedenen Satz aus kern 3 Nr. 1 zu einer Regel. Was eine Zelle anlegt, zählt [[PURE-01]] auf, ein `prev` über einem Ausdruck ohne Namen eingeschlossen ([[DEFOP-15]]). Eigene Namen sind alle, die im Körper gebunden werden: die Parameter, die Namen eines `let` und die Parameter eines `fn` im Körper; andere Namen sieht der Körper nicht außer den Operatoren auf oberster Ebene ([[DEFOP-02]]). Was ein `fn` im Körper an Zellen anlegt, entsteht im Körper des Operators: Nach [[DEFOP-16]] gehört die Zelle eines Namens des Operators dem Operator, und nach [[PURE-33]] verletzt auch die Zelle, die ein `fn` auf seinen eigenen Parameter anlegt, das `:pure` des Operators, in dem er steht. Ob ein Operator Zustand hat, zeigt sich, wo Reinheit verlangt ist: Ein `fn` darf ihn nicht aufrufen ([[FN-13]]), ein Startwert auch nicht ([[PREV-09]]).

Ein `prev` auf einen Parameter:

```fuga finding=E-REIN-01@2
(defop vorher [(x Int)] -> Int (prev x 0))
(let [f (fn [] (vorher 1))]
  (f))
```

Ein `every-when`, hier im Startwert eines `prev`:

```fuga finding=E-REIN-05@2
(defop halte [(c Bool) (x Int)] -> Int (every-when c x))
(let [a (prev a (halte true 1))]
  a)
```

`(entered?)` in einem eigenen Zweig:

```fuga finding=E-REIN-01@2
(defop d [(c Bool)] -> Bool (if c (entered?) false))
(let [f (fn [] (d true))]
  (f))
```

Ein Aufruf eines Operators mit Zustand, hier von `zaehler`; der Befund steht am Aufruf von `weiter` in Zeile 3 ([[PURE-10]]):

```fuga finding=E-REIN-01@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop weiter [] -> Int (+ (zaehler) 1))
(let [f (fn [] (weiter))]
  (f))
```

Eine Zelle, die ein `fn` im Körper auf seinen eigenen Parameter anlegt: Der `fn` bekommt dafür E-REIN-01 in Zeile 2 ([[FN-02]]), und `d` hat Zustand, also auch der Aufruf `(d 1)` im `fn` in Zeile 3 ([[FN-13]]):

```fuga finding=E-REIN-01@2,E-REIN-01@3
(defop d [(x Int)] -> Int
  (let [g (fn [y] (prev y 0))] (g x)))
(let [f (fn [] (d 1))]
  (f))
```

Ohne Zelle und ohne Aufruf eines Operators mit Zustand hat er keinen Zustand, und ein `fn` darf ihn aufrufen:

```fuga clean value=4
(defop d [(x Int)] -> Int (let [y (* x 2)] y))
(let [f (fn [] (d 2))]
  (f))
```

Ebenso, wenn er `(entered?)` nur liest ([[DEFOP-17]]); was dann gilt, wenn ein Zweig ihn aufruft, sagt [[DEFOP-18]]. `for-each` und nativen Zustand kennt das Modell nicht (Kasten `library` in [[20-expressions]]); die Beispiele dazu stehen in [[PURE-01]].

## Modell

Der Prüfer leitet es am Text ab, auch in Zweigen, die nie laufen ([[PURE-07]]), und durch die Aufrufe im Körper hindurch. Ob ein `prev` auf einen Namen, den der Körper nicht bindet, eine Zelle des Operators ist, ist offen ([[NR-64]]): auf einen Namen, den das Programm nicht bindet, wie `tick-dt`, oder auf den Namen eines Operators. Dort hält der Prüfer an; als Zelle zählt er einen solchen `prev` nicht, und einen Befund, der an der Antwort hinge, gibt er nicht. Der Weg zur Zelle nennt die Operatoren, durch die er geht, und die Zelle; einer, dessen Weg über einen Operator in `seen` ginge, zählt nicht. Was ein Operator an der Stelle seines Aufrufs liest, leitet [[DEFOP-17]] ab, und beides gibt der Prüfer an jedem Aufruf weiter (`DERIVED` in [[20-expressions]]).

```python
def foreign_prevs(defop, facts):
    """The prevs in the body of the defop on a name the body does not bind: whether they are cells is open (NR-64)."""
    names = [b for node, b in facts.notes.get('defops', [])]
    return [p for p in facts.notes.get('prevs', []) if lies_in(p.place, defop.path) and p.target is not None
            and (p.target.binding is None or p.target.binding in names or not lies_in(p.target.binding.place, defop.path))]


def cells_in_body(defop, facts):
    """Where a cell arises in the body of the defop by a form there: (line, what)."""
    foreign = foreign_prevs(defop, facts)
    cells = [(p.line, 'prev') for p in facts.notes.get('prevs', []) if lies_in(p.place, defop.path) and not p.unclear
             and p not in foreign]
    cells += [(w.line, 'every-when') for w in facts.notes.get('every-whens', []) if lies_in(w.path, defop.path)]
    cells += [(e.line, '(entered?) in einem eigenen Zweig') for e in facts.notes.get('entered', [])
              if lies_in(e.path, defop.path) and branch_between(defop, e, facts)]
    return cells


def own_cells(defop, facts):
    """Where a cell arises in the body of the defop: (line, what), the bits of its calls in own branches included."""
    return cells_in_body(defop, facts) + bits_of_calls(defop, facts)


def way_to_cell(defop, facts, seen=()):
    """The way from the defop to a cell, as a text; None if it has no state."""
    if id(defop) in seen:
        return None
    name, cells = defop.items[1].text, own_cells(defop, facts)
    if cells:
        return f'{name}: {cells[0][1]} in Zeile {cells[0][0]}'
    for call, callee in operator_calls(facts):
        if lies_in(call.path, defop.path):
            rest = way_to_cell(callee, facts, seen + (id(defop),))
            if rest is not None:
                return f'{name}, {rest}'
    return None


def derive(facts):
    return [(call, way_to_cell(callee, facts), reads_at_call(callee, facts)) for call, callee in operator_calls(facts)]


def foreign_cells(facts):
    """Where the checker stops: a prev in the body of a defop on a name the body does not bind (NR-64)."""
    for node, b in facts.notes.get('defops', []):
        for p in foreign_prevs(node, facts):
            leave_open(facts, 'NR-64', f'prev in Zeile {p.line} im Körper von {b.name} steht auf {p.target.name}, das der Körper nicht bindet')


DERIVED.append(derive)
AFTER.append(foreign_cells)
```

Der Weg zur Zelle nennt die Operatoren, durch die er geht, und die Zelle. An einem `prev` auf `tick-dt` oder auf den Namen eines Operators hält der Prüfer an ([[NR-64]]):

```pycon
>>> facts = gather(read('(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))\n(defop weiter [] -> Int (zaehler))\n(weiter)'))
>>> way_to_cell(facts.top[1], facts)
'weiter, zaehler: prev in Zeile 1'
>>> facts = gather(read('(defop p [] -> Float (prev tick-dt 0.0))\n(defop q [] -> Int (prev q 0))\n(+ (p) (q))'))
>>> facts.undetermined
['NR-64: prev in Zeile 1 im Körper von p steht auf tick-dt, das der Körper nicht bindet', 'NR-64: prev in Zeile 2 im Körper von q steht auf q, das der Körper nicht bindet']
```
