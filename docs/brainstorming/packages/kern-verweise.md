# Kern-Verweise: Sätze, die entschiedene Regeln mit anderen Worten tragen

Paket Kern-Verweise, [Issue #217](https://github.com/fugator/fugator/issues/217). Stand vor der ersten Karte: 15.12.2026, geprüft an `main` bei 208e4a1 und am Zweig von Pull Request 191 (Typen, Records und `match`) bei 7ed9da4. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Der Koordinator schlug Johannes am 15.12.2026 um 11:24:59 UTC im Projekt-Chat vor, als ersten Schritt die Sätze von `kern.md` nachzutragen, deren Inhalt schon entschieden ist: „Nachträge zu Islands und Schreibweise (etwa 10): `defisland`, `send`, `_` als Loch, zwei Arten von Uhren, Controls als Ports von `show`. Das ist meist schon entschieden, es fehlt nur der Verweis auf den Kern-Satz. Der billigste Gewinn.“ und „Sammlungen-Nachtrag (5)“. Um 11:27:07 UTC fragte er: „Soll ich die Verweise jetzt schon vorbereiten lassen, also nur das Doc ohne Modell?“ Johannes antwortete um 11:27:45 UTC: „ja“. Dieses Dokument ist das Doc; es enthält keinen Code, und kein Modell-Code ist geplant.

**Ergebnis.** Ich habe jeden der 44 nummerierten Sätze von `kern.md`, die nach Pull Request 191 noch ohne Regel sind, Teil für Teil gegen die Regeln gehalten. Bei 14 Sätzen tragen Regeln mit dem Status `decided` oder `proposed` jeden Teil, nur mit anderen Worten. Acht davon standen auf der Liste des Koordinators; sechs habe ich dazu gefunden: kern 6.1 Nr. 2 bis 4 und 6.3 Nr. 2 (was er als Paket „GPU-Platzierung“ führte) und kern 6.4 Nr. 3 und 4 (aus „Zeichnen“). Bei acht weiteren tragen Regeln nur einen Teil, darunter vier seiner Liste: kern 2 Nr. 8, 2 Nr. 11, 2 Nr. 13 und 4.4 Nr. 2. Bei zwei Sätzen seiner Liste fehlt der Inhalt: kern 7 Nr. 5 und 7 Nr. 11 (Abschnitt „Nicht in diesem Paket“).

| Stand | Sätze mit Regel | ohne |
| --- | --- | --- |
| `main` bei 208e4a1 | 54 von 110 (42 mit „kern X Nr. N“, 12 über ihre Quellen) | 56 |
| mit Pull Request 191 | 66 (48 und 18) | 44 |
| dazu die 14 ganz getragenen Sätze (Karte 1 A, Karte 2 A) | 80 | 30 |
| dazu die acht zum Teil getragenen (Karte 2 B) | 88 | 22 |

**Was „nur der Verweis fehlt“ heißt.** `python model/spec.py sources` zählt einen Satz auf drei Wegen ([[ADR-0072]]). Keiner trifft diese Sätze heute:

1. Eine Notiz hat den `source` „kern X Nr. N“. Das zählt bei jeder Notiz, auch bei einer Lesart oder einer Frage: „mit „kern X Nr. N“ zählen sie wie bisher“ (ADR-0072, „Zu Satz 1“). An einer Regel, Zusage oder Annahme mit `decided` oder `proposed` verlangt `check` dann, dass ihr Wortlaut Wort für Wort in diesem Satz steht ([[conventions]], „Was geprüft wird“, Punkt 5). Bei den Regeln, die diese Sätze tragen, steht er dort nicht; stünde er, zählte der Satz schon über den dritten Weg. Den `source` einer entschiedenen Regel zu ändern, gibt `risk` außerdem die Klasse C („source of a decided note changed“). Ohne Entscheidung offen ist dieser Weg nur für eine neue Notiz: eine Regel im Wortlaut von kern oder eine Lesart, deren Wortlaut `check` nicht prüft. Das ist Antwort C der Karte 1.
2. Der Satz nennt in seinen Klammern eine Quelle mit Nummer, etwa „E9 Regel 11“, und eine Regel nennt dieselbe (ADR-0072 Satz 1). Diese Sätze nennen dort nur Texte ohne Nummer einer Regel, etwa „(E3)“, „(W7)“, „(E12)“ oder „(W5, E15)“, und ADR-0072 hat entschieden: „Ein Text ohne Nummer, wie „(W7)“ oder „(E10)“, zählt nichts: Er sagt nicht, welche Regel des Texts zu welchem Satz gehört, denn kern 6.1 nennt in allen vier Sätzen nur „W7“.“ („Zu Satz 1“).
3. Der Wortlaut einer Regel steht wörtlich im Satz (ADR-0072 Satz 1). Mehrere Pakete haben aber gerade den Wortlaut der Befunde gewählt, wo kern anders lautet: [[ADR-0056]] unter Z1: „Wo kern anders lautet als E13, E14 oder E15, wird deren Wortlaut die Regel.“; [[ADR-0052]] unter Z15: „kern 4.5 Nr. 1 bis 5, wo kern anders lautet mit dem Wortlaut von E3.“ So will es auch die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“

Ein Eintrag unter `errata` ([[ADR-0044]]) hilft nicht: Er berichtigt einen Tippfehler oder einen falschen Verweis im Text einer versiegelten Entscheidung, und in [[ADR-0052]], [[ADR-0056]] und [[ADR-0058]] ist nichts falsch; Regeln haben kein Siegel. `kern.md` selbst bleibt, wie es ist: „Die Dateien unter `brainstorming/` bleiben, wie sie sind.“ ([[conventions]], „Übergang“). Wie solche Sätze zählen, ist darum eine Wahl (Karte 1), und welche Sätze dazugehören, auch (Karte 2).

**Zusagen.** Keine Antwort ändert eine Regel, ein Beispiel, eine Zusage oder ein Urteil des Modells. Anders werden die Zahlen von `sources` und `gaps`; unter Antwort C der Karte 1 kommen neue Notizen dazu. Die Antworten A und D der Karte 1 ändern keine Notiz unter `docs/spec/`, Antwort B nur Eigenschaften.

**So liest du es.** Zwei Karten: wie ein solcher Satz zählt, und ob ein Satz zählt, den Regeln nur zum Teil tragen. Die Sätze selbst bekommen keine Karte; jeder steht unten mit dem kern-Satz, den Regeln, die ihn tragen, dem, was sie nicht tragen, und wo entschiedener Text die Zuordnung schon nennt. Dein Merge des Pull Requests entscheidet die Liste, Eintrag für Eintrag (ADR-0047 Satz 4).

## Einteilung: welche Punkte eine Karte bekommen

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | Wie zählt ein kern-Satz, den entschiedene Regeln mit anderen Worten tragen? | Wurzel: Die Antwort trägt jeden Eintrag. Konflikt: Jede Antwort, die zählt, ändert, was entschiedener Text über die Zahlen von `sources` und `gaps` sagt | [[ADR-0072]] „Zu Satz 2“: „Die letzte Zeile nennt beide Zahlen und den Rest“ (A macht drei daraus); „Folgen“: „`gaps` zählt einen Satz nur dann als ohne Regel, wenn er weder eine Regel „kern X Nr. N“ hat noch eine über seine Quellen.“ (A und B fügen einen Weg hinzu); die Antwort der Karte: „kern 6.4 (draw) bleibt 0“ (A, B und C zählen 6.4 Nr. 3 und 4); [[ADR-0052]] „Folgen“: „`python model/spec.py sources` zählt kern 4.5 Nr. 1 und Nr. 4 und 5.3 Nr. 2 weiter als Sätze ohne Regel“ (A, B und C zählen sie); [[ADR-0056]] Z1 und [[ADR-0052]] Z15 (C stellt neben ihre Regeln Regeln im Wortlaut von kern) |
| 2 | Kommt ein Satz auf die Liste, den Regeln nur zum Teil tragen? | Zweifel: [[ISLAND-34]] zählt mit „kern 7 Nr. 12, erster Satz“ schon heute einen Teil; „Übergang“ verlangt für einen Abschnitt alle Sätze „als Regel“ | [[conventions]], „Übergang“; [[ADR-0072]] Gegenposition 2 und „Beleg“ (was als Regel zählt, entscheidet eine neue Entscheidung) |

Die Texte unter „berührt“ bleiben, wie sie sind; die Entscheidungen darunter sind versiegelt. Ändert eine neue Entscheidung nur einen Teil einer früheren, „bleibt die frühere `decided`“ ([[conventions]], „Der Weg einer Entscheidung“, Punkt 5). ADR-0078 nennt dann jede dieser Aussagen und was nun statt ihrer gilt.

Ohne Karte bleiben die Einträge der Liste, je Satz wie unten. Bei sieben der 14 ganz getragenen Sätze nennt entschiedener Text die Zuordnung schon, für alle oder einige ihrer Regeln (Spalte „schon entschieden“); bei den übrigen tragen entschiedene Regeln den Inhalt, und ihre Notizen oder Entscheidungen zitieren den Satz meist als ihren Anlass. Keine Zuordnung ändert, was eine Regel sagt.

Vor der ersten Karte hat ein Review mit frischem Kontext jeden Punkt gegen den entschiedenen Text gehalten (ADR-0047 Satz 3); was es fand und wie es eingearbeitet ist, steht im Pull Request.

## Karte 1: Wie zählt ein kern-Satz, den entschiedene Regeln mit anderen Worten tragen?

**Warum es offen ist.** [[conventions]] sagt über `sources`: „welche nummerierten Sätze von `brainstorming/kern.md` schon eine Regel haben, mit „kern X Nr. N“ als Quelle; in einer eigenen Spalte auch, welche weiteren eine über ihre Quellen haben“, und unter „Übergang“: „`kern.md` wird abschnittsweise abgelöst, wenn alle Sätze eines Abschnitts als Regel stehen.“ [[ADR-0072]] hat die zwei Wege über die Quellen entschieden und eine dritte Möglichkeit verworfen, „Die Regeln nennen kern statt der Texte, aus denen sie kommen“: „für die Sätze, deren Wortlaut nicht in kern steht, hülfe es nicht“ (Gegenposition 3). [[ADR-0052]] nennt die Lücke unter „Folgen“ selbst: „`python model/spec.py sources` zählt kern 4.5 Nr. 1 und Nr. 4 und 5.3 Nr. 2 weiter als Sätze ohne Regel: Ihre Regeln [[EACH-12]], [[EACH-30]] und [[COLL-31]] tragen den Wortlaut der Befunde E3 und E2, wo kern anders lautet, und `sources` zählt nur Quellen der Form „kern X Nr. Y“.“ Kein Text sagt, wie ein solcher Satz zählt.

Die Zahlen unten gelten für die 14 ganz getragenen Sätze (Karte 2 A), gerechnet auf dem Zweig von Pull Request 191; unter Karte 2 B stehen sie dort.

### A: Die Entscheidung nennt die Sätze und ihre Regeln (empfohlen)

Eine Entscheidung trägt eine Liste: je Eintrag ein kern-Satz und die Regeln, die ihn tragen. `sources` liest die Listen entschiedener Entscheidungen und zählt diese Sätze in einer eigenen Spalte. Die erste Liste ist die dieses Pakets, in ADR-0078. Vorgeschlagene Sätze (Bereich `tooling`, wie [[ADR-0072]]):

> 1. Eine entschiedene Entscheidung kann unter der Eigenschaft `covers` nummerierte Sätze von `kern.md` nennen, jeden mit den Regeln, die ihn tragen.
> 2. `python model/spec.py sources` zählt einen Satz auch, den ein solcher Eintrag nennt, in einer eigenen Spalte, und `gaps` zählt ihn dann nicht als Satz ohne Regel.
> 3. `check` meldet einen Eintrag, dessen Satz es in `kern.md` nicht gibt oder der eine Notiz nennt, die keine Regel, Zusage oder Annahme mit dem Status `decided` oder `proposed` ist.

Zu Satz 1: Ein Eintrag hat die Form `"kern X Nr. N [[REGEL]] [[REGEL]] …"`, ein Eintrag je Zeile, wie unter `expects` ([[ADR-0037]]). Er zählt nur an einer Entscheidung mit dem Status `decided`; an einer anderen zählt er nicht, wie bei `expects`, und `check` prüft ihn trotzdem. Die Eigenschaft liegt außerhalb des Siegels, wie `errata`; eine Änderung an ihr gibt `risk` die Klasse C („the properties of a decided decision changed“), so dass nur Johannes' Merge eine Liste ändert. Fällt eine genannte Regel später weg oder wird sie zur Lesart, meldet `check` den Eintrag, und eine neue Entscheidung ändert die Liste.

Zu Satz 2: Gezählt wird nur ein Eintrag, den `check` nicht meldet. Ein Satz, der schon über „kern X Nr. N“ oder über seine Quellen zählt, zählt nur dort, nicht ein zweites Mal (wie bei ADR-0072); nennen ihn zwei Einträge, zählt er einmal. Die Spalte heißt „through a decision“ und steht zwischen „through its sources“ und „without a rule“; die letzte Zeile nennt alle drei Zahlen und den Rest. Für den „Übergang“ steht ein so gezählter Satz als Regel.

Zu Satz 3: Gemeldet werden auch ein Eintrag ohne diese Form, einer ohne Regel und derselbe Satz zweimal in einer Entscheidung. Eine Lesart (`interpretation`), eine Frage und ein Kasten tragen keinen Satz, wie bei ADR-0072. Was `check` nicht prüfen kann: ob die Regeln den Satz wirklich tragen. Das steht in der Entscheidung, Eintrag für Eintrag, und entscheidet dein Merge.

Beispiele, von Hand aus den Sätzen und den Zahlen des Zweigs von Pull Request 191 gerechnet:

```yaml
covers:
  - "kern 4.5 Nr. 1 [[EACH-12]]"
  - "kern 6.1 Nr. 3 [[GPU-11]]"
  - "kern 7 Nr. 1 [[ISLAND-18]]"
```

| Fall | Ergebnis |
| --- | --- |
| ADR-0078 mit seinen 14 Einträgen, entschieden | `sources`: Zeile `\| 6.1 \| 4 \| 0 \| 1 \| 3 \|  \|`, letzte Zeile „48 of 110 numbered sentences have a rule, 18 more through the sources they name, 14 more through a decision; 30 have none.“; `gaps`: „30 of 110 numbered sentences of kern.md have no rule yet“ |
| dieselbe Liste an einer Entscheidung mit `status: proposed` | zählt nichts; die Spalte bleibt 0 |
| Eintrag `"kern 7 Nr. 21 [[ISLAND-18]]"` (kern 7 hat 20 Sätze) | `check` meldet den Eintrag |
| Eintrag `"kern 7 Nr. 11 [[NR-75]]"` | `check` meldet ihn: [[NR-75]] ist eine Frage |
| Eintrag `"kern 2 Nr. 9 [[EFFECT-19]]"` | `check` meldet ihn: [[EFFECT-19]] ist eine Lesart |
| Eintrag `"kern 6.2 Nr. 6 [[RASTER-57]]"` (zählt schon über „E9 Regel 11“) | zählt nur in der Spalte „through its sources“ |

### B: An jeder Regel, die einen Satz trägt, steht der Satz

Jede tragende Regel bekommt eine neue Eigenschaft, etwa `covers: "kern 7 Nr. 8"`, außerhalb von `source`, so dass der Wortlaut-Check sie nicht liest. `sources` zählt einen Satz, den eine Regel mit `decided` oder `proposed` so nennt, wie einen mit „kern X Nr. N“. Am Werkzeug ändert sich dasselbe wie unter A, nur liest es die Eigenschaft an den Regeln.

Beispiel: [[PORT-25]] bekommt `covers: "kern 7 Nr. 8"`. `sources`: „62 of 110 numbered sentences have a rule, 18 more through the sources they name; 30 have none.“ An einer entschiedenen Regel gibt `risk` einer neuen Eigenschaft die Klasse A; das Werkzeug ist Klasse B.

Wer eine Regel liest, sieht den kern-Satz bei ihr. Dafür ändern sich 30 Regeln in acht Kapiteln, darunter [[48-for-each]] und [[64-collections]], in denen die Pakete Übergänge und Restfragen bauen werden, und der Grund einer Zuordnung steht nirgends, wo das Werkzeug ihn findet.

### C: Je Satz eine Notiz im Wortlaut von kern

Wie die Schreibweisen in kern 2 Nr. 2 bis 6 ([[DEFOP-01]], [[REC-05]], [[REC-06]], [[ENUM-03]], [[MATCH-09]], [[IFACE-06]]): Zu jedem Satz von kern kommt eine Regel, deren Wortlaut er ist, Wort für Wort, ohne die Klammer mit den Quellen, mit `source: "kern X Nr. N"`, unter `implementation` die Regeln, die ihn tragen, und mit den Beispielen der Regel daneben und deren Ergebnissen. Ein Satz, der zwei Sätze hat, wird zwei Regeln (`AGENTS.md` Regel 8). Am Werkzeug ändert sich nichts. Eine Spielart: dieselben Notizen als Lesart (`status: interpretation`); sie zählen ebenso, ihr Wortlaut wird nicht geprüft, und sie warten in der Warteschlange.

| kern | Wortlaut der neuen Regel | Beispiele wie |
| --- | --- | --- |
| 2 Nr. 9 | „`(send wert -> port)`“ (eine bloße Form wie [[EVERY-01]]) | [[PORT-13]] |
| 4.2 Nr. 2 | „Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung.“ | [[COLL-14]] |
| 4.5 Nr. 1 | „Zwei Formen: die Liste im `prev`, und Zustand im Element-Körper (`prev` oder ein Operator mit Zustand im `for-each`).“ | [[EACH-12]] |
| 4.5 Nr. 4 | „Zustand im Körper eines `for-each` über Events ist ein Fehler.“ | [[EACH-32]] |
| 5.3 Nr. 2 | „Grundoperatoren der Bedeutung sind `fold` und `iterate-until`; `filter` und `iterate` sind darüber definiert.“ | [[COLL-31]] |
| 6.1 Nr. 2 | „Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie einen `readback` ein.“ und „Stattdessen steht ein Fehler an der Stelle, die es verlangt, mit dem Ausweg.“ | [[GPU-09]], [[GPU-10]] |
| 6.1 Nr. 3 | „Übergänge sind sichtbar: zur GPU durch Benutzung eines CPU-Werts in einem GPU-Körper (Uniform oder Upload), zurück nur über `readback`.“ | [[GPU-11]] |
| 6.1 Nr. 4 | „Optimierungen verschieben nur, was keinen Zustand trägt.“ | [[GPU-13]] |
| 6.3 Nr. 2 | „`iterate`, `iterate-until` und `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.“, „Ist die Schrittzahl kein Literal, ist `:max` Pflicht.“ und „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler.“ | [[GPU-45]], [[GPU-46]], [[GPU-47]] |
| 6.4 Nr. 3 | „`Color` ist linear und vormultipliziert.“ | [[RASTER-53]] |
| 6.4 Nr. 4 | keine: „Offen: der Koordinatenraum für 2D“ ist keine Regel; der Satz bleibt ohne | |
| 7 Nr. 1 | „Zustand, den ein Programm führt, liegt immer in einer Island, die eingebaute Island `show` eingeschlossen.“ | [[ISLAND-18]] |
| 7 Nr. 2 | „Zwei Arten Takt, eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, Klang mit `:tick 48000 :block 256`) und der Bildtakt (`:tick :display`).“ und „Die Island im Block-Takt bleibt als eigene Art.“ | [[ISLAND-20]], [[ISLAND-21]] |
| 7 Nr. 8 | „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ und „Es wird nicht von selbst geglättet.“ | [[PORT-25]], [[PORT-28]] |

Ergebnis: 18 neue Regeln für 13 Sätze, in sechs Kapiteln. `sources`: „61 of 110 numbered sentences have a rule, 18 more through the sources they name; 31 have none.“ Je zwei Notizen sagen dasselbe, bei 7 Nr. 1, 4.5 Nr. 1 und 6.3 Nr. 2 fast mit denselben Worten. Bei kern 4.5 Nr. 1 und 4, 5.3 Nr. 2 und 7 Nr. 1, 2 und 8 stellte C neben die Regeln im Wortlaut der Befunde wieder Regeln im Wortlaut von kern, den [[ADR-0052]] Z15 und [[ADR-0056]] Z1 gerade beiseitegelegt haben. Als Lesart widerspräche C `AGENTS.md` Regel 10: „What no decided text says is an interpretation“; hier sagt entschiedener Text es.

### D: Nicht zählen

Die Sätze bleiben in `sources` ohne Regel. ADR-0078 hält die Liste nur als Text fest; kein Werkzeug und keine Notiz ändert sich. `sources`: „48 of 110 numbered sentences have a rule, 18 more through the sources they name; 44 have none.“ Ein Abschnitt von `kern.md` wie 6.1 oder 4.5 zählt dann nie als abgelöst, obwohl jeder seiner Sätze getragen ist.

### Empfehlung: A

Bei sieben der 14 Sätze nennt entschiedener Text die Zuordnung schon ([[ADR-0052]] Z5, Z15 und „Folgen“, [[ADR-0056]] Kontext und Z1); A schreibt sie dorthin, wo das Werkzeug sie liest, ohne eine Regel anzufassen. Es zählt nur ein Paar, das eine entschiedene Entscheidung ausdrücklich nennt; ein bloßes „W7“ zählt weiter nichts, wie ADR-0072 es will. Die Liste steht an einer Stelle, mit dem Grund je Eintrag, du liest sie einmal, und ein späteres Paket kann seiner Entscheidung eine eigene Liste geben, statt Regeln im alten Wortlaut zu schreiben. B verteilt dieselbe Liste auf 30 Notizen ohne Grund; C verdoppelt Notizen und läuft zwei Entscheidungen zuwider; D lässt die Zahl um 14 zu niedrig.

**Gegenposition.** A legt eine Eigenschaft, einen Check und Fälle im Selbsttest dazu, und das Werkzeug glaubt der Liste, ohne den Inhalt zu prüfen. Wer eine Regel liest, sieht den kern-Satz nur über den Rückverweis von ADR-0078. C kommt ganz ohne Werkzeug aus. Dagegen: Auch der Wortlaut-Weg von ADR-0072 prüft keinen Inhalt, nur Zeichen; die Liste ist entschiedener Text mit einem Grund je Eintrag.

## Karte 2: Kommt ein Satz auf die Liste, den Regeln nur zum Teil tragen?

**Warum es offen ist.** Bei acht Sätzen tragen Regeln einen Teil ganz und den Rest nicht (Abschnitt „Zum Teil getragen“). `sources` zählt schon heute einen Satz, von dem eine Regel nur einen Teil trägt: [[ISLAND-34]] hat den `source` „kern 7 Nr. 12, erster Satz“, und kern 7 Nr. 12 zählt als Satz mit Regel. Dagegen steht „`kern.md` wird abschnittsweise abgelöst, wenn alle Sätze eines Abschnitts als Regel stehen.“ ([[conventions]], „Übergang“); ein Abschnitt, dessen Sätze nur zum Teil getragen sind, sähe abgelöst aus und wäre es nicht. [[ADR-0072]] hat für den Wortlaut-Weg gesagt, dass eine solche Grenze neu zu entscheiden ist: „ob ein Wortlaut aus einer bloßen Form zählen soll, wäre eine neue Entscheidung.“ („Beleg“).

### A: Nur ganz getragene Sätze (empfohlen)

Ein Satz kommt auf die Liste, wenn Regeln jeden seiner Teile tragen. Ein Teil, der nur auf einen anderen Abschnitt verweist, ist getragen, wenn Regeln diesen tragen (die Liste von kern 9.2 bei 6.1 Nr. 2); ein Satz, der nur „Offen:“ sagt, ist getragen, wenn eine Entscheidung die Frage beantwortet hat (6.4 Nr. 4). Die acht Sätze unten bleiben ohne Regel, bis Regeln auch ihren Rest tragen.

Ergebnis unter Karte 1 A: 14 Einträge; `sources` „48 of 110 numbered sentences have a rule, 18 more through the sources they name, 14 more through a decision; 30 have none.“; die Zeile von kern 4.4 lautet `| 4.4 | 6 | 4 | 0 | 0 | 2, 6 |`.

### B: Auch zum Teil getragene Sätze, mit dem Teil im Eintrag

Wie bei [[ISLAND-34]] nennt der Eintrag den Teil: `"kern 4.4 Nr. 2, zweiter Satz [[EACH-14]] [[COLL-24]]"`. Die acht Sätze unten kommen dazu, jeder mit seinem Teil.

Ergebnis unter Karte 1 A: 22 Einträge; `sources` „48 of 110 numbered sentences have a rule, 18 more through the sources they name, 22 more through a decision; 22 have none.“; die Zeile von kern 4.4 lautet `| 4.4 | 6 | 4 | 0 | 1 | 6 |`. Unter Karte 1 B: „70 of 110 …; 22 have none.“ Unter Karte 1 C kommen nur Teile dazu, die ein Satz für sich sind (2 Nr. 13, 4.4 Nr. 2, 7 Nr. 17): „64 of 110 …; 28 have none.“

### Empfehlung: A

Die Zahl soll sagen, welcher Satz als Regel steht. Ein Satz, dessen Rest fehlt, braucht noch Arbeit, und unter A zeigt `gaps` ihn weiter; unter B verschwände er aus `gaps`, und der fehlende Teil stünde nur noch im Text eines Eintrags.

**Gegenposition.** [[ISLAND-34]] zählt schon heute einen Teil; A misst die Liste strenger als den Weg über „kern X Nr. N“. Dagegen: Der Weg über „kern X Nr. N“ nennt den Teil im `source`, und keine Entscheidung hat ihn gemessen; für eine neue Liste kann der Maßstab gleich stimmen.

## Die Liste: 14 Sätze, die Regeln ganz tragen (ohne Karte)

„`proposed`“ steht bei Regeln, die noch nicht entschieden sind; sie zählen wie bei ADR-0072. Die Zeile unter `covers` ist der Eintrag, den ADR-0078 unter Karte 1 A bekommt. Die Spalte „schon entschieden“ nennt die Regeln, deren Zuordnung zu diesem Satz entschiedener Text schon nennt.

| kern | Regeln | schon entschieden |
| --- | --- | --- |
| 2 Nr. 9 | [[PORT-13]], [[PORT-17]], [[EFFECT-01]] | [[PORT-13]] |
| 4.2 Nr. 2 | [[COLL-14]], [[PURE-12]] | — |
| 4.5 Nr. 1 | [[EACH-12]] | [[EACH-12]] |
| 4.5 Nr. 4 | [[EACH-30]], [[EACH-31]], [[EACH-32]] | [[EACH-30]], [[EACH-31]], [[EACH-32]] |
| 5.3 Nr. 2 | [[COLL-31]], [[COLL-32]], [[COLL-33]] | [[COLL-31]] |
| 6.1 Nr. 2 | [[GPU-09]], [[GPU-10]] | — |
| 6.1 Nr. 3 | [[GPU-11]] | — |
| 6.1 Nr. 4 | [[GPU-12]], [[GPU-13]] | — |
| 6.3 Nr. 2 | [[GPU-45]], [[GPU-46]], [[GPU-47]] | — |
| 6.4 Nr. 3 | [[RASTER-53]] | — |
| 6.4 Nr. 4 | [[RASTER-12]], [[RASTER-13]] | — |
| 7 Nr. 1 | [[ISLAND-18]] | [[ISLAND-18]] |
| 7 Nr. 2 | [[ISLAND-20]], [[ISLAND-21]] | [[ISLAND-20]] |
| 7 Nr. 8 | [[PORT-24]], [[PORT-25]], [[PORT-26]], [[PORT-28]] | [[PORT-24]], [[PORT-25]], [[PORT-28]] |

### kern 2 Nr. 9

> `(send wert -> port)` (W10).

Getragen: Was hinter `->` steht, sagt [[PORT-13]], welchen Typ der gesendete Wert hat, [[PORT-17]], dass `send` eine Wirkung ist, [[EFFECT-01]] (`proposed`).

- [[PORT-13]]: „Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.“
- [[PORT-17]]: „Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs.“
- [[EFFECT-01]] (`proposed`): „Wirkungen sind `send`, `output`, `emit` und `Save`, dazu der Aufruf eines Operators, der eine davon enthält, und eines nativen Operators, an dem "sendet" angegeben ist.“

Nicht getragen: nichts, was der Satz sagt. Er zeigt nur die Form. Wohin `send` auf oberster Ebene sendet, sagt er nicht; das Modell hält dort am Kasten `main-ports` ([[62-effects]]), und das Paket Module fragt es (F9, Pull Request 212). Dass `send` den Typ `Unit` hat, sagt nur die Lesart [[EFFECT-19]], und der Satz sagt es nicht.

Zuordnung: [[ADR-0056]] nennt den Satz im Kontext: „Nr. 9 zeigt die Nachricht: "`(send wert -> port)` (W10)."“; ihre Antwort auf F7, „Was steht hinter `->`?“, sind N16 bis N18, [[PORT-13]] bis [[PORT-15]]. Der Satz ist eine bloße Form, wie der Wortlaut von [[EVERY-01]]; hier zählte er nicht über einen Wortlaut, sondern über die Regeln, die sagen, was die Form tut.

`covers`: `"kern 2 Nr. 9 [[PORT-13]] [[PORT-17]] [[EFFECT-01]]"`

### kern 4.2 Nr. 2

> Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung (E6, E11).

Getragen: Den Startwert pro Platz trägt [[COLL-14]] („mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i“), dass er zum Startwert gehört und ein `fn` ist, [[PURE-12]] (`proposed`): „teilt die Zeile mit dem Startwert“.

- [[COLL-14]]: „Ohne `:init` ist ein Pool leer; mit `:init` ist jeder Platz belegt, Platz i mit dem Wert des Delegates für i.“
- [[PURE-12]] (`proposed`): „`:init` einer Sammlung teilt die Zeile mit dem Startwert und ist als `fn` geschrieben (kern 4.2 Nr. 2); er bekommt beide Codes, wie ein `fn` im Startwert.“

Nicht getragen: nichts.

Zuordnung: neu; [[PURE-12]] nennt den Satz in seinem Wortlaut. Das Dokument des Pakets Speichern und Laden (Pull Request 211) führt ihn als „schon in [[COLL-14]] und [[PURE-12]]“ und nimmt ihn nicht auf.

`covers`: `"kern 4.2 Nr. 2 [[COLL-14]] [[PURE-12]]"`

### kern 4.5 Nr. 1

> Zwei Formen: die Liste im `prev`, und Zustand im Element-Körper (`prev` oder ein Operator mit Zustand im `for-each`) (E3).

Getragen: [[EACH-12]]: die zwei Formen, im Wortlaut von E3.

- [[EACH-12]]: „Zwei Formen: Liste im `prev` (überall) und Zustand im Element-Körper (`prev` oder Operator mit Zustand im `for-each`).“

Nicht getragen: nichts.

Zuordnung: [[ADR-0052]], Z15: „kern 4.5 Nr. 1 bis 5, wo kern anders lautet mit dem Wortlaut von E3.“, darunter [[EACH-12]]; unter „Folgen“: „`python model/spec.py sources` zählt kern 4.5 Nr. 1 und Nr. 4 und 5.3 Nr. 2 weiter als Sätze ohne Regel: Ihre Regeln [[EACH-12]], [[EACH-30]] und [[COLL-31]] tragen den Wortlaut der Befunde E3 und E2, wo kern anders lautet, und `sources` zählt nur Quellen der Form „kern X Nr. Y“.“

`covers`: `"kern 4.5 Nr. 1 [[EACH-12]]"`

### kern 4.5 Nr. 4

> Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).

Getragen: [[EACH-30]] (`prev` über Events) im Wortlaut von E3, [[EACH-31]] (auch in einem aufgerufenen Operator und mit `:key`), [[EACH-32]] (jeder andere Zustand ebenso).

- [[EACH-30]]: „`prev` im `for-each` über `(Events T)` ist ein Fehler.“
- [[EACH-31]]: „Ein `prev` im Körper eines `for-each` über Events ist `E-ZUSTAND-01`, auch in einem Operator, den der Körper aufruft, wie `smooth` in F08, und auch mit `:key`.“
- [[EACH-32]]: „Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.“

Nicht getragen: nichts. Das Paket Restfragen (Pull Request 206) sagt mit [[NR-57]], ob `(entered?)`, das das Bit des Elements liest, Zustand im Körper ist; das ändert keine dieser drei Regeln.

Zuordnung: [[ADR-0052]], Z15 und „Folgen“ wie bei 4.5 Nr. 1, für [[EACH-30]]; [[EACH-31]] und [[EACH-32]] sind Z5, Karte 9, und [[ADR-0047]] zeigt deren Zweifel an genau diesem Satz: „kern 4.5 Nr. 4 sagt "Zustand im Körper eines `for-each` über Events ist ein Fehler", aber nach der Vorrede von kern gilt bei einer Abweichung der Wortlaut der Befunde, und Z15 macht den von E3 zur Regel.“

`covers`: `"kern 4.5 Nr. 4 [[EACH-30]] [[EACH-31]] [[EACH-32]]"`

### kern 5.3 Nr. 2

> Grundoperatoren der Bedeutung sind `fold` und `iterate-until`; `filter` und `iterate` sind darüber definiert (E2).

Getragen: [[COLL-31]] im Wortlaut von E2; [[COLL-32]] und [[COLL-33]] für das Modell.

- [[COLL-31]]: „Semantische Grundoperatoren sind `fold` und `iterate-until`; `filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.“
- [[COLL-32]]: „`fold` und `iterate-until` sind die Grundoperatoren.“
- [[COLL-33]]: „Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0052]], Z15: „kern 5.3 Nr. 1 bis 4, bei Nr. 2 mit dem Wortlaut von E2, bei Nr. 4 mit dem von E11.“, und „Folgen“ wie bei 4.5 Nr. 1, für [[COLL-31]]; [[COLL-32]] und [[COLL-33]] sind Z12, ohne die Nummer des Satzes.

