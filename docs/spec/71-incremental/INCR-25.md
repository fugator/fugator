---
type: rule
id: INCR-25
title: "Fehler bleiben nicht stehen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 18"
implementation: "occurrence und lacked in Report ([[71-incremental]])"
---
# INCR-25 Fehler bleiben nicht stehen

> Fehler bleiben nicht stehen: Worin beim letzten Mal etwas ohne Wert blieb, auch gefangen, das wird beim nächsten Bedarf neu gerechnet.

kern 7 Nr. 18, wörtlich ([[ADR-0085]]). Von Hand, `nf-abschluss.md`, „Durchgespielt“: In `(try (teuer-nativ x) :else ersatz)` scheitert der native Operator an einem Defekt, etwa wenn das GPU-Gerät verloren geht, und ginge danach wieder; `x` ändert sich nicht. Solange etwas darin ohne Wert bleibt, wird bei jedem Bedarf neu gerechnet, und das Ergebnis kehrt von selbst zurück. So kehrt nach einem Defekt von selbst zurück, was wieder geht (`nf-abschluss.md` Punkt 8). Einen solchen Defekt kennt das Modell nicht; es zeigt den Satz an einem `raise`. Hier steht im `fold` ein Platz, den es nicht gibt, und das `catch` fängt ihn: Weder die Liste noch die Zahl ändert sich, und doch rechnet der `fold` in jedem Tick neu. Die Liste selbst hat einen Wert und bleibt stehen:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (+ n (fold 0 [1 7] (fn [a i] (+ a (or-else (catch (at! [5 6] i)) 0))))))')
L L L L  (fold 0 [1 7] (fn [a i] (+ a (or-else (catch (at! [5 6] i)) 0))))
L S S S  [1 7]
```

Ohne den Fehler bleibt er stehen:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (+ n (fold 0 [1 0] (fn [a i] (+ a (or-else (catch (at! [5 6] i)) 0))))))')
L S S S  (fold 0 [1 0] (fn [a i] (+ a (or-else (catch (at! [5 6] i)) 0))))
L S S S  [1 0]
```

Bleibt nur in einem Tick etwas ohne Wert, wird beim nächsten Bedarf noch einmal gerechnet, auch wenn sich danach nichts ändert; mit und ohne Stehenlassen kommt dasselbe heraus:

```pycon
>>> text = """(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 0 (if (= n 3) 5 1))
...       ys [5 6]]
...   (try (sum (for-each [x [1 2]] (* x (at! ys k)))) :else 0))"""
>>> report(text, ticks=6)
L S S S S S  [5 6]
L S L L S S  (sum (for-each [x [1 2]] (* x (at! ys k))))
L S L L S S  (for-each [x [1 2]] (* x (at! ys k)))
L S S S S S  [1 2]
>>> both_runs(text, ticks=6)
([(15, []), (15, []), (0, []), (18, []), (18, []), (18, [])], [(15, []), (15, []), (0, []), (18, []), (18, []), (18, [])])
```
