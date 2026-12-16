# Reparaturen aus der Durchsicht vom 15.12.: Fragen zum Entscheiden

Paket Reparaturen, [Issue #228](https://github.com/fugator/fugator/issues/228). Stand vor der ersten Karte: 16.12.2026, geprüft an `main` bei 79d2b79. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Die Durchsicht von außen vom 15.12.2026 (`review-stand-2026-12-15.md`, Abschnitt 5) fand Widersprüche und Mängel im Wortlaut. Das Issue nimmt ihre Befunde 1 bis 4, 6, 7, 12 und 13, wie der Plan sie in Abschnitt 5 aufführt (`docs/brainstorming/plan-durchsicht-2026-12-15.md`):

| Befund | Was | hier |
| --- | --- | --- |
| 1 | PREV-01 („`prev` ist die einzige Zustandsform“) gegen GPU-54 („`readback` ist Zustand“) und PURE-01 | Karte 1 |
| 2 | CYCLE-01 und DEFOP-05 nennen nur `prev`, LET-03 seit ADR-0058 `prev` und `readback` | Karte 2 |
| 3 | LET-04 nennt nur `prev`; die Meldung zu `E-NAME-03` sagt „(prev …)“ auch bei `readback` | Karte 3 |
| 4 | zwölf entschiedene und drei vorgeschlagene Paare aus altem und neuem Satz; EACH-20 gegen EACH-24 | Karte 4 |
| 7 | COLL-33 spricht vom Python-Modell | Karte 5 |
| 6 | Wortlaute, die kein ganzer Satz sind | Karte 6 |
| 12 | die Kopfzeile von `spec.py check` zählt jede Frage als offen | T1, ohne Karte |
| 13 | der Abschnitt „Stand“ von `docs/index.md` ist vom 09.12. | T2, ohne Karte |

Nicht hier: die Befunde 5 (Entschiedenes über Wartendes definiert), 8 (ZS-10), 9 (Regeln, deren Beispiele alle an einem fehlenden Teil enden), 10 (mit PR 191 erledigt), 11 (der alte Korpus), 14 (die Werte von SZ-01 bis SZ-07) und 15 (die Lizenz).

**Stand.** Auf `main` bei 79d2b79 sagt das Modell zu jedem Programm dieses Dokuments, was hier steht. Die Programme der Karten habe ich gerechnet, die mit einem Raster bei der Größe 2 × 1 wie ein Beispiel mit `size=2x1`; die Ergebnisse der Beispiele in den Anhängen stehen so in den Notizen, und `check` rechnet sie dort nach. Ergebnisse unter einer Antwort, die das Modell heute nicht rechnet, habe ich von Hand aus den Sätzen abgeleitet und sage es dort. Keine Empfehlung dieses Pakets ändert ein Urteil des Modells: Es ändern sich Wortlaute, der Stand einiger Regeln, drei Meldungen, eine Kopfzeile, ein Abschnitt von `docs/index.md` und die Zahlen von `spec.py sources` (dazu „Folgen für die Werkzeuge“). Wo eine andere Antwort ein Urteil ändern würde, steht es bei ihr.

**So liest du es.** Du hast am 15.12.2026 um 15:12:43 UTC auf der Karte zur Frage 5 des Plans „B: Ja, gleich, mit Karten“ gewählt: Das Paket läuft unter ADR-0047, wie es gilt, und jede Wurzel, jeder Konflikt und jeder Zweifel bekommt eine Karte, etwa sechs. ADR-0079 nimmt das Paket ausdrücklich aus (dort unter „Folgen“). Es sind sechs Karten geworden, jede mit einem Programm. Die Programme kommen, wo es geht, aus einem Szenario oder dem Korpus; wo ich sie abgewandelt habe, steht es dabei. Ohne Karte bleiben vier Punkte am Werkzeug und an Texten (T1, T2, T3, M1); du entscheidest sie mit dem Merge, die Entscheidung und „For Johannes“ nennen jeden einzeln (ADR-0047 Satz 4). Die Listen in den Anhängen A und B gehören zu Karte 4 und Karte 6: Was dort steht, gilt mit der Antwort, die du auf der Karte wählst.

**Was sich mit dem Merge ändert.** Die Entscheidung des Pakets ist ADR-0080. Neue Regeln gibt es keine. Ein Wortlaut, den das Paket ändert, steht danach in ADR-0080, und die Regel nennt ADR-0080 unter `decisions`; eine Regel, die wegfällt, behält ihre Datei mit `status: dropped`. Weil ADR-0043 Satz 8 sagt, dass eine Regel, die der Pull Request eines Pakets bringt und deren Satz seine Entscheidung zitiert, mit dem Merge `decided` ist, werden auch die vorgeschlagenen Regeln entschieden, deren Wortlaut das Paket neu fasst: 33 unter den empfohlenen Antworten (Anhang B und DEFOP-05).

## Was schon gilt

`AGENTS.md` Regel 4: „You MUST NOT change the text of a decision that carries a `seal`, and you MUST NOT replace a seal. What was decided changes only through a new decision; a typo or a wrong reference in its text is corrected by an entry under its property `errata`, in a pull request of its own (ADR-0044, skill `record-decision`).“

ADR-0044 Satz 3: „Kein Eintrag berichtigt Johannes' Wortlaut, einen entschiedenen Satz oder ein Beispiel, und keiner ändert, was die Entscheidung festlegt; das geht nur durch eine neue Entscheidung.“ Deshalb ist keine dieser Reparaturen ein Erratum.

ADR-0047, Sätze 1 bis 4:

> 1. Eine eigene Karte bekommen die Wurzelfragen eines Pakets, also die Fragen, deren Antwort viele seiner Regeln trägt, und seine Konflikte, also die Punkte, an denen entschiedene Texte einander widersprechen, ohne dass entschiedener Text sagt, welcher gilt, oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht.
> 2. Jeder andere Punkt, ob kleine Frage, Folgerung oder Wortlaut eines neuen Satzes, bekommt keine Karte, auch keinen Platz in einer Liste auf einer Karte; ist zweifelhaft, ob er nach Satz 1 eine bekommt, bekommt er eine, und ebenso, wenn Johannes es verlangt.
> 3. Das Dokument des Pakets sagt vor der ersten Karte zu jedem Punkt, ob er eine Karte bekommt, und bei einem Konflikt, welchen entschiedenen Text er berührt, nachdem ein Review mit frischem Kontext jeden Punkt gegen den entschiedenen Text gehalten hat; bekommt ein Punkt später eine Karte, sagt das Dokument es mit dem Grund, bevor die Karte kommt.
> 4. Was keine Karte bekommt, entscheidet Johannes mit dem Merge des Pull Requests, der die Entscheidung des Pakets einträgt; diese Entscheidung nennt jeden solchen Punkt einzeln mit den Regeln, in die er eingeht, und der Abschnitt "For Johannes" nennt dieselben Punkte.

ADR-0079 unter „Folgen“: „Das Paket der Reparaturen (#228) läuft unter [[ADR-0047]], wie es gilt: Johannes, 15.12.2026, 15:12:43 UTC, "B: Ja, gleich, mit Karten" (Plan, Abschnitt 11).“

`docs/conventions.md`: „Eine Kennung wird nie neu vergeben. Fällt eine Regel weg, bleibt ihre Datei mit `status: dropped`.“ `dropped` ist ein Stand, den nur du gibst.

ADR-0043 Satz 8 (mit ADR-0007 Satz 8): „Eine Regel, deren Wortlaut in entschiedenem Text steht, ist `proposed`, bis Johannes die Notiz mit ihren Beispielen gesehen hat; bringt sie der Pull Request eines Themenpakets, dessen Entscheidung sie zitiert, ist sie `proposed` bis zu Johannes' Merge dieses Pull Requests. Erst dann ist sie `decided`, und erst dann sind ihre Beispiele geschützt.“

## Einteilung: welche Punkte eine Karte bekommen

Die Karten kommen, wenn du sagst, dass du bereit bist, eine nach der anderen in dieser Reihenfolge.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | PREV-01 gegen GPU-54 | Konflikt: zwei entschiedene Sätze widersprechen einander, und keiner sagt, welcher gilt | PREV-01: „`prev` ist die einzige Zustandsform.“; GPU-54: „`readback` ist Zustand und läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht.“ |
| 2 | `readback` in CYCLE-01 und DEFOP-05 | Konflikt: die Empfehlung ändert den Wortlaut von CYCLE-01 | CYCLE-01: „Ein Kreis im Graph muss durch ein `prev` laufen.“; GPU-49; LET-03 |
| 3 | `readback` in LET-04 und die Meldung von `E-NAME-03` | Konflikt: die Empfehlung ändert LET-04; heute meldet das Modell, was keine Regel sagt | LET-04: „Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig.“ |
| 4 | die alten Sätze der Paare | Konflikt: EACH-20 widerspricht EACH-24, und die Empfehlung setzt zwölf entschiedene Regeln auf `dropped`, elf davon Sätze, die ADR-0052 unter Z15 wortgleich zu Regeln gemacht hat, und ändert den Wortlaut von COLL-25 | ADR-0052: „Z15, die Sätze aus `kern.md` und `befunde.md`, wortgleich“; EACH-20, EACH-24 |
| 5 | COLL-33 | Konflikt: die Empfehlung ändert den Wortlaut einer entschiedenen Regel, die Gegenposition setzt sie auf `dropped` | COLL-33: „Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`.“ |
| 6 | Wortlaute, die kein ganzer Satz sind | Wurzel und Konflikt: die Antwort trägt 85 Wortlaute, davon 53 entschiedene | die Sätze, aus denen die Wortlaute wörtlich stammen: aus `kern.md`, `befunde.md`, `korpus/befunde.md`, `ne-abschluss.md` und `nf-abschluss.md`, zitiert von ADR-0032, ADR-0036, ADR-0042, ADR-0052, ADR-0056, ADR-0058, ADR-0063 und ADR-0067 (Anhang B) |

Ohne Karte bleiben:

- **T1** Die Kopfzeile von `spec.py check`: Sie betrifft nur das Werkzeug und sagt nichts über Fuga.
- **T2** Der Abschnitt „Stand“ von `docs/index.md`: Er ist ein Text des Vaults ohne entschiedenen Satz.
- **M1** Zwei weitere Meldungen, die bei `readback` „prev“ sagen (`E-REIN-01`, `E-KAUSAL-01`): Meldungen sind Code des Modells, das Modell prüft ihren Text nicht, und kein entschiedener Satz sagt, wie sie lauten. M1 steht nicht in der Liste des Issues; ich habe die Meldungen beim Rechnen der Programme gefunden.
- **T3** Die Sätze von `kern.md`, die `spec.py sources` nach den neuen Wortlauten nicht mehr zählt: Es geht um eine Zahl des Werkzeugs, nicht um das, was gilt. T3 steht nicht in der Liste des Issues; es folgt aus den Karten 2 und 6.

## Karte 1: PREV-01 und GPU-54

### Was dasteht

PREV-01, entschieden, Quelle kern 4.1 Nr. 1:

> `prev` ist die einzige Zustandsform. `(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.

GPU-54, entschieden, Quelle kern 6.3 Nr. 4, dort aus dem Nachtrag vom 02.12.2026, mit ADR-0058:

> `readback` ist Zustand und läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht.

PURE-01 (vorgeschlagen, ADR-0042 Z1) zählt auf, was eine Zelle anlegt: „`prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.“ PURE-03 (vorgeschlagen, ADR-0042 Z1): „`:read :interpolated` und `readback` zählen als Zustand.“

### Was nicht passt

Liest man PREV-01 wörtlich, gibt es außer `prev` keinen Zustand. GPU-54 und PURE-03 nennen `readback` Zustand, PURE-01 nennt dazu `every-when`, `(entered?)`, einen `for-each` mit Zustand und nativen Zustand. In `kern.md` 1.1 ist `every-when` wie `prev` eine Kernform, also nicht einmal „die einzige Form“ im engen Sinn. Keine Notiz nennt die Spannung. Dazu hat PREV-01 zwei Sätze in einem Wortlaut, was `AGENTS.md` Regel 8 verbietet („a second sentence is a second rule“).

### Das Programm

Aus SZ-04 „Rückkopplung“: Das Saallicht folgt der mittleren Helligkeit des Bildes, `hell (readback (mean (luma bild)) 0.0)`. Abgewandelt: Wer die Helligkeit an mehreren Stellen braucht, schreibt sie als Funktion. `luma` und die Kamera kennt das Modell nicht; hier ist das Bild ein Verlauf und die Helligkeit sein Mittel:

```fuga
(let [helligkeit (fn [b] (readback (mean b :else 0.0) 0.0))
      bild       (generate (rel 1.0) (fn [p] p.uv.x))]
  (helligkeit bild))
```

Das Modell sagt heute bei 2 × 1 `E-REIN-01` in Zeile 1, mit der Meldung „ein fn hat keinen eigenen Zustand: prev über einem Ausdruck ohne Namen“ (zur Meldung M1). Nach PREV-01 allein wäre `readback` kein Zustand und die Funktion erlaubt; nach GPU-54 und FN-02 ist sie ein Fehler.

### Antworten

**A (empfohlen): PREV-01 verliert seinen ersten Satz.** Der Wortlaut von PREV-01 wird der zweite Satz von kern 4.1 Nr. 1, wörtlich:

> `(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.

Was Zustand hat, sagen PURE-01 mit PURE-03 und GPU-54; die Notizen von PREV-01 und PURE-01 nennen einander. PREV-01 behält seine Quelle kern 4.1 Nr. 1 und nennt dazu ADR-0080. Das Programm oben bleibt `E-REIN-01` in Zeile 1; die Beispiele von PREV-01 bleiben, wie sie sind (`(let [a 1] (prev a 0))` ergibt 0, 1, 1; `(let [a 1] (prev a))` ist `E-ZUSTAND-02` in Zeile 2).

**B: PREV-01 bleibt, seine Notiz erklärt den Satz.** Der Wortlaut bleibt mit beiden Sätzen. Die Notiz sagt, dass „die einzige Zustandsform“ nicht heißt, dass nichts anderes Zustand hat, und nennt PURE-01, PURE-03 und GPU-54. Das Programm bleibt `E-REIN-01`. Der Widerspruch im Wortlaut bleibt stehen, und eine Engine, die nach dem Wortlaut baut, liest weiter zwei Sätze, die einander widersprechen.

**C: `readback` ist kein Zustand.** GPU-54 wird verengt zu „`readback` läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht“, PURE-03 verliert `readback`. Das Programm oben ist dann kein Fehler und gibt von Hand gerechnet bei 2 × 1 0.0, 0.5, 0.5, 0.5: `readback` gibt im ersten Tick seinen Startwert, danach den Mittelwert 0.5 des Verlaufs aus dem Tick davor (GPU-57). So rechnet das Modell heute dasselbe `readback` auf oberster Ebene, ohne die Funktion. Dagegen spricht, dass der Nachtrag zu kern 6.3 Nr. 4 („`readback` ist Zustand“) entschiedener Text ist, und dass mit C die drei Beispiele von GPU-54 und zwei von GPU-49 andere Urteile bekämen: Dort hängen `E-REIN-01` im `fn`, `E-REIN-05` im Startwert eines `prev` und `E-LIFT-02` daran, dass `readback` Zustand ist.

**Empfehlung A.** Der erste Satz sagt nichts, was ein Programm erfüllen oder verletzen kann, und was er zu sagen scheint, ist falsch; was Zustand hat, sagt PURE-01 genauer. A ändert kein Urteil.

## Karte 2: `readback` in CYCLE-01 und DEFOP-05

### Was dasteht

CYCLE-01, entschieden, Quelle kern 4.1 Nr. 5: „Ein Kreis im Graph muss durch ein `prev` laufen.“ kern 4.1 Nr. 5 lautet ganz: „Ein Kreis im Graph muss durch ein `prev` laufen. Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht (E1, F01, F12). `readback` zählt für die Kausalität wie `prev` (E10).“

DEFOP-05, vorgeschlagen, trägt den zweiten Satz: „Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.“

GPU-49, entschieden, aus E10 mit ADR-0058: „`(readback g start)`: nur auf oberster Ebene, zählt für die Kausalität wie `prev`.“ LET-03, entschieden, Satz N15 von ADR-0058: „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“

### Was nicht passt

CYCLE-01 für sich gelesen macht jeden Kreis durch ein `readback` zum Fehler; GPU-49 zeigt genau so einen Kreis als gültig. Den dritten Satz von kern 4.1 Nr. 5 trägt keine Regel aus kern 4.1, nur GPU-49 mit dem Satz aus E10. Seit ADR-0058 Karte 8 („A: Ja, Vorwärtsverweis in readback“) kann ein Kreis wirklich nur durch ein `readback` laufen.

### Das Programm

Aus SZ-04 „Rückkopplung“, abgewandelt: Das Bild soll dunkler werden, wenn es zu hell war, also hängt `bild` an `hell` und `hell` am Mittel von `bild`. Der Kreis läuft durch das `readback`:

```fuga
(let [hell (readback m 0.5)
      bild (generate (rel 1.0) (fn [p] (* (- 1.0 hell) p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Das Modell sagt heute bei 2 × 1: kein Befund, Werte `2x1[0.125;0.375]`, `2x1[0.1875;0.5625]`, `2x1[0.15625;0.46875]`, `2x1[0.171875;0.515625]`. Ohne das `readback`, mit `hell m` in Zeile 1, ist es `E-KAUSAL-01` in Zeile 1 („Kreis ohne prev: hell -> bild -> m -> hell“).

Derselbe Kreis über einen Operator, für DEFOP-05:

```fuga
(defop dunkler [(x Float)] -> Float (* x 0.5))
(let [hell (dunkler (readback m 0.5))
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Heute kein Befund, Werte `2x1[0.0625;0.1875]`, `2x1[0.015625;0.046875]`, …; mit `(dunkler m)` statt `(dunkler (readback m 0.5))` ist es `E-KAUSAL-01` in Zeile 2 („Kreis ohne prev über dunkler: …“).

### Antworten

**A (empfohlen): Beide Sätze nennen `readback`.** Neue Wortlaute:

> CYCLE-01: Ein Kreis im Graph muss durch ein `prev` oder ein `readback` laufen.

> DEFOP-05: Bei Kreisen über Operator-Grenzen muss das `prev` oder `readback` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.

Die Meldungen von `E-KAUSAL-01` sagen dann „Kreis ohne prev oder readback“ (M1). Beide Programme bleiben ohne Befund mit denselben Werten, ohne `readback` bleiben sie `E-KAUSAL-01`. Die Beispiele von CYCLE-01 und DEFOP-05 bleiben, CYCLE-01 bekommt das erste Programm oben als Beispiel dazu, DEFOP-05 das zweite. Beide verlieren ihre Quelle kern 4.1 Nr. 5, weil ihr neuer Wortlaut nicht in `kern.md` steht, und nennen ADR-0080. Damit zählt `spec.py sources` kern 4.1 Nr. 5 nicht mehr, obwohl beide Regeln den Satz weiter tragen (dazu „Folgen für die Werkzeuge“).

**B: Die Wortlaute bleiben; die Notizen erklären.** CYCLE-01 und DEFOP-05 zitieren in ihrer Notiz den dritten Satz von kern 4.1 Nr. 5 und verweisen auf GPU-49. Die Programme bleiben, wie sie sind. Wer nur die Wortlaute liest, findet weiter einen Satz, nach dem das erste Programm ein Fehler ist.

**Empfehlung A.** `kern.md` sagt es selbst im selben Absatz; A zieht nur nach, was ADR-0058 mit LET-03 schon getan hat. Kein Urteil ändert sich.

## Karte 3: `readback` in LET-04 und die Meldung von `E-NAME-03`

### Was dasteht

LET-04, entschieden, Quelle kern 2 Nr. 1: „Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig.“ Seit LET-03 gibt es Vorwärtsverweise auch in `readback`. Das Modell meldet `E-NAME-03` bei `prev` und bei `readback` gleich; die Meldung lautet fest „(prev {Name} …) kann den späteren Namen im selben let meinen oder den äußeren“.

### Was nicht passt

Für `readback` meldet das Modell einen Fehler, den keine Regel nennt (`AGENTS.md` Regel 26 verbietet der Engine genau das, und Regel 5 verbietet es eigentlich auch dem Modell), und die Meldung nennt eine Form, die im Programm nicht steht.

### Das Programm

Wieder SZ-04, abgewandelt: Außen steht ein Startwert für die Helligkeit, innen wird sie neu gemessen, und `alt` soll die Helligkeit aus dem Tick davor sein:

```fuga
(let [hell 0.5]
  (let [alt  (readback hell 0.0)
        hell (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)]
    alt))
```

Das Modell sagt heute bei 2 × 1 `E-NAME-03` in Zeile 2: „(prev hell …) kann den späteren Namen im selben let meinen oder den äußeren“. Mit `prev` statt `readback` sagt es dasselbe, und das steht in LET-04.

### Antworten

**A (empfohlen): LET-04 nennt `readback`, die Meldung nennt die Form.** Neuer Wortlaut:

> LET-04: Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` oder `readback` würde dadurch mehrdeutig.

Das Programm bleibt `E-NAME-03` in Zeile 2; die Meldung lautet „(readback hell …) kann den späteren Namen im selben let meinen oder den äußeren“, bei `prev` weiter „(prev hell …) …“. LET-04 bekommt das Programm als Beispiel. LET-04 verliert seine Quelle kern 2 Nr. 1 und nennt ADR-0080; `spec.py sources` zählt kern 2 Nr. 1 weiter über LET-02.

**B: LET-04 bleibt; bei `readback` ist es eine offene Frage.** Das Modell meldet `E-NAME-03` nur noch bei `prev`. Bei `readback` sagt keine Regel, welchen Namen der Verweis meint; eine neue Frage (die nächste freie Nummer `NR-` beim Bau) hält das Modell dort an. Das Programm oben ist dann nicht bestimmt, statt ein Fehler zu sein; die Meldung bei `prev` bleibt.

**Empfehlung A.** Für `prev` hast du die Mehrdeutigkeit zum Fehler gemacht; für `readback` gibt es keinen Grund, anders zu entscheiden, und LET-03 stellt beide schon nebeneinander. Kein Urteil ändert sich.

## Karte 4: die alten Sätze der Paare

### Was dasteht

ADR-0052 hat unter Z15 die Sätze aus `kern.md` und `befunde.md` wortgleich zu Regeln gemacht und daneben die genaueren Sätze des Pakets. So stehen zwölf Paare entschieden nebeneinander, drei weitere aus ADR-0042 vorgeschlagen (Anhang A). Meist sagt der neue Satz dasselbe genauer. An einer Stelle widersprechen sie einander:

> EACH-20 (kern 4.5 Nr. 3): Schlüssel sind Ganzzahl, String, `Id` oder Enum.

> EACH-24 (ADR-0052, Karte P5): Ein Enum ist ein Schlüssel, wenn jeder Payload jedes seiner Fälle ein Schlüssel ist.

Und an einer Stelle ist der alte Satz der bessere: COLL-36 „`filter` über einen Pool leert Plätze und schiebt nicht zusammen.“ sagt, dass es um Pools geht; der neue Satz COLL-37 „`filter` leert Plätze, ohne zu verschieben.“ sagt es nicht, und über eine Liste leert `filter` keine Plätze.

### Das Programm

Aus 18-klang: Die Stimmen tragen ihren Zustand nach dem Ton, `(for-each [v voices :key v.note] …)`, und `v.note` ist eine MIDI-Nummer. Abgewandelt: Der Ton ist ein Enum, das eine MIDI-Nummer oder eine Frequenz sein kann. Ohne Klang und mit einem Zähler je Stimme:

```fuga
(defenum Ton (Midi (n Int)) (Hz (f Float)))
(for-each [t [(Midi 60) (Hz 440.0)] :key t]
  (let [n (+ (prev n 0) 1)] n))
```

Das Modell sagt heute `E-TYP-02` in Zeile 2, „Ton ist kein Schlüssel“, nach EACH-24: Ein `Float` ist kein Schlüssel. Nach EACH-20 allein wäre `Ton` als Enum ein Schlüssel. Mit `(defenum Ton (Midi (n Int)) (Aus))` und `[(Midi 60) (Aus)]` gibt es keinen Befund, die Werte sind `[1|1]`, `[2|2]`, `[3|3]`, `[4|4]`.

### Antworten

**A (empfohlen): Der Satz fällt weg, der es weniger genau sagt.** Vierzehn alte Sätze und ein neuer (COLL-37) bekommen `status: dropped`; Anhang A sagt je Paar, welcher bleibt, was der wegfallende mehr sagt und welche Regel das trägt. Ihre Beispiele und ihr Code gehen an den Satz, der bleibt, wo er sie noch nicht hat. Nur an einer Stelle sagt ein alter Satz etwas, das keine andere Regel trägt: COLL-23 nennt die Zahl der verfallenen Elemente im Fehlerstatus; deshalb bekommt COLL-25 einen neuen Wortlaut, der sie nennt (Anhang A). Das Programm bleibt `E-TYP-02`. `spec.py sources` zählt weiter wie heute (48 Sätze mit Regel, 18 über ihre Quellen; nachgerechnet mit allen fünfzehn auf `dropped`), weil es eine Regel nach ihrer Quelle zählt, gleich mit welchem Stand (dazu „Folgen für die Werkzeuge“).

**B: Beide Sätze bleiben, und ein Satz sagt, welcher gilt.** ADR-0080 bekäme den Satz „Sagen eine Regel aus `kern.md` oder `befunde.md` und eine Regel eines Pakets dasselbe verschieden genau, gilt die des Pakets.“ Das Programm bleibt `E-TYP-02`. Dagegen spricht, dass es das doppelte Recht stehen lässt, das die Durchsicht bemängelt, und dass es bei COLL-36 und COLL-37 den ungenaueren Satz gelten ließe.

**C: EACH-20 gilt, jedes Enum ist ein Schlüssel.** EACH-24 fällt weg, die anderen Paare wie unter A. Das Programm hat dann keinen Befund und die Werte `[1|1]`, `[2|2]`, `[3|3]`, `[4|4]`. Das nimmt deine Antwort auf Karte P5 der Sammlungen zurück (ADR-0052), und ein `Float` als Teil eines Schlüssels hieße, dass `440.0` und `440.00001` zwei Stimmen sind.

**Empfehlung A.** Je Paar bleibt ein Satz, der genau sagt, was gilt; nichts geht verloren, weil Anhang A für jeden Rest eine Regel nennt. Kein Urteil ändert sich.

## Karte 5: COLL-33

### Was dasteht

COLL-33, entschieden, Satz von ADR-0052 Z12: „Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`.“ Die zweite Hälfte von COLL-31 (alter Satz aus E2, Karte 4) sagt dasselbe: „`filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.“ COLL-32: „`fold` und `iterate-until` sind die Grundoperatoren.“

### Was nicht passt

COLL-33 ist ein Satz über das Python-Modell, keine Regel der Sprache: Eine Engine kann ihn weder erfüllen noch verletzen. `AGENTS.md`: „What only runs and checks the specification lives in `model/` and says nothing about Fuga“. Zugleich ist COLL-33 die einzige entschiedene Regel, die überhaupt sagt, was `filter` ergibt: Die übrigen nennen `filter` (COLL-28), seine Delegates (COLL-30), was es über eine `Seq` liefert (COLL-09) und was es über einen Pool tut (COLL-36), aber keine sagt, dass es die Elemente behält, für die der Delegate wahr ist, in ihrer Reihenfolge. Das sagt heute nur die Prosa von COLL-33 und sein Code. Für `iterate` sagen COLL-39 und COLL-43 das Nötige.

### Das Programm

Aus 15-strich-leben: `strokes (filter aged (fn [s] (not (faded-out? s.phase))))`. Ohne Striche, mit Zahlen:

```fuga
(filter [0.25 0.75 0.5] (fn [x] (< x 0.6)))
```

Das Modell sagt heute `[0.25|0.5]` in jedem Tick. Unter jeder Antwort bleibt das so: Was sich ändert, ist, ob ein Satz der Sprache dieses Ergebnis sagt. Für eine Engine heißt das nach `AGENTS.md` Regel 26 („You MUST NOT build into it what only the code of the model says because no rule states it“), ob sie `filter` nach einer Regel bauen darf.

### Antworten

**A (empfohlen): COLL-33 wird ein Satz der Sprache.** Neuer Wortlaut:

> COLL-33: `filter` und `iterate` sind über `fold` definiert: `filter` als `fold`, der die Elemente, für die der Delegate wahr ist, in ihrer Reihenfolge behält, `iterate` als `fold` über `(range n)`.

Der Code (`eval_filter`, `eval_iterate`) und die zwei Beispiele bleiben bei COLL-33; `(filter [3 1 2] (fn [x] (< 1 x)))` ergibt `[3|2]`, `(iterate 1 3 (fn [s i] (* s 2)))` ergibt 8. Der Titel der Notiz verliert „im Modell“. Neu ist darin der Teil „der die Elemente, für die der Delegate wahr ist, in ihrer Reihenfolge behält“: Er steht heute nur in Prosa und Code von COLL-33. Die zweite Hälfte von COLL-31, das unter Karte 4 A wegfällt, trägt dann COLL-33. Pull Request 221 (Kern-Verweise) nennt COLL-33 unter den Regeln, die kern 5.3 Nr. 2 tragen; das bleibt richtig.

**B: COLL-33 fällt weg.** COLL-33 bekommt `status: dropped`. Was es sagt, steht danach in der Prosa von `64-collections`; sein Code geht an COLL-28, das `filter` und `iterate` nennt, und seine zwei Beispiele ebenso. Dann sagt kein entschiedener Satz mehr, was `filter` über eine Liste ergibt; eine Engine dürfte `filter` erst bauen, wenn eine neue Regel es sagt, und bis dahin wäre das eine Frage nach `AGENTS.md` Regel 5.

**Empfehlung A.** Der Satz behält, was er sagt, und wird eine Regel, nach der man bauen kann; B ließe eine Lücke, die erst eine neue Entscheidung schließt.

## Karte 6: Wortlaute, die kein ganzer Satz sind

### Was dasteht

Viele Regeln zitieren eine Zeile einer Tabelle, ein Stück eines Satzes oder einen Satz, dessen Subjekt im Satz davor steht. Zwei Arten:

1. **Ohne Aussage**: kein Prädikat im Hauptsatz, also eine Nominalphrase, eine Aufzählung, eine Schreibweise oder „X: Y“. Beispiele: GPU-30 „`if` oder `match` über ein Raster“, PORT-28 „Keine automatische Glättung“, LET-01 „`(let [name ausdruck …] körper)`.“. Dass eine Zeile von kern 9.2 ein Fehler ist, steht nur im Satz über der Tabelle: „Jede Zeile ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung (W7).“
2. **Ohne eigenen Bezug**: ein Satz mit Prädikat, dessen Subjekt oder Gegenstand nur im Satz davor steht (es, er, sie, das, ebenso, dasselbe). Beispiele: ENTER-07 „innerhalb ist es durchsichtig.“, PURE-45 „Sie sind umgebungsfrei.“, FN-30 „Einen zweiten Typ gibt es nicht.“

`AGENTS.md` Regel 8: „A rule is one sentence that can be changed, shown and violated on its own“. Die Durchsicht zählt „rund 50 Wortlaute, 34 davon `decided`“. Ich habe alle 597 Wortlaute der Regeln mit `decided` und `proposed` mit einem kleinen Skript vorsortiert, die Treffer gelesen und komme auf 55 der ersten Art (41 entschieden, 14 vorgeschlagen) und 30 der zweiten (12 entschieden, 18 vorgeschlagen); die Durchsicht hat die zweite Art nur mit Beispielen erwähnt. Dazu kommen vier, die schon Karte 4 betrifft (EACH-07, COLL-16, COLL-37, PURE-36). Anhang B nennt alle 85 mit dem neuen Satz. Nicht aufgenommen habe ich Wortlaute, deren Teil nach einem Doppelpunkt ein Prädikat hat, etwa GPU-49 „`(readback g start)`: nur auf oberster Ebene, zählt für die Kausalität wie `prev`.“; wo das zweifelhaft ist, kann es die Durchsicht vor der ersten Karte sagen.

### Das Programm

Aus dem Fehlerkorpus, F09, wie GPU-30 es zeigt:

```fuga
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b 1.0
      c 2.0]
  (if (< 0.5 a) b c))
```

Das Modell sagt bei 2 × 2 `E-LIFT-01` in Zeile 4. Dass das ein Fehler ist, sagen heute der Satz über der Tabelle in kern 9.2, die Prosa von GPU-30 und das Modell, nicht der Wortlaut der Regel. Unter jeder Antwort bleibt das Urteil.

### Antworten

**A (empfohlen): Jeder der 85 Wortlaute wird ein ganzer Satz.** Der neue Satz steht in ADR-0080 und wird der Wortlaut der Regel; was vorher dastand, zitiert die Notiz in ihrer Prosa („Davor stand hier …“), wie LET-03 es seit ADR-0058 tut. Eine Regel mit einer Quelle, in der der neue Satz nicht steht, verliert diese Quelle und nennt ADR-0080. GPU-52 bekommt keinen eigenen Satz, sondern `status: dropped`, weil der neue Satz von GPU-32 ihn ganz trägt (Anhang B). Für GPU-30 heißt das:

> GPU-30: Ein `if`, dessen Bedingung ein Raster ist, und ein `match` über ein Raster sind ein Fehler.

Weil eine Regel mit neuem Wortlaut ihre Quelle in `kern.md` verliert, zählt `spec.py sources` danach kern 2 Nr. 3, 4 und 6 nicht mehr, obwohl REC-05 und REC-06, ENUM-03 und ENUM-04 und IFACE-06 sie weiter tragen; kern 7 Nr. 20 zählt es nicht mehr, weil der alte Wortlaut von EVERY-01 zufällig darin stand (dazu „Folgen für die Werkzeuge“).

**B: Nur die erste Art.** Die 55 ohne Aussage werden ganze Sätze, die 30 der zweiten Art bleiben, wie sie sind; worauf ihr „es“, „er“ oder „das“ zeigt, steht im Satz davor in ihrer Quelle. GPU-30 wie unter A, ENTER-07 bleibt „innerhalb ist es durchsichtig.“

**C: Keiner.** Die Wortlaute bleiben Zitate; was sie heißen, steht weiter in Prosa und Code, die nicht entschieden sind.

**Empfehlung A.** Regel 8 verlangt einen Satz, der für sich steht, und eine Engine baut nach dem Wortlaut. Die zweite Art ist billig: Meist ersetzt der neue Satz nur das Fürwort durch das, worauf es zeigt. Kein Urteil ändert sich.

Unter Karte 4 B blieben EACH-07, COLL-16, COLL-37 und PURE-36 stehen; unter Karte 6 A bekämen sie dann diese Sätze:

| Regel | neuer Satz |
| --- | --- |
| EACH-07 | Mit `:wrap true` bestimmt die erste Sammlung eines `for-each` die Länge, alle weiteren werden im Kreis gelesen; ist eine leer, ist das Ergebnis leer. |
| COLL-16 | Ein `for-each` über einen Pool läuft über die belegten Plätze, sein Ergebnis hat dieselbe Belegung, `:index` ist die Platznummer, er hat kein `:key` und läuft nie über zwei Pools. |
| COLL-37 | Über einen Pool leert `filter` Plätze, ohne zu verschieben. |
| PURE-36 | Rein ist ein Operator ohne Zustand und ohne `send` (W3, E2). |

## Ohne Karte

### T1 Die Kopfzeile von `spec.py check`

Heute zählt die Zeile „Specification: …“ jede Notiz der Art `question` als „open question“, auch die beantworteten (`KINDS` in `model/spec.py`). Auf `main` bei 79d2b79 sind es 78 Fragen, 42 offen und 36 beantwortet; die Zeile sagt „Specification: 597 rules, 9 interpretations, 8 guarantees, 3 assumptions, 78 open questions, 40 missing parts“. **Empfehlung:** Die Zeile zählt Fragen nach ihrem Stand: „42 open questions, 36 answered questions“. Das ist eine Änderung an einer Ausgabe des Werkzeugs, keine neue Prüfung und keine Änderung dessen, was geprüft wird; sie ändert kein Urteil, gibt diesem Teil aber die Klasse B. Einen Fehler in `model/selftest.py` verlangt `AGENTS.md` Regel 18 nur für eine neue Prüfung, und `selftest.py` liest die Kopfzeile nicht (nachgesehen).

### T2 Der Abschnitt „Stand“ von `docs/index.md`

Er ist vom 09.12. („13 von 110 nummerierten Sätzen“) und nennt Wartendes, das längst Notiz ist. **Empfehlung:** Der Abschnitt nennt keine Zahlen mehr, die veralten, sondern sagt, welcher Befehl sie gibt (`spec.py sources`, `queue`, `gaps`), und nennt nur, was im Vault noch keine Notiz ist, mit dem Datum des Merges. Pull Request 199 und Pull Request 212 ändern `docs/index.md` auch; der Bau schreibt den Abschnitt nach ihrem Merge.

### M1 Meldungen, die bei `readback` „prev“ sagen

Das Modell schreibt ein `readback` als `prev` über einem Ausdruck ohne Namen auf (GPU-54, „implementation“). Deshalb sagen zwei weitere Meldungen „prev“, wo `readback` steht: `E-REIN-01` im Programm von Karte 1 („prev über einem Ausdruck ohne Namen“) und `E-KAUSAL-01` bei einem Kreis („Kreis ohne prev“). **Empfehlung:** Jede Meldung nennt die Form, die im Programm steht: „ein fn hat keinen eigenen Zustand: readback“ und, mit Karte 2 A, „Kreis ohne prev oder readback“. Der Code der Befunde und ihre Zeilen bleiben. Die Meldung von `E-NAME-03` gehört zu Karte 3.

### T3 Die Sätze, die `sources` nicht mehr zählt

Unter den Karten 2 A und 6 A zählt `spec.py sources` vier Sätze von `kern.md` nicht mehr, die Regeln weiter tragen (kern 2 Nr. 3, 4 und 6, kern 4.1 Nr. 5; „Folgen für die Werkzeuge“). **Empfehlung:** Ist ADR-0078 (Pull Request 221) beim Bau auf `main`, nennt ADR-0080 diese vier Sätze unter `covers`, jeden mit den Regeln, die ihn tragen, so wie ADR-0078 es für eine entschiedene Entscheidung vorsieht. Ist es nicht auf `main`, nennt der Pull Request die vier Sätze, und ADR-0080 bekommt keine Liste. Kern 7 Nr. 20 kommt auf keine Liste, weil EVERY-01 diesen Satz nicht trägt.

## Folgen für die Werkzeuge

- **Die Zahlen von `spec.py sources`.** Heute: „48 of 110 numbered sentences have a rule, 18 more through the sources they name; 44 have none.“ Ein neuer Wortlaut steht nicht in `kern.md`, also verliert seine Regel die Quelle „kern X Nr. N“ (der Wortlaut-Check sucht ihn sonst dort), und `sources` zählt den Satz nicht mehr, wenn keine andere Regel ihn nennt. Mit allen empfohlenen Antworten fallen so fünf Sätze heraus: kern 2 Nr. 3 (REC-05, REC-06), 2 Nr. 4 (ENUM-03, ENUM-04), 2 Nr. 6 (IFACE-06) und 4.1 Nr. 5 (CYCLE-01, DEFOP-05), obwohl diese Regeln sie weiter tragen, und kern 7 Nr. 20, das nur zählte, weil der alte Wortlaut von EVERY-01, „`(every-when c körper)`“, zufällig darin steht. Danach: „44 of 110 numbered sentences have a rule, 17 more through the sources they name; 49 have none.“ Nachgerechnet an einer Kopie des Vaults, in der die betroffenen Regeln keine Quelle und einen anderen Wortlaut haben und die Regeln aus Anhang A `dropped` sind.
- **Wie die vier Sätze wieder zählen.** Pull Request 221 (Kern-Verweise) bringt mit ADR-0078 eine Liste `covers` in einer entschiedenen Entscheidung, die `sources` in einer eigenen Spalte zählt; deine Karten dort sind entschieden, der Bau wartet. Ist er vor diesem Bau auf `main`, bekommt ADR-0080 unter `covers` die vier Sätze mit den Regeln, die sie tragen, und `sources` zählt sie dort. Ist er es nicht, sagt der Pull Request dieses Pakets die Zahlen, wie sie dann sind, und der Bau von Pull Request 221 kann die vier Sätze in seine Liste nehmen. Das gehört zu T3 (oben).
- `spec.py sources` zählt eine Regel nach ihrer Quelle, auch wenn sie `dropped` ist (`kern_rules` in `model/spec.py`, die Zählung „by name“). Deshalb zählen kern 5.2 Nr. 3 (COLL-02) und 5.2 Nr. 4 (COLL-16) unter Karte 4 A nur noch über eine Regel, die weggefallen ist; die Sätze, die bleiben, tragen sie weiter (COLL-03; COLL-17 mit COLL-19 und COLL-20). Ob eine weggefallene Regel einen Satz von `kern.md` tragen soll, sagt keine Entscheidung; das Paket ändert daran nichts und nennt es als Frage für später.
- EACH-21 nennt unter `implementation` „`a_key` in [[EACH-20]]“; eine Funktion `a_key` gibt es nicht mehr. Der Bau berichtigt die Angabe (Prosa, nicht entschieden).
- 37 Notizen und Entscheidungen verlinken eine der Regeln, die unter Karte 4 A wegfallen. Die Links bleiben gültig, weil die Dateien bleiben. Wo eine Regel ihre Aussage auf eine weggefallene stützt, verweist der Bau auf die, die bleibt.

## Zusagen

Keine Empfehlung ändert ein Urteil des Modells, über ein Beispiel, einen Fall eines Treibers oder ein kleines Programm: Es ändern sich Wortlaute, der Stand von Regeln, drei Meldungen und eine Kopfzeile. Deshalb hält jede Zusage unter `80-guarantees`, wie sie heute hält: ZS-10 und ZS-19 bis ZS-25 sprechen über Werte, Fehler und Wirkungen laufender Programme, AN-01 bis AN-03 über Bits und nativen Code. Nur die Antworten, die nicht empfohlen sind, würden Urteile ändern: Karte 1 C (`readback` im `fn` und im Startwert ohne Befund), Karte 3 B (ein Fehler wird eine offene Frage) und Karte 4 C (`Ton` wird ein Schlüssel). Keine von ihnen berührt eine Zusage im Wortlaut; welche Fälle der Treiber sich ändern würden, zeigt `risk` erst am Bau.

## Ids

ADR-0080 ist die Entscheidung des Pakets. Neue Regeln gibt es nicht; jede Regel behält ihre Kennung. Unter Karte 3 B käme eine Frage mit der nächsten freien Nummer `NR-` dazu.

## Überschneidungen mit offenen Pull Requests

Geprüft an den Dateien, die jeder offene Pull Request am 16.12. ändert:

- Pull Request 199 (Übergänge) ändert die Notizen von EACH-19, FN-02, FN-18 und FN-19, nicht ihre Wortlaute, und `docs/index.md`. EACH-19 bekommt dort ein anderes Beispiel; das heutige wird ein Fehler (FADE-46).
- Pull Request 212 (Module) ändert `docs/index.md` und die Notiz von GPU-36, nicht ihren Wortlaut: Das Beispiel hält dann nicht mehr am Kasten `main-ports`, sondern gibt Werte und Wirkungen.
- Pull Request 221 (Kern-Verweise) nennt in seiner Liste `covers` unter anderem EACH-30 und COLL-31, die unter Karte 4 A wegfallen, und COLL-33, EACH-12, ISLAND-20, PORT-28 und GPU-10, die neue Wortlaute bekommen. Jeder Satz seiner Liste behält daneben eine Regel, die bleibt. Wer als zweiter baut, gleicht die Liste an (`AGENTS.md` Regel 34); dazu T3.
- Pull Request 237 und Pull Request 243 ändern `model/spec.py`; T1 ändert dort eine Zeile.
- Die Pull Requests 206, 211, 224 und 241 ändern keine Datei, die dieses Paket ändert.

Der Bau holt `main` erst, wenn dieses Paket mit dem Merge an der Reihe ist (`AGENTS.md` Regel 32), und baut auf dem, was dann dasteht.

## Was danach passiert

Ein Review mit frischem Kontext hält jeden Punkt gegen den entschiedenen Text, bevor die erste Karte kommt. Danach kommen die Karten, eine nach der anderen. Dann baut der Pull Request ADR-0080, die Wortlaute und den Stand der Regeln, die Meldungen, die Kopfzeile und `docs/index.md`; `check`, `mutation.py` und `selftest.py` laufen, und ein Review liest den ganzen Diff, bevor ich ihn dir mit seiner Nummer zum Merge nenne.

## Anhang A: die Paare

Unter Karte 4 A fällt in jeder Zeile der Satz in der Spalte „fällt weg“; seine Beispiele gehen an den Satz, der bleibt, wo dieser sie nicht schon hat, ebenso der Code, der in seiner Notiz steht, und die Verweise anderer Notizen auf diesen Code. „Mehr“ sagt, was der wegfallende Satz sagt und der bleibende nicht, und welche Regel es trägt. Die Herkunft in Klammern nennt die Quelle der Regel oder den Satz ihrer Entscheidung (Z, N und P von ADR-0052, wo nichts anderes steht).

| Paar | fällt weg | bleibt | mehr, und wo es steht | Beispiele, Code |
| --- | --- | --- | --- | --- |
| EACH-01/06 | EACH-06 (befunde E2): „`for-each` ist die einzige Form "pro Element" (`:index`, mehrere Listen mit kürzester Länge).“ | EACH-01 (kern 5.2 Nr. 1): „`for-each` ist die einzige Form pro Element.“ | `:index`: EACH-04, EACH-09; mehrere Listen bis zur kürzesten: EACH-10 | drei Beispiele an EACH-10, etwa `(for-each [x [1 2 3] y [10 20]] (+ x y))`: `W-HINWEIS-05` in Zeile 1, `[11\|22]`; `rows_of` an EACH-10 |
| EACH-07/10 | EACH-07 (kern 5.2 Nr. 2): „Mit `:wrap true` bestimmt die erste die Länge, alle weiteren werden im Kreis gelesen; ist eine leer, ist das Ergebnis leer.“ | EACH-10 (Z7) | nichts | drei Beispiele an EACH-10, etwa `(for-each [x [1 2] y [3 4 5] :wrap true] (+ x y))`: `[4\|6]`; `wrapped` an EACH-10 |
| EACH-20/21 | EACH-20 (kern 4.5 Nr. 3): „Schlüssel sind Ganzzahl, String, `Id` oder Enum.“ | EACH-21 (Z3) mit EACH-24 (N17, P5) | nichts; EACH-20 sagt weniger als EACH-24 | vier Beispiele an EACH-21, etwa `(for-each [x [5 6] :key x] (let [n (+ (prev n 0) x)] n))`: `[5\|6]`, `[10\|12]`, `[15\|18]`; Code hat EACH-20 keinen eigenen (`key`, `is_key` in `54-types`) |
| EACH-25/26 | EACH-25 (kern 4.5 Nr. 3): „Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge.“ | EACH-26 (Z2) | die Warnung: COLL-57 (`W-ZUSTAND-02`) | drei Beispiele an EACH-26; `key_of` an EACH-26, die Verweise von EACH-08 und COLL-07 mit |
| EACH-30/31 | EACH-30 (befunde E3): „`prev` im `for-each` über `(Events T)` ist ein Fehler.“ | EACH-31 (Z5), mit EACH-32 | nichts | ein Beispiel (hält an `sources`) an EACH-31; Code hat keine der beiden |
| COLL-02/03 | COLL-02 (kern 5.2 Nr. 3): „Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each`.“ | COLL-03 (Z8), mit dem Code `E-TYP-06` | nichts | drei Beispiele an COLL-03, soweit sie fehlen; der Code steht schon in COLL-03 |
| COLL-16/17 | COLL-16 (kern 5.2 Nr. 4): „Über einen Pool: über belegte Plätze, Ergebnis mit gleicher Belegung, `:index` ist die Platznummer, kein `:key`, nie über zwei Pools.“ | COLL-17 (Z9) | kein `:key`: COLL-19 (`:domain :cpu`), GPU-26 (GPU); nie über zwei Pools: COLL-20 (`:domain :cpu`), GPU-38 (GPU) | ein Beispiel an COLL-17; Code hat COLL-16 keinen eigenen |
| COLL-23/24 | COLL-23 (befunde E11): „`append` (Liste, `Seq` oder Pool) füllt den niedrigsten freien Platz zuerst und erhöht die Generation; voll: neue verfallen (Zahl verspätet im Fehlerstatus) oder `:overflow :ring`.“ | COLL-24 (Z9) | was `append` annimmt: COLL-22; voll: COLL-25, COLL-26 (`:overflow :ring`); die Zahl der verfallenen Elemente im Fehlerstatus trägt heute keine andere Regel, deshalb bekommt COLL-25 sie in seinen Wortlaut: „Ist der Pool voll, verfallen die übrigen; die Runtime warnt, und ihre Zahl steht einen Tick später im Fehlerstatus.“ | zwei Beispiele an COLL-24; der Code steht schon in COLL-24 |
| COLL-31/32 | COLL-31 (befunde E2): „Semantische Grundoperatoren sind `fold` und `iterate-until`; `filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.“ | COLL-32 (Z12) | die zweite Hälfte: COLL-33 mit seinem Wortlaut aus Karte 5 A | zwei Beispiele an COLL-32; Code hat COLL-31 keinen eigenen |
| COLL-36/37 | **COLL-37** (Z9): „`filter` leert Plätze, ohne zu verschieben.“ | **COLL-36** (kern 5.3 Nr. 4): „`filter` über einen Pool leert Plätze und schiebt nicht zusammen.“ | nichts; COLL-37 lässt den Pool weg | zwei Beispiele an COLL-36; der Code steht in COLL-33 |
| COLL-48/49 | COLL-48 (kern 5.3 Nr. 3): „`:else` ist Pflicht bei `mean`, `min-of`, `max-of`.“ | COLL-49 (Z13) | nichts | drei Beispiele und `aggregate_without_else` an COLL-49, der Verweis von RASTER-56 mit |
| COLL-55/56 | COLL-55 (kern 4.5 Nr. 3): „`:key` ohne Zustand im Körper gibt einen Hinweis.“ | COLL-56 (Z4) | nichts; COLL-56 nennt dazu die Ausnahme | zwei Beispiele und `key_without_state` an COLL-56 |
| PURE-03/54 | PURE-54 (kern 3 Nr. 8), vorgeschlagen: „`:read :interpolated` zählt als Zustand.“ | PURE-03 (ADR-0042 Z1) | nichts | ein Beispiel an PURE-03, soweit es fehlt; Code hat keine der beiden |
| PURE-05/36 | PURE-36 (kern 3 Nr. 1), vorgeschlagen: „Rein ist er ohne Zustand und ohne `send` (W3, E2).“ | PURE-05 (ADR-0042 Z9) | nichts; PURE-05 sagt „Wirkung“ statt „`send`“, und seine Notiz sagt warum (kern 9.4) | drei Beispiele an PURE-05, soweit sie fehlen; Code hat PURE-36 keinen eigenen |
| PURE-15/55 | PURE-55 (kern 3 Nr. 8), vorgeschlagen: „Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten; die Liste der abgeleiteten Eigenschaften steht in 9.4.“ | PURE-15 (ADR-0042 Z15) | „die Liste … steht in 9.4“ ist ein Verweis in `kern.md`, keine Regel | die Sitzung `pycon` an PURE-15 |

Ein Beispiel, das an eine andere Regel geht, behält sein Ergebnis; es ist ein weiteres Beispiel einer entschiedenen Regel. Die Entscheidung nennt jedes einzeln (ADR-0043 Satz 7).

## Anhang B: die Wortlaute ohne ganzen Satz

Unter Karte 6 A wird der Satz in der Spalte „neu“ der Wortlaut der Regel. Das Beispiel ist jeweils eines, das die Notiz schon hat, mit dem Ergebnis, das das Modell heute gibt; „hält an“ heißt, das Modell ist dort nicht bestimmt. Die Spalte „St.“ sagt, ob die Regel heute `decided` (d) oder `proposed` (p) ist.

### Erste Art: ohne Aussage

| Regel | St. | heute | neu | Beispiel → Ergebnis |
| --- | --- | --- | --- | --- |
| LET-01 | d | `(let [name ausdruck …] körper)`. | Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: einen Vektor aus Paaren von Name und Ausdruck, danach einen Körper. | die Sitzung `pycon`: `let_parts` liest `(let [a 1 b 2] a)` als Namen `a`, `b`, Ausdrücke `1`, `2` und Körper `a`, und `(let [a] a)`, `(let [a 1])` und vier weitere Schreibweisen als keinen `let` (`None`) |
| RESET-01 | p | `(reset-when c körper)` | Ein `reset-when` hat die Gestalt `(reset-when c körper)`: eine Bedingung `c`, danach einen Körper. | `(+ 1 2) (reset-when true)` → `E-TYP-08` in Zeile 1, `E-FORM-03` in Zeile 2 |
| EVERY-01 | p | `(every-when c körper)` | Ein `every-when` hat die Gestalt `(every-when c körper)`: eine Bedingung `c`, danach einen Körper. | `(+ 1 2) (every-when true)` → `E-TYP-08` in Zeile 1, `E-FORM-03` in Zeile 2 |
| PREV-10 | p | Startwert eines `prev`: E-REIN-05, auch für einen Operator mit Zustand und für eine Wirkung (Probe F55, F71, F72). | Was im Startwert eines `prev` nicht rein ist, ist `E-REIN-05`, auch ein Operator mit Zustand und eine Wirkung. | `(let [a (prev a (every-when true 1))] a)` → `E-REIN-05` in Zeile 1 |
| EACH-04 | d | Angaben: `:index i`, `:key ausdruck`, `:wrap true`. | Ein `for-each` kennt die Angaben `:index i`, `:key ausdruck` und `:wrap true`. | `(for-each [x [5 6 7] :index i] (* i x))` → `[0\|6\|14]` |
| EACH-12 | d | Zwei Formen: Liste im `prev` (überall) und Zustand im Element-Körper (`prev` oder Operator mit Zustand im `for-each`). | Zustand pro Element hat zwei Formen: eine Liste in einem `prev`, die überall stehen kann, und Zustand im Element-Körper eines `for-each`, als `prev` oder als Operator mit Zustand. | `(let [xs (append (prev xs (list Int)) [1])] (count xs))` → 1, 2, 3 |
| EACH-19 | d | Ausblenden über `retain`. | Elemente blendet man über `retain` aus, ohne dass ihr Zustand endet. | `(for-each [x (retain [1 2 3] (fn [x] (< 1 x)))] (prev x 0))` → hält an `library`; mit Pull Request 199 bekommt EACH-19 ein anderes Beispiel, und dieses wird ein Fehler (FADE-46) |
| EACH-32 | d | Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand. | Im Körper eines `for-each` über Events ist auch jeder andere Zustand `E-ZUSTAND-01`: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig und nativer Zustand. | `(let [noten (port midi noten)] (for-each [n noten] (if (< 0 n) (entered?) false)))` → hält an `sources` |
| FN-18 | p | Für `(entered?)`: Zweig, Element-Körper, Körper eines `every-when` und unter einem `reset-when`; | Den Hinweis auf eine Funktion, die in einem anderen Kontext aufgerufen wird, als sie steht, gibt es für `(entered?)` an einem Zweig, einem Element-Körper, dem Körper eines `every-when` und unter einem `reset-when`. | `(let [f (fn [] (entered?))] (if true (f) false))` → `W-HINWEIS-03` in Zeile 2; true, false, false |
| FN-19 | p | für `tick-dt` und `tick-rate`: Körper eines `every-when`, auch über `every`; | Den Hinweis auf eine Funktion, die in einem anderen Kontext aufgerufen wird, als sie steht, gibt es für `tick-dt` und `tick-rate` am Körper eines `every-when`, auch über `every`. | `(let [an (not (prev an true)) f (fn [] tick-dt)] (every-when an (f)))` → `W-HINWEIS-03` in Zeile 3, hält an `time-values` |
| FN-20 | p | für `random` und `new-id`: jede andere Aufrufstelle. | Den Hinweis auf eine Funktion, die in einem anderen Kontext aufgerufen wird, als sie steht, gibt es für `random` und `new-id` an jeder Aufrufstelle außer ihrem Ort. | `(let [r (fn [] (random 1))] (+ (r) (r)))` → hält an `library` |
| DEFOP-03 | p | Parameter, die Aufruf-Instanz; | Der Kontext eines Parameters ist die Aufruf-Instanz. | `(defop vorher [(x Int)] -> Int (prev x 0))` mit `(let [t (+ (prev t 0) 1)] (vorher (* t 21)))` → 0, 21, 42 |
| DEFOP-20 | p | Eine Zelle je Name, dort wo er definiert ist, wie beim fn; der Operator liest nur und bleibt rein. | Blickt ein `prev` im Körper eines Operators auf einen Namen, den der Körper nicht bindet, liegt seine Zelle wie beim `fn` dort, wo der Name definiert ist, und der Operator liest sie nur und bleibt rein. | `(defop p [] -> Float (prev tick-dt 0.0))` mit `(let [f (fn [] (p))] (f))` → hält an `time-values` |
| PURE-13 | p | Ausdrücke und Delegates in Deklarationen, außer dem Körper einer Deklaration mit eigener Island (`Test … :run`): E-REIN-03 (F35). | Was in einem Ausdruck oder Delegate einer Deklaration nicht rein ist, ist `E-REIN-03`, außer im Körper einer Deklaration mit eigener Island (`Test … :run`). | die `Venue` mit `(smooth (control helligkeit) 0.2)` aus der Notiz → hält an `library` |
| PURE-19 | p | Körper eines `defop` mit `:pure`: E-REIN-06 (F56, F69, F74). | Was im Körper eines `defop` mit `:pure` nicht rein ist, ist `E-REIN-06`. | `traege` mit `prev` unter `:pure` → `E-REIN-06` in Zeile 3 |
| PURE-33 | p | Ebenso ein `fn` unter `:pure`, in einer Methode oder in einem rekursiven Operator. | Auch ein `fn` unter `:pure`, in einer Methode oder in einem rekursiven Operator bekommt seinen Befund neben dem der Stelle, in der er liegt. | `(defop p [(x Int)] -> Int :pure (let [f (fn [y] (prev y 0))] (f x)))` mit `(p 1)` → `E-REIN-01` und `E-REIN-06` in Zeile 2 |
| PURE-34 | p | So überall, wo Reinheit verlangt ist. | Überall, wo Reinheit verlangt ist, steht der Befund in der Zeile der Zelle, nicht in der Zeile des Kopfs der Stelle. | `(let [f (fn [x] (+ 1 (prev x 0)))] (f 1))` über drei Zeilen → `E-REIN-01` in Zeile 3 |
| PURE-35 | p | ein Code je Stelle, gleich ob Zustand, Wirkung oder Gelesenes. | Jede Stelle, an der Reinheit verlangt ist, hat einen Code, gleich ob dort Zustand, eine Wirkung oder Gelesenes steht. | `(let [a (prev a (let [b 1] (prev b 0)))] a)` → `E-REIN-05` in Zeile 1 |
| ENUM-03 | d | `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. | Ein Enum hat die Gestalt `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, mit großgeschriebenen Fällen. | `(defenum Modus (Ruhe) (Wild))` mit `(match (Wild) ((Ruhe) 0) ((Wild) 1))` → 1 |
| ENUM-04 | d | `Ok`, `Err`, `Some`, `None` ebenso (W10). | Auch die Fälle `Ok`, `Err`, `Some` und `None` werden großgeschrieben. | `(let [x (Some 1)] x)` → hält an `library` |
| REC-05 | d | `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor. | Ein Record hat die Gestalt `(defrecord Dot (id Int) (pos Vec2))`, mit Feldern ohne Vektor. | `(defrecord Dot (id Int) (x Float))` mit `(let [d (Dot :id 1 :x 0.5)] d.x)` → 0.5 |
| REC-06 | d | Angaben am Feld: `:else wert`, `:was [alt …]`; am Record `:version n` (W10, E17). | Ein Feld kann `:else wert` und `:was [alt …]` tragen, ein Record `:version n`. | `Dot` mit `:version 2` und `(x Float :else 0.0 :was [px])` → 0.5 |
| IFACE-06 | d | `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)` (W10). | Interface, Instanz und `derive` haben die Gestalt `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))` und `(derive Lerp Look)`. | `Mischen` mit einer Instanz für `Float` und `(mischen 1.0 2.0)` → 1.5 |
| ISLAND-03 | p | Zustellung: erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist | Eine Nachricht liest der erste Tick des Empfängers nach ihrer Sendezeit, der noch nicht gerechnet ist. | `deliver(120, 0, 0), deliver(120, 2116799999, 0), deliver(120, 2116800000, 0), deliver(120, 2116800001, 0)` → `(1, 1, 2, 2)` |
| ISLAND-20 | d | Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (…) und Bildtakt (…). | Es gibt zwei Arten Takt und eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und den Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60). | `(defisland a :tick 120 :tick :display …)` → `E-FORM-03` in Zeile 1 |
| PORT-28 | d | Keine automatische Glättung | Was ein Programm aus einem Control liest, wird nicht von selbst geglättet. | `(Control helligkeit :default 0.8) (smooth (control helligkeit) 0.02)` → hält an `library` |
| COLL-28 | d | `filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, `:max` ist Pflicht), `iterate-all` (alle Stufen samt Startwert). | Die eingebauten Operatoren mit Delegate sind `filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, `:max` ist Pflicht) und `iterate-all` (alle Stufen samt Startwert). | `(filter [1 2 3 4] (fn [x] (< 2 x)))` → `[3\|4]` |
| GPU-22 | d | Zeile „GPU-fähig“ von 9.4: abgeleitet aus „Körper in der Teilmenge für WGSL (W7)“, je Ausprägung, als Zusage am `defop` `:gpu`. | Ob eine Ausprägung eines Operators GPU-fähig ist, leitet der Compiler daraus ab, ob ihr Körper in der Teilmenge für WGSL liegt; `:gpu` am `defop` ist die Zusage dafür. | `zaehle` über `fold`, `(zaehle 3)` → 3.0 |
| GPU-26 | d | `:key` am `for-each` über einen GPU-Pool | Ein `:key` am `for-each` über einen GPU-Pool ist ein Fehler. | `(let [ps (pool Int :capacity 4)] (for-each [t ps :key t] (prev t 0)))` → `E-GPU-01` in Zeile 2 |
| GPU-27 | d | Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert | Eine Schrittzahl oder ein Abbruch auf oberster Ebene nach einem GPU-Wert ist ein Fehler. | `iterate` mit `(count a)` über ein Raster → `E-GPU-02` in Zeile 2 (2 × 2) |
| GPU-28 | d | Feld wechselnder Größe im GPU-Delegate lesen | Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler. | `draw-strokes` mit `(length-of s.curve)` → hält an `library` |
| GPU-29 | d | etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld) | Im GPU-Körper etwas anzulegen oder zu speichern, etwa eine `Seq` in ein Feld, ist ein Fehler. | `(generate (rel 1.0) (fn [p] (sum (list p.uv.x p.uv.y))))` → `E-GPU-04` in Zeile 1 (2 × 1) |
| GPU-30 | d | `if` oder `match` über ein Raster | Ein `if`, dessen Bedingung ein Raster ist, und ein `match` über ein Raster sind ein Fehler. | das Programm von Karte 6 → `E-LIFT-01` in Zeile 4 (2 × 2) |
| GPU-31 | d | Operator mit Zustand geliftet | Ein Operator mit Zustand, über ein Raster geliftet, ist ein Fehler. | `glatt` mit `prev`, aufgerufen mit einem Raster → `E-LIFT-02` in Zeile 3 (2 × 1) |
| GPU-32 | d | GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island | GPU-Zustand, ein GPU-Pool oder ein `readback` in einer `:exact`-Island ist ein Fehler. | `prev` über einem Raster in einer Island mit `:replicate :exact` → hält an `island-rasters` |
| GPU-33 | d | Feld vom Typ `Id` im Element eines GPU-Pools | Ein Feld vom Typ `Id` im Element eines GPU-Pools ist ein Fehler. | `(defrecord Teilchen (id Id) (x Float))` mit `(count (pool Teilchen :capacity 4))` → `E-GPU-08` in Zeile 2 |
| GPU-34 | d | `fold` über einen GPU-Pool | Ein `fold` über einen GPU-Pool ist ein Fehler. | `(fold 0.0 ps (fn [acc p] (+ acc p)))` über einen GPU-Pool → `E-GPU-09` in Zeile 2 |
| GPU-35 | d | nativer Operator pro Element | Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler. | `(for-each [t ps] (schubse t))` → hält an `library` |
| GPU-36 | d | `send` pro Element im GPU-Körper | Ein `send` pro Element im GPU-Körper ist ein Fehler. | die Sitzung `pycon`: `(for-each [p ps] (send p -> treffer))` über einen GPU-Pool → `E-GPU-12` in Zeile 2; über einen Pool mit `:domain :cpu` kein Befund, hält an `main-ports` (mit Pull Request 212 Werte und Wirkungen) |
| GPU-37 | d | Rekursion im GPU-Körper | Rekursion im GPU-Körper ist ein Fehler. | `potenz` rekursiv im Delegate von `generate` → `E-GPU-06` in Zeile 2 (2 × 1) |
| GPU-38 | d | `for-each` über zwei Pools | Ein `for-each` über zwei Pools, von denen einer auf der GPU liegt, ist ein Fehler. | `(for-each [p a q b] (+ p q))` über zwei GPU-Pools → `E-GPU-10` in Zeile 3 |
| GPU-39 | d | Geometrie im Delegate lesen | Geometrie im GPU-Delegate zu lesen ist ein Fehler. | `(generate (rel 1.0) (fn [p] (length-of linie)))` → hält an `library` |
| GPU-40 | d | `sample` mit Filter auf `Int`, `Bool`, Enum | Ein `sample` mit Filter auf einem Raster aus `Int`, `Bool` oder einem Enum ist ein Fehler. | `(sample maske (vec2 0.5 0.5))` mit einer Maske aus `Bool` → `E-GPU-14` in Zeile 2 (2 × 1) |
| GPU-41 | d | Strings, Maps, Listen wechselnder Länge im GPU-Körper | Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler. | `fold` über eine gefilterte Liste im Delegate von `generate` → `E-GPU-04` in Zeile 2 (2 × 1) |
| GPU-50 | d | `:latest` (Standard) oder `:delay k` (genau k Ticks; verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll). | Ein `readback` liest mit `:latest`, das ohne Angabe gilt, oder mit `:delay k` genau k Ticks später, und bei einer verfehlten Frist gilt der vorige Wert, mit Fehlerstatus und Eintrag im Protokoll. | `(readback (mean … t …) 0.0 :latest)` → 0.0, 1.0, 2.0 (2 × 1) |
| GPU-51 | d | Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`). | Was ein `readback` liefert, hat nach seinen Dimensionen einen Typ: mit null Dimensionen einen Wert, mit einer ein `Array`, aus einer Textur ein `Image`, mit einem Hinweis auf die Kosten und auf `:scale`. | `(readback a 0.0)` mit einem Raster `a` → `W-HINWEIS-11` in Zeile 2, hält an `library` |
| GPU-52 | d | In einer `:exact`-Island ein Fehler. | kein eigener Satz: `status: dropped`, weil der neue Satz von GPU-32 `readback` in einer `:exact`-Island nennt; das Beispiel geht an GPU-32 | `readback` in einer Island mit `:replicate :exact` → hält an `island-rasters` |
| RASTER-31 | d | Nur Texel-Operatoren: rein, nur Texel-Typen (…), keine Raster-Parameter, keine Delegates. | Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), ohne Raster-Parameter und ohne Delegates. | `halb` über ein Raster 2 × 2 → `2x2[0.5;1.0\|1.5;2.0]` |
| RASTER-37 | d | Für Texturen: `select` oder `(finite x ersatz)`. | Für eine Wahl je Texel einer Textur gibt es `select` und `(finite x ersatz)`. | `(select (< 2.5 a) a 0.0)` → `2x2[0.0;0.0\|3.0;4.0]` |
| RASTER-39 | d | Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`). | Auf oberster Ebene ist die Bedingung einer Form ein Wert auf der CPU; ein Wert der GPU kommt nur über `readback` dorthin. | `(if (< 0.5 (mean a :else 0.0)) 1 2)` → `E-LIFT-01` in Zeile 2 (2 × 2) |
| RASTER-40 | d | Im Körper eines `for-each` über eine GPU-Sammlung: Wert des Elements. | Im Körper eines `for-each` über eine GPU-Sammlung ist die Bedingung einer Form der Wert des Elements. | `(for-each [x ps] (if (< 0.5 x) 1.0 0.0))` über einen GPU-Pool mit 0.25 und 0.75 → `gpu<0.0\|1.0>` |
| RASTER-42 | d | Randregel pro Lesezugriff: `:edge :clamp` (Standard), `:zero`, `:wrap`, `:mirror`. | Jeder Lesezugriff auf ein Raster hat eine Randregel: `:edge :clamp`, das ohne Angabe gilt, `:zero`, `:wrap` oder `:mirror`. | `(texel r (ivec3 -1 0 0))` mit `r` = `[10 20 30]` → `gpu[10]` |
| RASTER-48 | d | Int, Bool, Enum: `texel` oder `:filter :nearest`. | Ein Raster aus `Int`, `Bool` oder einem Enum liest man mit `texel` oder mit `:filter :nearest`. | `(sample b (vec2 0.75 0.5) :filter :nearest)` über `Int` → `gpu[1]` (2 × 1) |
| RASTER-50 | d | Formate nach Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, Int und Enum 32 Bit Integer, Bool 8 Bit; `:format` überschreibt. | Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es. | `(generate (rel 1.0) (fn [p] 0.1))` → `2x1[0.10000000149011612;0.10000000149011612]` |
| RASTER-60 | d | Gilt auch ohne Swap bei geänderter Bezugsgröße (Ergänzung zu E9). | Die Größe eines Rasters wird auch ohne Swap umgerechnet, wenn sich die Bezugsgröße ändert. | das Beispiel der Notiz mit `(rel k)` → hält an `NR-84` (4 × 1) |