`covers`: `"kern 5.3 Nr. 2 [[COLL-31]] [[COLL-32]] [[COLL-33]]"`

### kern 6.1 Nr. 2

> Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie einen `readback` ein. Stattdessen steht ein Fehler an der Stelle, die es verlangt, mit dem Ausweg (W7). Die Liste steht in Abschnitt 9.2.

Getragen: [[GPU-09]] (nichts wandert von selbst auf die CPU), [[GPU-10]] (ein Fehler an der Stelle, mit dem Ausweg). Die Liste aus kern 9.2 tragen [[GPU-26]] bis [[GPU-41]], eine Regel je Zeile, jede mit `source: "kern 9.2"`.

- [[GPU-09]]: „Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie von selbst einen `readback` ein.“
- [[GPU-10]]: „Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung.“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] führt beide unter Z1.6 und Z1.7 mit „(W7 Regel 2)“. Der Satz nennt nur „(W7)“, und ein Text ohne Nummer zählt nach [[ADR-0072]] nichts; dessen Beispiele nennen genau diesen Satz: „nicht: „W7“ ohne Nummer zählt nichts, und kein Wortlaut steht dort“.

`covers`: `"kern 6.1 Nr. 2 [[GPU-09]] [[GPU-10]]"`

### kern 6.1 Nr. 3

