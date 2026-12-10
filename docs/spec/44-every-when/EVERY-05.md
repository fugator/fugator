---
type: rule
id: EVERY-05
title: "Erneuter Eintritt"
status: proposed
decisions:
  - "[[ADR-0029]]"
implementation: "in EVERY-02: Erste Aktivierung heißt dort leere Zelle, und die Zelle friert mit ihrem Zweig ein (PREV-03)"
---
# EVERY-05 Erneuter Eintritt

> Ein erneuter Eintritt in einen Zweig macht die Aktivierung eines `every-when` in ihm nicht zur ersten.

Zur ersten wird eine Aktivierung nur, wenn der Lauf-Zustand fehlt: beim ersten Mal und nach einem Reset, auch einem, der den Zweig traf, während er eingefroren war (Beispiel in [[NR-18]]). Sonst läuft der Körper nach dem Eintritt erst wieder, wenn `c` wahr ist. Im Beispiel läuft der Zweig in jedem zweiten Tick; der Körper läuft beim ersten Mal (Tick 2) und danach nicht mehr:

```fuga clean value=0,2,0,2,0
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (if an (every-when false t) 0))
```

Ist `c` wahr, läuft der Körper in jedem Tick, in dem der Zweig läuft, und in keinem anderen. Das ergibt jede Lesart:

```fuga clean value=0,2,0,4,0
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (if an (every-when true t) 0))
```

## Warum diese Lesart

So begründet lag der Satz als Auslegung von "erste Aktivierung" in [[EVERY-02]] nach E5 und E14 vor (`korpus/befunde.md`), bis [[ADR-0029]] ihn entschied.

E5 gebraucht das Wort für eine Zelle ohne vorigen Wert: "Eine Zelle pro Name. Sie weiß, ob es einen vorigen Wert gibt. Fehlt er (erste Aktivierung, nach Reset), nimmt der Leser seinen Startwert, der dann berechnet wird." Der gehaltene Wert eines `every-when` ist eine solche Zelle (E16 Regel 1: "gehaltener Wert von `every-when`"), er gehört zum umgebenden Kontext ([[EVERY-03]]), und was in einem Zweig definiert ist, friert mit ihm ein ([[PREV-03]]). Kehrt der Zweig zurück, hat die Zelle ihren vorigen Wert noch. Dazu passt kern 7 Nr. 10: "`if`, `match` und `hold-when` sind Pause (die Zeit steht)". Nach einer Pause geht es weiter wie im nächsten Tick, und dort läuft der Körper nur mit `c` wahr.

Dasselbe setzen zwei Sätze über `(entered?)` voraus. kern 4.4 Nr. 3: "In einem langsameren Kontext gilt der Eintritt bis zur nächsten Aktivierung des Lesers", und E14: "`(entered?)` ist durchsichtig und gehalten bis zum nächsten Lauf". Einen Eintritt bis zum nächsten Lauf festzuhalten, braucht es nur, wenn der Körper nicht bei jedem Eintritt läuft.

Dagegen spricht, dass kern 4.4 Nr. 1 das Wort für jeden Eintritt gebraucht: `(entered?)` ist "wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war". So gelesen wäre jeder Eintritt eine erste Aktivierung. Der Körper liefe dann bei jedem Eintritt, das erste Beispiel ergäbe 0,2,0,4,0, und der gehaltene Wert spielte nach einer Pause keine Rolle mehr.
