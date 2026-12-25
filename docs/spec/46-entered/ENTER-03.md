---
type: rule
id: ENTER-03
title: "Oberste Ebene"
status: decided
source: "kern 4.4 Nr. 4 (E7)"
---
# ENTER-03 Oberste Ebene

> Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume`.

Der Satz geht in der Quelle weiter: "was ein Swap als Eintritt zählt, regelt E16 Regel 6". Das sagen [[ENTER-12]] bis [[ENTER-15]]: Neu eingespielter Code tritt ein, wo er ein neuer Kontext ist ([[ENTER-14]]); ein `(entered?)`, das ein Swap auf die oberste Ebene schreibt, liest ihr Bit und ist nicht wahr ([[ENTER-15]]). Nach `:resume` rechnet eine Island mit ihrem Bit weiter ([[STORE-23]]). Ohne Swap und Neustart ist `(entered?)` auf oberster Ebene nur im ersten Tick wahr.

```fuga clean value=true,false,false
(entered?)
```

```fuga clean value=1,2,2
(if (entered?) 1 2)
```

Nach einem Neustart beginnt `main` neu ([[STORE-21]]), und ihr erster Tick ist wieder ein erster Tick:

```fuga clean value=true,false,true,false
(entered?)
;; === restart 2
```

Auch hinter dem `:key` eines `for-each`, das nur für seine Elemente rechnet ([[EACH-26]]), ist `(entered?)` nach dem ersten Tick nicht mehr wahr, auch wenn der `for-each` bis dahin kein Element hatte. Das Element kommt im zweiten Tick und hat dort und im dritten den Schlüssel 1; es bleibt also dasselbe, und `prev` liest im dritten Tick seinen Wert. Wäre `(entered?)` im zweiten Tick noch wahr, wäre der Schlüssel dort 5, das Element im dritten Tick ein neues, und es ergäbe sich `[0]`:

```fuga clean value=[],[0],[5]
(let [t (+ (prev t 0) 1)]
  (for-each [x (if (< t 2) [] [5]) :key (if (entered?) x 1)]
    (prev x 0)))
```

Der Wert lässt sich festhalten wie jeder andere:

```fuga clean value=false,true,false
(let [e (entered?)]
  (prev e false))
```

## Modell

Die oberste Ebene läuft in jedem Tick. Ihr Bit hält fest, dass sie schon lief; jedes `(entered?)`, das ausgewertet wird, schreibt es. Ein `(entered?)` auf oberster Ebene wird, wenn überhaupt, schon im ersten Tick ausgewertet: Außerhalb jedes Zweigs rechnet alles in jedem Tick außer einem Startwert, dem Körper eines `every-when`, dem eines `fn` oder eines `defop` und dem Ausdruck hinter `:key`. Ein `fn`, ein `defop` und ein `for-each` schreiben das Bit deshalb selbst, wenn sie rechnen, ob jemand danach fragt oder nicht ([[FN-03]], [[52-defop]], [[EACH-02]]). Einen Startwert rechnet ein Leser außerhalb jedes Zweigs zum ersten Mal im ersten Tick ([[PREV-01]]), danach nur nach einem Reset ([[RESET-02]]), und der Körper eines `every-when` läuft dort zum ersten Mal im ersten Tick ([[EVERY-02]]). Ein Reset leert das Bit nie, denn der Ort der obersten Ebene liegt in keinem Körper ([[ENTER-07]]). Im Körper eines `every-when` liest `(entered?)` statt des Bits, was [[ENTER-08]] festhält.

```python
def top_level_runs(run):
    run.fresh[(TOP, ENTRY)] = True


LACKING.append(top_level_runs)                           # what does not compute, for it lacks a value, may read the bit in a later tick (ENTER-02)
```