> Übergänge sind sichtbar: zur GPU durch Benutzung eines CPU-Werts in einem GPU-Körper (Uniform oder Upload), zurück nur über `readback` (W7, E10).

Getragen: [[GPU-11]].

- [[GPU-11]]: „Übergänge sind immer sichtbar: zur GPU, indem ein CPU-Wert in einem GPU-Körper benutzt wird (Uniform oder Upload), zurück nur über `readback` (E10).“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.12 mit „(W7 Regel 5)“.

`covers`: `"kern 6.1 Nr. 3 [[GPU-11]]"`

### kern 6.1 Nr. 4

> Optimierungen verschieben nur, was keinen Zustand trägt (W7).

Getragen: [[GPU-12]] (was verschoben werden darf), [[GPU-13]] (Zustand wechselt nie den Ort).

- [[GPU-12]]: „Optimierungen dürfen verschieben, was keinen Zustand trägt und das Ergebnis im zugesagten Rahmen nicht ändert (Uniform-Hoisting, Fusion, Verschmelzen von Passes).“
- [[GPU-13]]: „Zustand wechselt nie durch eine Optimierung den Ort.“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.13 und Z1.14 mit „(W7 Regel 6)“.

`covers`: `"kern 6.1 Nr. 4 [[GPU-12]] [[GPU-13]]"`

