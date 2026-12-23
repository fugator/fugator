---
type: rule
id: ENTER-06
title: "Ein Reset um einen Kontext"
status: decided
source: "kern 4.4 Nr. 3 (E7)"
implementation: "kein eigener Code. Das Bit eines Kontexts liegt am Ort seines Zweigs (ENTER-04), ebenso, was ENTER-08 für ihn festhält; `eval_reset_when` (RESET-02) nimmt im Tick mit `c` wahr jede Zelle aus dem Lauf, deren Ort im Körper liegt"
---
# ENTER-06 Ein Reset um einen Kontext

> Ein `reset-when` um einen Kontext löscht dessen Vorgeschichte;

So beginnt der Satz in kern 4.4 Nr. 3; was innerhalb eines Kontexts gilt, sagt sein zweiter Teil ([[ENTER-07]]). Die Vorgeschichte eines Kontexts ist, was sein Bit festhält: ob er bei der vorigen Aktivierung des umgebenden Kontexts aktiv war ([[ENTER-01]], [[ENTER-04]]). Das Bit gehört dem umgebenden Kontext, und der kann außerhalb des Körpers liegen. Der Satz sagt, dass der Reset es trotzdem löscht, sobald der Kontext selbst im Körper liegt. Eine Ausnahme macht der Zweig eines `bypass` ([[BYPASS-09]]).

Gelöscht wird in einem Tick mit `c` wahr, wie aller Zustand im Körper ([[RESET-02]]), und E7 setzt hinzu: "(danach Eintritt)". Läuft der Kontext im Tick des Resets, tritt er schon in diesem Tick ein. Dasselbe hat [[ADR-0029]] für den Lauf-Zustand eines `every-when` entschieden ([[EVERY-06]]): Im Tick des Resets ist dessen Aktivierung die erste. Die andere Lesart ließe den Kontext erst im Tick nach dem Reset eintreten, so wie E14 es für den Körper eines `every-when` sagte ("`reset-when` außen lässt den Körper im nächsten Tick laufen"), bis ADR-0029 das für `every-when` ersetzte. Das zweite Beispiel unten ergäbe dann `true,false,false,true`.

Löst der Reset in jedem Tick aus, tritt der Zweig in jedem Tick ein. Ohne `reset-when` ergäbe sich `true,false,false`:

```fuga clean value=true,true,true
(reset-when true
  (if true (entered?) false))
```

Ein Reset im dritten Tick. Der Zweig tritt in diesem Tick wieder ein, im vierten nicht mehr:

```fuga clean value=true,false,true,false
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (if true (entered?) false)))
```

Gelöscht wird auch die Vorgeschichte eines Kontexts, der gerade eingefroren ist, wie aller Zustand im Körper. Im Beispiel pausiert der äußere Zweig im dritten Tick, und der Reset trifft den inneren, während er steht. Im vierten Tick tritt der innere deshalb ein. Ohne Reset ergäbe sich dort `false`, wie im Beispiel von [[ENTER-04]]:

```fuga clean value=true,false,false,true
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (reset-when (= t 3)
    (if an
        (if true (entered?) false)
        false)))
```

Steht im Kontext ein `every-when`, läuft dessen Körper im Tick des Resets ([[EVERY-06]]) und sieht den Eintritt ([[ENTER-08]]). Ohne `reset-when` ergäbe sich 1, 1, 1, 1:

```fuga clean value=1,1,3,3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (if true
        (every-when false (if (entered?) t 0))
        0)))
```

Ein `reset-when`, das nicht um den Kontext steht, sondern in ihm, löscht nichts davon ([[ENTER-07]]).
