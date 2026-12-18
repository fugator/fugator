---
type: rule
id: EACH-19
title: "Ausblenden über retain"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "`eval_retain` in [[FADE-43]]; was `retain` liefert und wie lange es ein Element hält, sagen [[FADE-41]] bis [[FADE-48]]"
---
# EACH-19 Ausblenden über `retain`

> Elemente blendet man über `retain` aus.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ausblenden über `retain`.“, mit der Quelle kern 4.5 Nr. 2 (E3). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von kern 4.5 Nr. 2, wörtlich ([[ADR-0052]], Z15). E3 sagt es so: „Ausblenden über Bibliotheks-Operator `retain`.“ Wer Elemente aus dem Ergebnis nehmen will, ohne dass ihr Zustand endet, nimmt `retain`; was er genau tut, gehörte mit den anderen Operatoren auf Listen zu NM. Das Paket Übergänge hat es entschieden ([[ADR-0070]], F3 B): `retain` liefert eine Liste von `Retained` mit den Feldern `value`, `alive` und `weight` ([[FADE-42]], [[FADE-44]]), und das Programm trägt den Zustand mit `for-each … :key`. Das Beispiel hat deshalb die Form des Korpus; `(prev r.value 0)` gibt im ersten Tick 0 je Element und danach den Wert des vorigen Ticks:

```fuga clean value=[0|0|0],[1|2|3],[1|2|3]
(for-each [r (retain [1 2 3] :key (fn [x] x) :for 1.0) :key r.value]
  (prev r.value 0))
```

Das frühere Beispiel, `(for-each [x (retain [1 2 3] (fn [x] (< 1 x)))] (prev x 0))`, hielt am Kasten `library`; heute ist es ein Fehler ([[FADE-46]]).