### kern 6.3 Nr. 2

> `iterate`, `iterate-until` und `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes. Ist die Schrittzahl kein Literal, ist `:max` Pflicht. Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (E10, F16).

Getragen: [[GPU-45]] (Schleifen nach Ebene), [[GPU-46]] (`:max` Pflicht), [[GPU-47]] (Abbruch nach GPU-Daten).

- [[GPU-45]]: „Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes.“
- [[GPU-46]]: „Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht.“
- [[GPU-47]]: „Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (Muster: Schrittzahl im `prev`, nachregeln über Readback).“

Nicht getragen: nichts.

Zuordnung: neu; [[ADR-0058]] Z1.45 bis Z1.47 mit „(E10, Schleifen)“.

`covers`: `"kern 6.3 Nr. 2 [[GPU-45]] [[GPU-46]] [[GPU-47]]"`

### kern 6.4 Nr. 3

> `Color` ist linear und vormultipliziert (E12).

Getragen: [[RASTER-53]]; ihr zweiter Teil, „`(rgba r g b a)` multipliziert selbst“, geht über den Satz hinaus.

- [[RASTER-53]]: „`Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.“

Nicht getragen: nichts; `draw` braucht der Satz nicht.

Zuordnung: neu; [[ADR-0058]] hat `draw` mit Karte F6 („A: Später, mit den Kurven“) verschoben und `Color` ausdrücklich in diesem Paket behalten: „hier bleiben die GPU-Slots von `draw` als GPU-Körper ([[GPU-05]]), `E-GPU-03` ([[GPU-39]]), der Raum ([[RASTER-12]]), `Color` ([[RASTER-53]]) und W03 ([[GPU-68]])“. Die Nummer des Satzes nennt sie nicht.