### Zweite Art: ohne eigenen Bezug

| Regel | St. | heute | neu | Beispiel → Ergebnis |
| --- | --- | --- | --- | --- |
| ENTER-04 | p | Das Bit ist Zustand des umgebenden Kontexts. | Ob ein Kontext bei der vorigen Aktivierung seines umgebenden Kontexts aktiv war, hält ein Bit im Zustand des umgebenden Kontexts. | das Beispiel mit der Pause in Tick 3 → true, false, false, false |
| ENTER-07 | p | innerhalb ist es durchsichtig. | Innerhalb eines Kontexts ist ein `reset-when` für `(entered?)` durchsichtig. | `(reset-when true (entered?))` → true, false, false |
| EACH-02 | d | Das Ergebnis ist der Wert des Körpers pro Element. | Das Ergebnis eines `for-each` ist der Wert seines Körpers pro Element. | `(for-each [x [1 2 3]] (< x 2))` → `[true\|false\|false]` |
| EACH-18 | d | Er endet im ersten Tick, in dem der `for-each` läuft und der Schlüssel fehlt; kommt der Schlüssel wieder, beginnt er mit dem Startwert. | Der Zustand eines Elements endet im ersten Tick, in dem der `for-each` läuft und sein Schlüssel fehlt; kommt der Schlüssel wieder, beginnt der Zustand mit dem Startwert. | der Zähler je Schlüssel, 7 fehlt in Tick 3 → `[1\|1]`, `[2\|2]`, `[3]`, `[4\|1]` |
| EACH-36 | d | Fehlt sie, läuft kein Element, und alle Elemente bleiben bestehen: … | Fehlt einem `for-each` seine Sammlung, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn). | `(for-each [s striche :key s] …)` über einen Port → hält an `sources` |
| FN-02 | p | Er definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen. | Ein `fn` definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen. | `(let [f (fn [x] (prev x 0))] (f 1))` → `E-REIN-01` in Zeile 1 |
| FN-04 | p | Ihr Ergebnis hängt nur an den Argumenten und an dem, was sie an ihrem Ort einfängt und liest. | Das Ergebnis einer Funktion hängt nur an ihren Argumenten und an dem, was sie an ihrem Ort einfängt und liest. | `f` mit `(prev n 0)` unter `(reset-when true (f 0))` → 0, 1, 2 |
| FN-14 | p | Ruft er einen Operator auf, der sendet, ist es E-REIN-02. | Ruft ein `fn` einen Operator auf, der sendet, ist es `E-REIN-02`. | `(let [f (fn [t] (warne t))] (f "zu laut"))` → hält an `library` |
| FN-30 | d | Einen zweiten Typ gibt es nicht. | Einen zweiten Funktionstyp, etwa `Op` für übergebene Operatoren mit Zustand, gibt es nicht. | `(defop je [(f (Op [Float] Float))] -> Float 1.0)` → `E-TYP-03` in Zeile 1 |
| DEFOP-04 | p | Das gilt für alles, was in einem Zweig definiert ist, auch für dort aufgerufene Operatoren mit Zustand. | Dass Zustand nur läuft, wenn sein Kontext aktiv ist, und sonst einfriert, gilt für alles, was in einem Zweig definiert ist, auch für dort aufgerufene Operatoren mit Zustand. | `zaehler` in einem Zweig, der jeden zweiten Tick läuft → 1, 0, 2, 0, 3 |
| PURE-08 | p | Über einen Aufruf gilt derselbe Code wie direkt. | Wo Reinheit verlangt ist, gilt über einen Aufruf derselbe Code wie direkt. | `(let [f (fn [c] (every-when c 1))] (f true))` → `E-REIN-01` in Zeile 1 |
| PURE-24 | p | Für eine Methode steht er in der Instanz (…), für Rekursion an der Zelle oder Wirkung, und der Satz nennt den rekursiven Aufruf. | Für eine Methode steht der Befund in der Instanz (nf-abschluss 4, Durchgespielt: „Fehler an der Instanz“), für Rekursion an der Zelle oder Wirkung, und seine Meldung nennt den rekursiven Aufruf. | `zaehle` in einer Instanz ruft `zaehler` → `E-FREI-01` in Zeile 4 |
| PURE-26 | p | Ist er rein, ist das erlaubt, auch wenn er liest: … | Ist ein rekursiver Operator rein, ist das erlaubt, auch wenn er liest: `(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))` ergibt `(hoch 3)` = 8. | `(hoch 3)` → 8 |
| PURE-27 | p | Mit Zustand oder Wirkung, auch über einen Aufruf, ist er E-REKURSION-01. | Ein rekursiver Operator mit Zustand oder Wirkung, auch über einen Aufruf, ist `E-REKURSION-01`. | `(defop f [(x Int)] -> Int (+ (prev x 0) (f x)))` → `E-REKURSION-01` in Zeile 2 |
| PURE-30 | p | Für die Tiefe gilt dasselbe. | Die Grenze der Rekursionstiefe ist eine Grenze wie die Größe eines Werts: Sie lässt sich genau zählen, hängt an keiner Uhr und gehört zur Schrittfunktion, ihre Vorgabe ist großzügig, und die Island kann sie ändern. | `(tief 10)` → hält an `depth` |
| PURE-39 | p | Beides leitet der Compiler ab. | Ob ein Operator rein und ob er umgebungsfrei ist, leitet der Compiler ab. | `doppelt` im `fn`, `(f 3)` → 6 |
| PURE-41 | p | Es bleibt bei diesen zwei Zusagen. | Am `defop` gibt es zwei Zusagen, `:pure` und `:gpu`, und keine weitere. | `(defop doppelt [(x Int)] -> Int :umgebungsfrei (* x 2))` → `E-FORM-03` in Zeile 1 |
| PURE-42 | p | Für "umgebungsfrei" gibt es keine; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen. | Für „umgebungsfrei“ gibt es keine Zusage; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen. | `teste` in einer Instanz liest über zwei Aufrufe `(entered?)` → `E-FREI-01` in Zeile 6 |
| PURE-45 | p | Sie sind umgebungsfrei. | Methoden von Interfaces sind umgebungsfrei. | eine Methode, die `(entered?)` liest → `E-FREI-01` in Zeile 4 |
| PURE-47 | p | Das ist ein Fehler; der Ausdruck hat in diesem Tick keinen Wert. | Erreicht ein Aufruf die Grenze der Rekursionstiefe, ist das ein Fehler, und der Ausdruck hat in diesem Tick keinen Wert. | `(+ 1 (tief 100000))` → hält an `depth` |
| PURE-48 | p | An der Zeit scheitert dagegen nichts. | An der Zeit, die ein Tick zum Rechnen braucht, scheitert kein Ausdruck. | `(fib 4)` → 3 |
| PURE-50 | p | An der Signatur steht davon nichts. | Was ein Operator lesen darf und liest, steht nicht an seiner Signatur. | `(if (nie) false (frisch))` → true, false |
| MATCH-08 | d | Außer in `:develop` darf, wie bei jeder Baustelle, kein Ausgang davon abhängen. | Außer in `:develop` darf, wie bei jeder Baustelle, kein Ausgang von einem `match` abhängen, dem Fälle fehlen. | `(output main (match m ((Ruhe) 0.0) ((Wild) 1.0)))` mit einem Fall `(Aus)` → hält an `outputs` |
| COLL-09 | d | `for-each` und `filter` über sie liefern wieder eine, `fold` und Aggregate verbrauchen sie. | `for-each` und `filter` über eine `Seq` liefern wieder eine `Seq`, `fold` und Aggregate verbrauchen sie. | `(for-each [i (filter (range 4) (fn [i] (< 1 i))) :key i] (prev i 0))` → `E-SAMMLUNG-06` in Zeile 1 |
| COLL-27 | d | Steht an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`. | Steht in `(append xs ys)` an der Stelle von `ys` ein Element, ist es `E-TYP-07`, mit dem Vorschlag `(list …)`. | `(append (list 1 2) 3)` → `E-TYP-07` in Zeile 1 |
| COLL-42 | d | Ohne `:max` ist es `E-SCHLEIFE-01` (F10). | Ein `iterate-until` ohne `:max` ist `E-SCHLEIFE-01` (F10). | `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)))` → `E-SCHLEIFE-01` in Zeile 1 |
| GPU-10 | d | Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung. | Was auf der GPU nicht geht, ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung. | `fold` über einen GPU-Pool → `E-GPU-09` in Zeile 2 |
| RASTER-44 | d | Mit `:zero` ist es der neutrale Wert des Texel-Typs: … | Außerhalb des Rasters liest `:zero` den neutralen Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so. | `(texel r (ivec3 3 0 0) :edge :zero)` → `gpu[0]` |
| RASTER-45 | d | Mit `:wrap` ist es der Texel beim Index modulo der Größe. | Außerhalb des Rasters liest `:wrap` den Texel beim Index modulo der Größe. | `(texel r (ivec3 -1 0 0) :edge :wrap)` → `gpu[30]` |
| RASTER-46 | d | Mit `:mirror` ist es der gespiegelte Texel, und der Randtexel kommt dabei zweimal vor. | Außerhalb des Rasters liest `:mirror` den gespiegelten Texel, und der Randtexel kommt dabei zweimal vor. | `(texel r (ivec3 -1 0 0) :edge :mirror)` → `gpu[10]` |

Die Beispiele bleiben, wie sie sind; keine Regel bekommt ein neues, außer wo Anhang A oder die Karten 1 bis 3 es sagen.