`covers`: `"kern 6.4 Nr. 3 [[RASTER-53]]"`

### kern 6.4 Nr. 4

> Offen: der Koordinatenraum für 2D (E12).

Getragen: Der Satz sagt, dass der Raum offen ist. [[ADR-0058]] hat ihn mit Karte F5 entschieden: [[RASTER-12]] (0 bis 1, für `generate`, `sample` und `draw`), [[RASTER-13]] (die erste Zeile oben).

- [[RASTER-12]]: „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`.“
- [[RASTER-13]]: „Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.“

Nicht getragen: nichts; der Satz zählt als beantwortet (Karte 2, Antwort A).

Zuordnung: neu; [[ADR-0058]], Karte F5, 14.12.2026, 11:54:46 UTC, auf „Wie sieht der Koordinatenraum in 2D aus?“ durch „A: 0 bis 1, erste Zeile oben“; ihre Tabelle der Karten nennt für F5 [[RASTER-12]] und [[RASTER-13]]. Die Nummer des Satzes nennt sie nicht.

`covers`: `"kern 6.4 Nr. 4 [[RASTER-12]] [[RASTER-13]]"`

### kern 7 Nr. 1

> Zustand, den ein Programm führt, liegt immer in einer Island, die eingebaute Island `show` eingeschlossen (W5, E15).

Getragen: [[ISLAND-18]] im Wortlaut von W5 Regel 2; `show` steht dort in Klammern.

- [[ISLAND-18]]: „Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen).“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1: „Wo kern anders lautet als E13, E14 oder E15, wird deren Wortlaut die Regel.“, darunter der Satz von [[ISLAND-18]] mit „W5 Regel 2 (kern 7 Nr. 1).“

`covers`: `"kern 7 Nr. 1 [[ISLAND-18]]"`

### kern 7 Nr. 2

> Zwei Arten Takt, eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, Klang mit `:tick 48000 :block 256`) und der Bildtakt (`:tick :display`). Die Island im Block-Takt bleibt als eigene Art (E13).

Getragen: [[ISLAND-20]] im Wortlaut von E13; dass die Island im Block-Takt als eigene Art bleibt, [[ISLAND-21]] (`:tick (block n :of f)`, ein Tick ist ein Block).

- [[ISLAND-20]]: „Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60).“
- [[ISLAND-21]]: „Eine Island mit `:tick (block n :of f)` hat ihren Tick k bei ⌊k·n·254.016.000.000/f⌋, und ein Tick ist ein Block.“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1, der Satz von [[ISLAND-20]] mit „E13 (kern 7 Nr. 2).“; [[ISLAND-21]] ist neu zugeordnet.

`covers`: `"kern 7 Nr. 2 [[ISLAND-20]] [[ISLAND-21]]"`

### kern 7 Nr. 8

> Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz). Es wird nicht von selbst geglättet (E15).

Getragen: [[PORT-25]] (ein Control zu lesen ist Port-Lesen), [[PORT-26]] (aus `show`), [[PORT-24]] (die Island `show`, Standard 120 Hz), [[PORT-28]] (keine Glättung).

- [[PORT-24]]: „Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).“
- [[PORT-25]]: „Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen).“
- [[PORT-26]]: „`(control c)` liest wie `(port show c)`, mit `:latest`.“
- [[PORT-28]]: „Keine automatische Glättung“

Nicht getragen: nichts.

Zuordnung: [[ADR-0056]], Z1, die Sätze von [[PORT-24]] und [[PORT-25]] mit „E15 (kern 7 Nr. 8), zwei Sätze.“ und der von [[PORT-28]] mit „E15 (kern 7 Nr. 8).“; [[PORT-26]] ist neu zugeordnet.

`covers`: `"kern 7 Nr. 8 [[PORT-24]] [[PORT-25]] [[PORT-26]] [[PORT-28]]"`

## Zum Teil getragen: acht Sätze (unter Karte 2 B auf der Liste)

Bei diesen Sätzen tragen Regeln einen Teil ganz, den Rest nicht. Unter Karte 2 A bleiben sie ohne Regel; unter Karte 2 B bekommen sie den Eintrag, der hier unter `covers` steht. Den fehlenden Teil ergänzt dieses Paket nicht.

| kern | getragener Teil | Regeln | wohin der Rest gehört |
| --- | --- | --- | --- |
| 2 Nr. 8 | der Kopf | [[ISLAND-09]], [[ISLAND-10]], [[ISLAND-11]], [[PORT-01]] | eine Regel für den Körper einer Island; welcher entschiedene Text sie trägt, ist vorher zu prüfen |
| 2 Nr. 11 | K1 Regeln 1 bis 7 | [[DEFOP-22]], [[DEFOP-23]], [[DEFOP-24]], [[DEFOP-25]], [[DEFOP-26]], [[DEFOP-27]], [[DEFOP-28]], [[DEFOP-29]], [[DEFOP-30]], [[FN-01]], [[ENUM-05]], [[REC-07]] | Werkzeuge und Stil; Deklarationen (NK) |
| 2 Nr. 13 | `_` an der Stelle eines Ausdrucks und im Muster | [[TYPE-06]], [[TYPE-07]], [[TYPE-13]], [[MATCH-01]], [[READ-08]] | Deklarationen; fehlende Werte und `catch` (kern 1.1, Nachtrag); der Editor |
| 4.4 Nr. 2 | zweiter Satz | [[EACH-14]], [[COLL-24]] | der Kasten `match-entry`, wenn er gebaut wird |
| 4.6 Nr. 1 | `Id` als Schlüssel, vergleichbar, im CPU-Pool | [[EACH-21]], [[IFACE-01]], [[COLL-15]], [[GPU-33]] | `Id` und Zufall |
| 4.6 Nr. 2 | Nachtrag, erster Satz, erster Teil | [[PURE-49]], [[FN-20]] | `Id` und Zufall |
| 6.4 Nr. 1 | in Delegates nie lesbar | [[GPU-39]], [[GPU-24]] | `draw` und die Kurven ([[ADR-0058]] Karte F6); Rechnen nur bei Änderung |
| 7 Nr. 17 | vierter Satz, erster Teil | [[EFFECT-09]] | Rechnen nur bei Änderung (kern 7 Nr. 14 bis 18) |

### kern 2 Nr. 8

> `(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).

Getragen: Den Kopf mit Name und Paaren trägt [[ISLAND-09]], die Werte hinter `:tick` [[ISLAND-10]], `:block` [[ISLAND-11]], die Einträge unter `:in` und `:out` mit `:from` [[PORT-01]]. [[ADR-0056]] stellt F1 aus diesem Satz („`kern.md` 2 Nr. 8 zeigt eine Island an einem Beispiel“); F1 sind [[ISLAND-09]] bis [[ISLAND-14]] und [[PORT-01]].

- [[ISLAND-09]]: „Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.“
- [[ISLAND-10]]: „Hinter `:tick` steht eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f.“
- [[ISLAND-11]]: „`:block n` mit einer positiven ganzen Zahl n steht nur an einer Island, hinter deren `:tick` eine Zahl steht.“
- [[PORT-01]]: „Unter `:in` und `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`; ein Eingang kennt die Angaben `:from`, `:init`, `:read`, `:offset` und `:on`, ein Ausgang `:init` und `:to`.“

Nicht getragen: `körper`: Dass der Körper einer Island eine Folge von Ausdrücken ist und in jedem ihrer Ticks rechnet, sagt nur der Text von [[60-islands]]: „Der Körper ist wie jeder Körper eine Folge von Ausdrücken (kern 2 Nr. 12), und er rechnet in jedem Tick der Island, wie die Ausdrücke auf oberster Ebene in jedem Tick von `main` ([[TICK-01]]).“ Was das Gerüst dort tut, muss nach `AGENTS.md` Regel 11 eine Regel sagen..

Wohin der Rest gehört: eine Regel für den Körper einer Island; welcher entschiedene Text sie trägt, ist vorher zu prüfen.

`covers` unter Karte 2 B: `"kern 2 Nr. 8, der Kopf [[ISLAND-09]] [[ISLAND-10]] [[ISLAND-11]] [[PORT-01]]"`

### kern 2 Nr. 11

> Parameter und Argumente: siehe K1.

Getragen: Der Satz verweist nur auf K1, und K1 steht in kern 10.2 Nr. 1 bis 8. Mit Pull Request 191 tragen [[DEFOP-22]] bis [[DEFOP-30]] (Quelle „K1 Regel 1“ bis „K1 Regel 6“), [[FN-01]], [[ENUM-05]] und [[REC-07]] (K1 Regel 7) die Sätze 10.2 Nr. 1 bis 7, die dort schon zählen.

- [[DEFOP-22]]: „Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge.“
- [[DEFOP-23]]: „Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.“
- [[DEFOP-24]]: „Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge.“
- [[DEFOP-25]]: „Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).“
- [[DEFOP-26]]: „Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.“
- [[DEFOP-27]]: „Es gibt keine Überladung nach der Anzahl der Argumente.“
- [[DEFOP-28]]: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“
- [[DEFOP-29]]: „`|>` setzt in den ersten positionellen Parameter ein.“
- [[DEFOP-30]]: „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).“
- [[FN-01]] (`proposed`): „`fn` hat nur positionelle Parameter, ohne Typ.“
- [[ENUM-05]]: „Der Payload eines Enum-Falls ist positionell, im Muster ebenso (W10).“
- [[REC-07]]: „Records werden nach Feldnamen gebaut, vollständig (E17).“

Nicht getragen: K1 Regel 8 (kern 10.2 Nr. 8), „Stilregel für Bibliothek, Formatierer und LLM, kein Fehler“, und die Ergänzung zu K1 Regel 7: „Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun (`(Cue 1 "Titel" …)`), entscheidet NK (X5).“.

Wohin der Rest gehört: Werkzeuge und Stil; Deklarationen (NK). Erst mit Pull Request 191 auf `main`.

`covers` unter Karte 2 B: `"kern 2 Nr. 11, K1 Regeln 1 bis 7 [[DEFOP-22]] [[DEFOP-23]] [[DEFOP-24]] [[DEFOP-25]] [[DEFOP-26]] [[DEFOP-27]] [[DEFOP-28]] [[DEFOP-29]] [[DEFOP-30]] [[FN-01]] [[ENUM-05]] [[REC-07]]"`

### kern 2 Nr. 13

> `_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste: "fehlt noch". In einem Muster heißt `_` "egal" (Nummer 5). Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte (1.1, Nachtrag); es ist keine Kernform und kein Fehler. Ein offener Eingang im Graph ist ein Loch, ein Node ohne Verbraucher eine unbenutzte Bindung; so hat jeder Stand des Graphen einen Text (NE Schritt 2, 02.12.2026, `ne-abschluss.md` 6.1a; Zeichen und Wort vorläufig).

Getragen: Ein Loch an der Stelle eines Ausdrucks ist gültig und hat keinen Wert: [[TYPE-06]]; was davon abhängt: [[TYPE-07]]; kein Fehler, auch nicht `E-TYP-01`: [[TYPE-13]]; `_` im Muster: [[MATCH-01]]; `_` ist kein Name: [[READ-08]] (`proposed`). Die Notizen von [[TYPE-06]] und [[MATCH-01]] zitieren den Satz als ihren Grund.

- [[TYPE-06]]: „Ein Loch passt an jede Stelle, auch über einen Namen, der an ein Loch gebunden ist: `(rgb _ 0 0)` und `(let [x _] (+ x 0.5))` sind gültig und haben keinen Wert.“
- [[TYPE-07]]: „Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.“
- [[TYPE-13]]: „Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt.“
- [[MATCH-01]]: „Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.“
- [[READ-08]] (`proposed`): „`_` ist kein Name, und ein anderes Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt, auch nicht.“

Nicht getragen: das Loch „wo […] das Feld einer Deklaration stehen müsste“ (Deklarationen kennt das Modell nicht); „folgt damit den Regeln für fehlende Werte (1.1, Nachtrag)“: Das Modell hält an `_` als Ausdruck am Kasten `holes` ([[20-expressions]]): „Diese Regeln kennt das Modell noch nicht.“; der Satz über den Graphen, der zum Editor gehört.

Wohin der Rest gehört: Deklarationen; fehlende Werte und `catch` (kern 1.1, Nachtrag); der Editor. [[TYPE-13]] bringt erst Pull Request 191.

`covers` unter Karte 2 B: `"kern 2 Nr. 13, _ an der Stelle eines Ausdrucks und im Muster [[TYPE-06]] [[TYPE-07]] [[TYPE-13]] [[MATCH-01]] [[READ-08]]"`

### kern 4.4 Nr. 2

> Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt. Im `for-each` ist ein neuer Schlüssel oder Index ein Eintritt, auf der GPU eine neue Generation des Platzes (E7).

Getragen: Den zweiten Satz tragen [[EACH-14]] (neuer Schlüssel oder Index, über einen Pool neue Generation) und [[COLL-24]] (`append` in einen freien Platz: `(entered?)` ist wahr). Die Notiz von [[EACH-14]] nennt ihn: „Der zweite Satz von Z6 ([[ADR-0052]]), aus kern 4.4 Nr. 2“.

- [[EACH-14]]: „`(entered?)` im Körper ist wahr, wenn Schlüssel oder Index neu sind, über einen Pool bei neuer Generation.“
- [[COLL-24]]: „`append` füllt die niedrigsten freien Plätze in der Reihenfolge der neuen Elemente; die Generation steigt, der Zustand dort beginnt neu, und `(entered?)` ist wahr.“

Nicht getragen: der erste Satz, „Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt.“: Das Modell schreibt für die Zweige eines `match` kein Bit und hält am Kasten `match-entry` ([[46-entered]]).

Wohin der Rest gehört: der Kasten `match-entry`, wenn er gebaut wird.

`covers` unter Karte 2 B: `"kern 4.4 Nr. 2, zweiter Satz [[EACH-14]] [[COLL-24]]"`

### kern 4.6 Nr. 1

> `Id` ist ein CPU-Typ: vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig. Quellen: `(event-id e)`, `(new-id salz…)`, `(id-of teil…)`. In GPU-Sammlungen ist die Identität Platz plus Generation (E8).

Getragen: Schlüssel sind auch `Id`: [[EACH-21]]; `Id` vergleicht von selbst: [[IFACE-01]]; im CPU-Pool, nicht im Element eines GPU-Pools: [[COLL-15]], [[GPU-33]].

- [[EACH-21]]: „Schlüssel sind `Int`, `String`, `Id` und Enums (P5).“
- [[IFACE-01]]: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“
- [[COLL-15]]: „Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`.“
- [[GPU-33]]: „Feld vom Typ `Id` im Element eines GPU-Pools“

Nicht getragen: „sonst undurchsichtig“; die Quellen `(event-id e)`, `(new-id salz…)`, `(id-of teil…)`; „In GPU-Sammlungen ist die Identität Platz plus Generation“.

Wohin der Rest gehört: `Id` und Zufall.

`covers` unter Karte 2 B: `"kern 4.6 Nr. 1, Id als Schlüssel, vergleichbar, im CPU-Pool [[EACH-21]] [[IFACE-01]] [[COLL-15]] [[GPU-33]]"`

### kern 4.6 Nr. 2

> `(random salz)` kommt aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Session. `(hash …)` hängt nur an den Argumenten. Im Pixel-Delegate ist die Position als Salz nötig (E8, E9). Nachtrag vom 03.12.2026 (NF Schritt 2): `random` und `new-id` lesen Tick und Kontext und sind nicht umgebungsfrei; `hash`, `id-of` und `event-id` sind es. Wer einen Wert nur aus einem Seed will, nimmt `hash`; der Name für eine Zahl zwischen 0 und 1 daraus gehört NM und soll sich von `random` deutlich unterscheiden (`31` hat beides verwechselt).

Getragen: `random` und `new-id` sind Lesen am Kontext des Aufrufs: [[PURE-49]] (`proposed`), [[FN-20]] (`proposed`).

- [[PURE-49]] (`proposed`): „Jeder Operator darf lesen: Zeit und Kontext (`now`; am Kontext des Aufrufs `tick-dt`, `tick-rate`, `(entered?)`, `random`, `new-id`; die Bezugsgröße der Island für `(rel k)`) und was in der Show einen Namen und einen Ausgang hat (Controls, Ports von Islands, die Ausgänge von Deklarationen; die Form dafür gehört NG, K22).“
- [[FN-20]] (`proposed`): „für `random` und `new-id`: jede andere Aufrufstelle.“

Nicht getragen: woraus `random` kommt (Seed der Island, Aufrufstelle, Tick, Salz, ohne Session); `(hash …)`; das Salz im Pixel-Delegate; dass `hash`, `id-of` und `event-id` umgebungsfrei sind; der Name für eine Zahl aus einem Seed (NM).

Wohin der Rest gehört: `Id` und Zufall.

`covers` unter Karte 2 B: `"kern 4.6 Nr. 2, Nachtrag, erster Satz, erster Teil [[PURE-49]] [[FN-20]]"`

### kern 6.4 Nr. 1

> Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe und in Delegates nie lesbar (E12, F17). Sie wird nur bei anderem Wert neu hochgeladen (E12); seit NF Schritt 3 gilt das für jede Sammlung und jedes Bild, die von der CPU auf die GPU gehen (7 Nummer 14).

Getragen: Geometrie im Delegate zu lesen ist ein Fehler, `E-GPU-03`: [[GPU-39]]; auch eingefangen: [[GPU-24]].

- [[GPU-39]]: „Geometrie im Delegate lesen“
- [[GPU-24]]: „Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.“

Nicht getragen: dass Geometrie ein unveränderlicher Wert wechselnder Größe ist (das Modell kennt keine Geometrie); der zweite Satz, das Hochladen nur bei anderem Wert (kern 7 Nr. 14).

Wohin der Rest gehört: `draw` und die Kurven ([[ADR-0058]] Karte F6); Rechnen nur bei Änderung.

`covers` unter Karte 2 B: `"kern 6.4 Nr. 1, in Delegates nie lesbar [[GPU-39]] [[GPU-24]]"`

### kern 7 Nr. 17

> Zustand und Wirkungen bleiben, wie sie sind. Zustand läuft mit seinem Kontext (4.1 Nummer 6); die Rechnung, die einer Zelle ihren neuen Wert gibt, bleibt stehen wie jede andere, wenn sich an ihren Eingängen nichts geändert hat. Nativer Zustand läuft in jedem Tick seines Kontexts. Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft; Raten beim Senden gehören NG.

Getragen: [[EFFECT-09]] (`proposed`).

- [[EFFECT-09]] (`proposed`): „Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, auch wenn sich ihr Wert nicht geändert hat; in einem Zweig, der nicht läuft, geschieht sie nicht, im Körper eines `every-when` nur in Ticks, in denen er läuft.“

Nicht getragen: alles andere: Zustand läuft mit seinem Kontext, die Rechnung einer Zelle bleibt stehen, nativer Zustand läuft in jedem Tick; „Raten beim Senden gehören NG“.

Wohin der Rest gehört: Rechnen nur bei Änderung (kern 7 Nr. 14 bis 18).

`covers` unter Karte 2 B: `"kern 7 Nr. 17, vierter Satz, erster Teil [[EFFECT-09]]"`

## Nicht in diesem Paket

**kern 7 Nr. 5:** Hier fehlt Inhalt, nicht der Verweis. Der erste Satz, „Eine Island im Bildtakt ist nie `:exact`.“, steht im Modell als Kasten `offline` ([[60-islands]]: „Was beim Rechnen ohne Echtzeit gilt, sagt die Gruppe NI.“), der Rest als Kasten `overrun`: „Rückstand und Überlast (kern 7 Nr. 5, `brainstorming/ne-abschluss.md` 6.6): `:on-overrun`, `:max-catchup`, ausgelassene Ticks und Hänger.“ [[ISLAND-12]] nennt nur die Wörter: „was sie bewirken, sagen andere Pakete.“ [[ISLAND-28]] sagt, dass `:max-dt` außerhalb von `:exact` gilt; der Nachtrag sagt, dass es nach ausgelassenen Ticks „auch dort“ gilt, und das trägt keine Regel. Das gehört in ein Paket über Last und das Rechnen ohne Echtzeit.

**kern 7 Nr. 11:** „Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (W5 Regeln 4 und 5).“ W5 Regel 5 sagt dazu: „`check` gibt dafür einen Hinweis (Lint).“ Keine Regel nennt W5 Regel 4 oder 5, und das Modell kennt den Hinweis nicht. Bevor er Regel wird, ist zu fragen, woran der Prüfer solche Logik erkennt; W5 Regel 4 beschreibt sie als Muster S1: „Enum, reine Schrittfunktion, `fold` über die Events des Ports, `send` an die Deklaration“. Das ist eine Frage für ein späteres Paket, keine stille Ergänzung hier.

**kern 8 Nr. 4:** „Elemente einer Menge blenden über `retain` (E3).“ [[EACH-19]] trägt mit „Ausblenden über `retain`.“ einen Teil. Das Paket Übergänge (Pull Request 199) macht den Satz zu einer Regel und stellt dazu die Karte F3; darum steht er hier nicht, auch nicht unter Karte 2 B.

**Was danach noch ohne Regel ist** (22 Sätze, unter Karte 2 A dazu die acht zum Teil getragenen, also 30):

| kern | was Regeln schon sagen | wohin |
| --- | --- | --- |
| 2 Nr. 7 | nichts | Paket Module (Pull Request 212) |
| 4.2 Nr. 3, 4, 5; 7 Nr. 19 | das Wort `:resume` ([[ISLAND-12]]) | Paket Speichern und Laden (Pull Request 211), nach seinem Dokument |
| 8 Nr. 1 bis 5 | 8 Nr. 4 zum Teil ([[EACH-19]]) | Paket Übergänge (Pull Request 199) |
| 7 Nr. 14, 15, 16, 18 | nichts | Rechnen nur bei Änderung |
| 7 Nr. 5, 7 Nr. 11 | Wörter ([[ISLAND-12]]) | Last und Rechnen ohne Echtzeit; Hinweis nach W5 (oben) |
| 3 Nr. 9 | nichts | strukturelle Parameter |
| 4.1 Nr. 9 | dass nativer Zustand Zustand ist ([[PURE-01]], [[EACH-32]]) | native Operatoren (`delay`) |
| 4.4 Nr. 6 | nichts | Kanten-Bibliothek auf `prev` |
| 6.4 Nr. 2 | die Slots von `draw` als GPU-Körper ([[GPU-05]]), sein Raum ([[RASTER-12]]) | Geometrie und `draw`: [[ADR-0058]] Karte F6, „A: Später, mit den Kurven“ |
| 2 Nr. 10; 10.2 Nr. 8 | nichts | Werkzeuge und Stil, keine Norm |

## Der Bau

Erst nach Pull Request 191, wie verabredet; unter Karte 2 B brauchen kern 2 Nr. 11 und 2 Nr. 13 dessen Regeln. Der Bau ändert keinen Satz einer versiegelten Entscheidung.

Unter Karte 1 A bringt der eine Pull Request:

- ADR-0078 mit `status: decided`, Bereich `tooling`: deine Wahl auf beiden Karten mit Datum und Uhrzeit, die drei Sätze, die Einträge mit ihrem Grund, wie sie oben stehen, unter `covers`, und das Siegel. Sie nennt, welche Aussagen von [[ADR-0072]] („Zu Satz 2“, „Folgen“ zu `gaps`, „kern 6.4 (draw) bleibt 0“) und von [[ADR-0052]] („Folgen“ zu kern 4.5 Nr. 1 und 4 und 5.3 Nr. 2) sie ändert und was nun gilt.
- `model/spec.py`: `sources` und `gaps` lesen die Einträge entschiedener Entscheidungen; die neue Spalte; `check` prüft die Einträge (Satz 3).
- `model/selftest.py`: Mängel, die `check` melden muss (ein Eintrag mit einem Satz, den es nicht gibt; einer, der eine Frage nennt; einer, der eine Lesart nennt; einer ohne Regel; derselbe Satz zweimal), und Fälle, die `sources` und `gaps` in einer Kopie mit eigener `kern.md` aufrufen, wie bei [[ADR-0072]]: Ein Eintrag zählt in der neuen Spalte, an einer Entscheidung mit `proposed` zählt er nicht, und `gaps` nennt den Satz nicht (`AGENTS.md` Regel 18).
- [[conventions]]: die Eigenschaft `covers` in der Tabelle der Eigenschaften, die Zeile zu `sources` und ein Punkt unter „Was geprüft wird“.

Der Code des Modells ändert sich nicht, also läuft `mutation.py` nicht; es laufen `check` und `selftest.py`. Die Klasse ist C (eine neue, schon entschiedene Entscheidung) mit Teilen der Klasse B (das Werkzeug). `model/spec.py` ändern auch die Werkzeug-Karten der Pakete Module (ADR-0075) und Speichern und Laden (ADR-0076), an anderen Stellen; wer später kommt, nimmt den Stand des anderen auf.

Unter Karte 1 B bringt er ADR-0078, die Eigenschaft an 30 Regeln (unter Karte 2 B an bis zu 32 weiteren) und dasselbe am Werkzeug; unter Karte 1 C ADR-0078 und 18 Regeln mit Beispielen (unter Karte 2 B drei weitere); unter Karte 1 D nur ADR-0078 mit der Liste als Text.

## Belege

- Gezählt mit `python model/spec.py sources` auf `main` bei 208e4a1 (54 von 110) und auf dem Zweig von Pull Request 191 bei 7ed9da4 (66 von 110). Die Zahlen unter den Antworten sind auf diesem Zweig gerechnet: die drei Wege von [[ADR-0072]] wie im Werkzeug und die Sätze dieser Liste dazu; kein Satz der Liste zählt dort schon auf einem anderen Weg. Auf `main` wären es unter Karte 1 A und 2 A 68 von 110.
- Jeder der 44 Sätze von `kern.md`, die dort ohne Regel sind, ist gegen die Regeln aller Kapitel gehalten, nach Wörtern und Formen gesucht und, wo eine Regel passte, Teil für Teil gegen ihren Wortlaut und die Entscheidung gelesen, die sie trägt: 14 ganz, acht zum Teil, 22 nicht oder in einem anderen Paket.
- Die Regeln der Liste ändert keiner der Zweige der Pakete Übergänge (6f83143), Restfragen (00c7b7d), Speichern und Laden (ae5dcc0) und Module (246484a). Pull Request 191 ändert bei [[PORT-17]], [[PURE-12]], [[COLL-14]], [[COLL-33]] und [[GPU-11]] Beispiele oder Code, nicht Wortlaut oder Status; die Wortlaute oben sind die von 7ed9da4.

## Nachtrag vom 17.12.2026, 19:40 UTC

Beide Karten sind entschieden, wie empfohlen: Karte 1 „A: Liste in der Entscheidung“ (15.12.2026, 12:31:58 UTC), Karte 2 „A: Nur ganz getragene Sätze“ (12:32:35 UTC). Gebaut wird nach dem Reparaturpaket ([[ADR-0080]], Pull Request 245), das seit dem 17.12.2026 auf `main` ist. Gegen den Stand dieses Dokuments ändert sich am Bau:

- **Zwei Regeln sind weggefallen.** [[ADR-0080]] nimmt [[EACH-30]] und [[COLL-31]] weg; [[EACH-30]] „trägt jetzt [[EACH-31]], mit [[EACH-32]]“, [[COLL-31]] „trägt jetzt [[COLL-32]], mit [[COLL-33]]“. Die Einträge lauten deshalb `"kern 4.5 Nr. 4 [[EACH-31]] [[EACH-32]]"` und `"kern 5.3 Nr. 2 [[COLL-32]] [[COLL-33]]"`.
- **Neue Wortlaute.** [[ADR-0080]] fasst [[EACH-12]], [[EACH-32]], [[COLL-33]], [[GPU-10]], [[ISLAND-20]] und [[PORT-28]] neu; jede trägt ihren Teil des Satzes weiter, die Einträge bleiben.
- **Sechs Sätze aus T3 von [[ADR-0080]].** Sie zählten über den alten Wortlaut ihrer Regeln und zählen seit [[ADR-0080]] nicht mehr; deren „Folgen“ sagen: „Die sechs Sätze unter T3 kann der Bau von ADR-0078 (Pull Request 221) in seine Liste `covers` nehmen.“ Sie kommen auf die Liste: kern 2 Nr. 2 ([[DEFOP-01]], dazu [[IFACE-03]] und [[PURE-41]] für die Angaben), 2 Nr. 3 ([[REC-05]], [[REC-06]]), 2 Nr. 4 ([[ENUM-03]], [[ENUM-04]]), 2 Nr. 6 ([[IFACE-06]]), 4.1 Nr. 5 ([[CYCLE-01]], [[DEFOP-05]]) und 7 Nr. 7 ([[PORT-06]], dazu [[PORT-03]] und [[PORT-10]] für die Lese-Arten und die Schreiber).
- **Zwei Sätze aus Paketen, die seither auf `main` sind.** Oben unter „Was danach noch ohne Regel ist“ standen kern 2 Nr. 7 (Paket Module) und kern 8 Nr. 5 (Paket Übergänge). Beide Pakete sind auf `main`, und beide Sätze zählen dort nicht. Sie kommen auf die Liste: kern 2 Nr. 7 mit [[MOD-34]], [[MOD-42]], [[MOD-38]], [[MOD-07]], [[MOD-08]], [[MOD-19]] und [[MOD-26]]; kern 8 Nr. 5 mit [[FADE-03]], die [[ADR-0070]] diesem Satz schon zuordnet („Z1.15, [[FADE-03]] (W9 Regel 5, kern 8 Nr. 5)“).
- **Die Zahlen.** Auf `main` bei `6f6405a` sagt `sources` „50 of 110 numbered sentences have a rule, 17 more through the sources they name; 43 have none.“, mit der Liste von 22 Einträgen „50 of 110 numbered sentences have a rule, 17 more through the sources they name, 22 more through a decision; 21 have none.“

Die acht zum Teil getragenen Sätze bleiben, wie Karte 2 es will, ohne Eintrag; kern 7 Nr. 20 auch, nach [[ADR-0080]] T3.

## Nachtrag vom 17.12.2026, 20:39 UTC

Nach dem Review mit frischem Kontext ändern sich drei Punkte des Nachtrags von 19:40 UTC:

- **kern 7 Nr. 7** nennt auch [[PORT-11]] („Schreiber eines Wert-Ports ist eine Island; senden zwei Islands an denselben Wert-Port, meldet der Prüfer `E-PORT-01`.“): [[PORT-10]] sagt nur, dass mehrere Schreiber ein Fehler sind; „genau einen Schreiber“ tragen beide zusammen.
- **kern 2 Nr. 7** nennt [[MOD-36]] (der Name eines Moduls) und [[MOD-45]] (ein `use` mit mehreren Modulen) statt [[MOD-42]] (oberste Ebene, was der Satz nicht sagt). Der Eintrag lautet `"kern 2 Nr. 7 [[MOD-34]] [[MOD-36]] [[MOD-38]] [[MOD-45]] [[MOD-07]] [[MOD-08]] [[MOD-19]] [[MOD-26]]"`.
- **kern 5.3 Nr. 2:** Seit Karte 5 von [[ADR-0080]] sagt [[COLL-33]], was `filter` und `iterate` ergeben, nicht mehr, dass das Modell sie über `fold` schreibt. Der Eintrag bleibt, weil [[ADR-0080]] entschieden hat, dass [[COLL-32]] und [[COLL-33]] tragen, was [[COLL-31]] im Wortlaut von E2 sagte; ADR-0078 sagt den Grund.

Der Selbsttest bekommt einen sechsten Mangel, einen Eintrag, der eine Entscheidung nennt, und der erste Aufruf auch einen Eintrag für einen Satz, der über seine Quellen zählt.
