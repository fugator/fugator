# Bibliothek Teil 2, Operatoren mit Zustand: Fragen zum Entscheiden

Paket Bibliothek Teil 2, Operatoren mit Zustand, [Issue #378](https://github.com/fugator/fugator/issues/378). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Teil 2 der Bibliothek ist in drei Pakete geteilt: „Rechnen und Farbe“ (Pull Request 349, gebaut), „Text und Daten“ (Pull Request 374, vorbereitet) und dieses. So geschnitten hat es der Koordinator, nicht du. Dieses Paket bringt, was sich etwas merkt:

1. **Kanten**: `rising`, `falling`, `changed?`, `became?`, `added`, `removed`, und den Hinweis zu Kanten, die jemand von Hand schreibt;
2. **Zeit in einem Kontext**: `first?`, `time-true`, und was `age` heißt;
3. **Glätten**: `smooth` und `debounce`;
4. **Verlauf und Takt**: `history`, `gather`, `pulse-every` mit `:phase`, `pulse-rate`, und den Hinweis zu `history` im Körper eines `every-when`;
5. **zwei Umschreibungen** aus `kern.md` 1.2: `hold-when` und `(prev x start :reset c)`;
6. **`:max-dt`** an einer Island;
7. **`ease`**, das sich nichts merkt, aber von Pull Request 348 hierher kommt.

**Stand.** `python model/spec.py run` über die 30 Dateien in `korpus/neu/`: An einem Operator dieses Pakets hält das Modell an acht Stellen in sechs Dateien an, fünfmal an `smooth` (`16-abend`, `18-klang`, SZ-02, SZ-06-modul, SZ-07), je einmal an `history` (`18-klang`), `rising` und `age` (SZ-05). Unter den Empfehlungen bleibt davon `age` stehen (Karte 2). Bei `smooth` nimmt der Prüfer die Zeilen an; welche Zahl herauskommt, hängt an [[NR-77]], denn darin steht `exp`.

**Der Maßstab.** SZ-07 blendet das Saallicht in einem Zwanzigstel einer Sekunde. SZ-05 zählt, wie viele Besucher dem Sensor nahe kommen, und merkt nach zwei Sekunden, dass der Sensor schweigt. `32-scopes` schaltet weiter, wenn die Bühne zehn Sekunden dunkel war, und `14-kamera` mischt das Kamerabild mit sich selbst von vor einer Sekunde. Mit diesem Paket ist bei allen vier bestimmt, was sie rechnen, bis auf die Sensoren und Kameras selbst und die Bits von `exp`.

**So liest du es.** Fünf Punkte bekommen eine Karte, weil ein Programm von der Bühne unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder etwas anderes zeigt (ADR-0079 Satz 1): was die Zeit in `smooth` heißt (Karte 1), wessen Alter `age` nennt (Karte 2), ob `time-true` eine Dauer oder eine Zahl gibt (Karte 3) wo in `history` der neueste Wert steht (Karte 4) und was darin steht, bevor es so viele Werte gab (Karte 5). Die Wurzeln und Konflikte W1 bis W5 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P14 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An zwei Punkten zweifle ich, ob man ihre Antwort spürt (W3, P14); sie sagen es, und du kannst für sie eine Karte verlangen (ADR-0079 Satz 5). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N43.

**Wie gerechnet ist.** Fast jeder Operator hier lässt sich in Fuga selbst schreiben, aus `prev`, `if` und `tick-dt`. Die Ergebnisse in den Tabellen habe ich deshalb nicht nur von Hand aus den Sätzen berechnet: Wo es ging, habe ich den Operator als `defop` geschrieben und das Modell an `main` rechnen lassen (die Texte stehen unter „Belege“). Wo das Modell nicht hinkommt, steht es dabei. In den Beispielen steht `t` für den Zähler der Ticks, `t (+ (prev t 0) 1)`, also 1 im ersten Tick; `main` hat 60 Ticks je Sekunde. „F F W F“ steht für falsch, falsch, wahr, falsch in den Ticks 1 bis 4.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Alles hier außer `smooth` rechnet mit Wahrheitswerten, ganzen Zahlen und Dauern oder mit `+`, `*` und Vergleichen an `Float`, und damit ist das Bit bestimmt. In `smooth` steht `exp`; auf welches Bit es rundet, ist [[NR-77]], und das Modell hält dort an. [[ZS-29]] (Der Zustand kehrt zurück) und die Regeln des Swaps gelten für diese Operatoren wie für jeden mit Zustand, denn sie halten nichts, was nicht ein `prev` hält (Z1). [[ZS-19]] berührt das Paket nicht: `gather` sammelt, was ein Port liefert, und ändert nicht, was ankommt. `:max-dt` ändert, wie groß `tick-dt` außerhalb von `:exact` höchstens wird, und das sagt [[ISLAND-28]] schon. Die Gesetze [[ZS-20]] bis [[ZS-24]] gelten: Jeder Operator steht für einen Text aus Kernformen. Zwei Empfehlungen verengen entschiedenen Text: Karte 2 A liest `age` in der Liste von `kern.md` 4.4 Nr. 6 anders, und W1 ersetzt die Schreibweise `(removed xs schlüssel)` aus E7. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Die Grenze

Was die Dokumente vor diesem hierher gegeben haben, und was damit geschieht:

| Was | Woher | Wohin | Warum |
| --- | --- | --- | --- |
| `first?`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed` | `kern.md` 4.4 Nr. 6, `bibliothek-1.md`, Pull Request 343 (Kern-Rest) | hierher | Der ganze Satz von `kern.md` gehört diesem Paket; so ist es mit Kern-Rest abgesprochen. |
| `age` | dieselbe Stelle | Karte 2 | Zwei entschiedene Texte meinen zwei verschiedene Dinge. |
| `smooth`, `history` | `bibliothek-1.md` | hierher | |
| `debounce` | `19-fehler` Zeile 28 | hierher | Kein entschiedener Text nennt es; es ist ein Dreizeiler aus dem, was hier steht (P4). |
| `gather`, `pulse-every` mit `:phase`, `pulse-rate` | E14 (`korpus/befunde.md`) | hierher | `pulse-every` ohne `:phase` steht schon in [[EVERY-14]]. |
| `hold-when`, `(prev x start :reset c)` | `kern.md` 1.2 | hierher | Die Bedeutung ist entschieden, es fehlt die Schreibweise (P11, P12). |
| `:max-dt` mit einem anderen Wert als 100 ms | `bibliothek-1.md` Z2, `bibliothek-2.md` | hierher (P13) | |
| `ease` | Pull Request 348 | hierher (P14) | Die Kurven zwischen zwei Schlüsseln bringt jenes Paket; `ease` verzieht die Zeit einer ganzen Animation. |
| `smooth` über einem Wert auf der GPU | Pull Request 365 | hierher (W2) | |
| `delay`, Zustand in nativem Code | `bibliothek-1.md` | Paket Native Operatoren (NJ) | |
| `(ok? q)`, `(ready? q)`, das Alter einer Quelle | NE 5.2b | Geräte und Ausgänge | Karte 2 A |

## Einteilung: welche Punkte eine Karte bekommen

Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist. Karte 2 kommt vor Karte 3, weil beide dieselbe Zeile in SZ-05 lesen.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Was heißt die Zeit in `(smooth x 0.05)`? | SZ-07 Zeile 56 `(send (smooth licht 0.05) -> licht)`: Das Saallicht geht von 0.8 auf 0 | A (Zeitkonstante): Nach 0.05 s steht es noch bei 0.29, dunkel ist es nach 0.23 s. B (Ankunft): Nach 0.05 s ist es dunkel | keiner; die Formel in `korpus/08-smooth` |
| 2 | Wessen Alter ist `age`? | SZ-05 Zeile 21 `(< 2.0 (seconds (age sensor)))`: Der Sensor schweigt 20 s | A (das der Quelle): SZ-05 wie geschrieben. B (das des Kontexts, in dem es steht): `E-AUFRUF-01`. C (das eines Werts): Wer zwei Sekunden still steht, gilt als weg | `kern.md` 4.4 Nr. 6 und E7 gegen NE1 Punkt 2; `kern.md` K1 Regel 4 |
| 3 | Gibt `time-true` eine Dauer oder eine Zahl in Sekunden? | 32-scopes Zeile 37 `(> (time-true dunkel) 10.0)` | A (Dauer): `E-TYP-09`; es heißt `(seconds 10.0)`. B (Zahl): wie geschrieben | keiner; [[TIME-04]] als Vorbild |
| 4 | Wo in `history` steht der neueste Wert? | 14-kamera Zeile 17 und 18 `(history keyed :depth 30)`, `(at past 29)` | A (vorn): `(at past 29)` ist das Bild von vor einer Sekunde, man sieht das Echo. B (hinten): Es ist das Bild von jetzt, man sieht kein Echo | `kern.md` K6, das die Folge nicht nennt |
| 5 | Was steht in `history`, bevor es n Werte gab? | dieselben Zeilen, in der ersten Sekunde nach dem Start | A (der älteste, den es gibt): Das erste Bild steht eine Sekunde lang als Geist im Echo, dann läuft es. B (nichts, die Liste ist kürzer): Das Echo setzt nach einer Sekunde ein | `kern.md` K6: „gehört zu NM“ |

Ohne Karte bleiben die Wurzeln und Konflikte, die kleinen Fragen und die Folgerungen: Kein Programm von der Bühne bekommt unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Fehler oder zeigt etwas anderes. Der Hinweis in W3 trifft drei Programme in `korpus/neu/` und eines auf der Seite von SZ-07; er ist kein Fehler, und sie laufen weiter. Weil man ihn beim Schreiben sieht, zweifle ich dort.

## Was schon gilt

- **Kanten.** `kern.md` 4.4 Nr. 6: „Es gibt keinen Austritt im Kern. Bibliothek auf `prev`: `first?`, `age`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed` (E7). Kanten-Operatoren feuern nie bei ihrer Entstehung (B1 Regel 4).“ B1 Regel 4 (`korpus/befunde.md`): „`rising`, `falling`, `changed?`, `became?`, `added` und `removed` vergleichen beim ersten Mal mit dem aktuellen Wert. Wer die Entstehung als Kante will, schreibt `(entered?)` dazu. Für von Hand geschriebene Kanten mit festem Startwert gibt es einen Lint.“ E7: „`(falling c)` für Zweige, `(removed xs schlüssel)` für Elemente (mit letzten Werten).“ Hieraus werden N4, N5 und N8.
- **`prev`.** „`(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.“ ([[PREV-01]]). „Er läuft nur, wenn der Kontext aktiv ist, sonst friert er ein.“ ([[PREV-03]]).
- **Eintritt.** „`(entered?)` ist ein im Tick fester Wert: wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war.“ ([[ENTER-01]]).
- **Zeit.** „`tick-dt` ist eine `Duration`.“ ([[TIME-04]]). „In einem Zweig, der pausiert, steht die Zeit: Läuft er wieder, ist `tick-dt` dort das äußere `tick-dt` dieses Ticks.“ ([[EVERY-13]]). „`tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.“ ([[EVERY-07]]).
- **Geändert.** `ne-abschluss.md` 6.5: „Für "hat sich geändert" (Rechnen nur bei Änderung, `changed?`) wird bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung.“ „Ein Wert ändert sich, wenn er neu gerechnet oder neu geliefert wird und danach bitweise ein anderer ist als davor.“ ([[INCR-10]]).
- **`history`.** `kern.md` K6: „`(history x :depth n)` ist ein nativer Operator der Bibliothek mit Zustand und liefert die letzten n Werte von `x`; `n` ist eine Strukturstelle (W8). Womit die Plätze gefüllt sind, bevor n Werte da waren, gehört zu NM.“
- **Takte.** E14: „Bibliothek: `(pulse-every n :phase k)`, `(pulse-rate hz)`, `(gather c events)` (Liste aller Events seit dem letzten `c`).“ und „Lint: `history` oder `delay` im Körper auf einem äußeren Namen.“ „`(pulse-every n)` zählt die Aktivierungen seines Kontexts und ist wahr, wenn ihre Zahl weniger 1 durch n teilbar ist.“ ([[EVERY-14]]).
- **Umschreibungen.** `kern.md` 1.2: „`(hold-when c k)` mit Startwert“ steht für „`(let [v (if c k (prev v start))] v)`“, und „`(prev x start :reset c)`“ für „`(if c start (prev x start))`, wirkt nur auf diesen Leser“.
- **`:max-dt`.** „Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms).“ ([[ISLAND-28]]).
- **Mischen.** „`(lerp a b w)` auf `Float` ist `(1 − w) · a + w · b`, gerechnet als `(+ (* (- 1.0 w) a) (* w b))`.“ ([[FADE-18]]).
- **Was nicht endlich ist.** `kern.md` 4.1 Nr. 8, Nachtrag: „Eine Zelle nimmt nichts an, was nicht endlich ist. Statt NaN oder Unendlich behält sie ihren alten Wert“. Ein einzelnes NaN aus einem Sensor bleibt deshalb nicht in `smooth` hängen.

## Die Fragen mit Karte

### Karte 1: Was heißt die Zeit in `(smooth x 0.05)`?

**Worum es geht.** `smooth` läuft einem Wert hinterher: In jedem Tick geht es einen Teil des Wegs, der noch fehlt. So macht es aus einem Sprung eine weiche Bewegung. In SZ-07 springt `licht` von 0.8 auf 0, wenn der Abend von `Standby` in die Show geht, und der Dimmer bekommt `(smooth licht 0.05)`.

**A (Empfehlung): eine Zeitkonstante.** Nach der Zeit t sind 63 % des Wegs geschafft, nach 3 · t 95 %, nach 4.6 · t 99 %. So rechnet `korpus/08-smooth`, und so heißt es bei Filtern in der Klangtechnik.

**B: die Zeit bis zur Ankunft.** Nach der Zeit t fehlt noch 1 % des Wegs. So liest man die Zahl, wenn man an eine Blende denkt, wie bei `:time` am `xfade`.

| Programm | A | B |
| --- | --- | --- |
| SZ-07, `licht` von 0.8 auf 0, Ticks 1 bis 6 nach dem Sprung (60 je Sekunde) | 0.573, 0.411, 0.294, 0.211, 0.151, 0.108 | 0.172, 0.037, 0.008, 0.002, 0.000, 0.000 |
| dasselbe an einem Dimmer mit 256 Stufen | 146, 105, 75, 54, 39, 28, dann 20, 14, 10, 7 | 44, 9, 2, 0 |
| SZ-07, bis 1 % fehlt | 0.23 s | 0.05 s |
| SZ-02 Zeile 29, `(smooth (control cutoff) 0.02)`, bis 1 % fehlt | 0.092 s | 0.020 s |
| SZ-06-modul Zeile 21, `(smooth (control tempo) 0.1)` nach einem Zug am Regler, bis 5 % fehlen | 0.30 s | 0.07 s |

Die Zahlen stehen auf Tausendstel gerundet; das genaue Bit hängt an [[NR-77]].

**Warum A.** Jedes Programm im Korpus ist nach `korpus/08` geschrieben, und die Werte dort (0.02 bis 0.5) sind die üblichen Zeitkonstanten: 0.05 s ist als Blende ein Flackern, als Zeitkonstante ein weiches Umschalten. Beide Lesarten kommen bei 30, 60 und 120 Bildern je Sekunde nach derselben Zeit an, auf einen Tick genau. **Gegenposition.** Unter A heißt 0.05 nicht, was man am Pult erwartet: „In 0.05 s aus“ ist es erst nach 0.23 s. Wer eine Blende mit festem Ende will, nimmt `xfade … :time` oder `ease`; `smooth` kommt streng genommen nie an.

**Nicht zur Wahl** steht eine Fassung ohne `exp`, w = dt / (t + dt): Sie wäre auf das Bit bestimmt, aber sie läuft je nach Bildrate anders schnell. SZ-07 bräuchte bis 1 % 0.33 s bei 30, 0.28 s bei 60 und 0.25 s bei 120 Bildern je Sekunde.

**Sätze:** N22 (unter B mit einem anderen w), N23 bis N25.

### Karte 2: Wessen Alter ist `age`?

**Worum es geht.** Zwei entschiedene Texte nennen `age` und meinen Verschiedenes. `kern.md` 4.4 Nr. 6 führt es in der Reihe `first?`, `age`, `rising` als „Bibliothek auf `prev`“, ohne zu sagen, wovon es das Alter ist; daneben steht die Zeit, seit der ein Kontext läuft, nahe. NE1 Punkt 2 (`ne-abschluss.md`) sagt von einer Quelle, einem Sensor oder einer Kamera: „Daneben liefert sie ihren Status als Wert: `(ok? q)`, `(ready? q)`, `(age q)`. Die Liste gehört zu NG.“ Beides zusammen geht nicht: „Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur“ (`kern.md` K1 Regel 4).

SZ-05 braucht das zweite:

```fuga
(let [still  (< 2.0 (seconds (age sensor)))            ; wie alt der letzte Wert ist
      nah    (and (not still) (< abstand 1.0))
      neu    (rising nah)]
```

**A (Empfehlung): das Alter einer Quelle.** `(age q)` ist die Zeit seit der letzten Nachricht der Quelle `q`; wie genau, sagt das Paket Geräte und Ausgänge mit `ok?` und `ready?`. Die Zeit, seit der ein Kontext läuft, schreibt man `(time-true true)`: „seit wann ist wahr wahr“.

**B: das Alter des Kontexts.** `(age)` ohne Argument ist die Zeit seit der ersten Aktivierung des Kontexts, in dem es steht. Der Status einer Quelle braucht dann einen anderen Namen.

**C: das Alter eines Werts.** `(age x)` ist die Zeit, seit der `x` sich nicht geändert hat.

| Programm | A | B | C |
| --- | --- | --- | --- |
| SZ-05 Zeile 21 `(age sensor)` | wie geschrieben; das Modell hält dort weiter an, bis das Paket Geräte da ist | `E-AUFRUF-01`: ein Argument zu viel | `sensor` ist eine Quelle, kein Wert; es heißt `(age abstand)` |
| SZ-05 bei 1:00, der Sensor schweigt 20 s | nach 2 s „niemand nah“, wie die Seite es verlangt | unter einem anderen Namen ebenso | nach 2 s „niemand nah“ |
| SZ-05, ein Besucher steht 3 s still bei 0.8 m, der Sensor misst weiter 0.8 | „nah“ | „nah“ | nach 2 s „niemand nah“, obwohl er da steht |
| SZ-01-modul Zeile 30, `alter`, „Sekunden seit dem Eintritt in die Szene“ | von Hand, oder `(seconds (time-true true))` | `(seconds (age))` | von Hand |

**Warum A.** SZ-05 und das alte `40` schreiben `age` mit einer Quelle dahinter; ohne Argument schreibt es kein Programm. C verwechselt einen Menschen, der stillsteht, mit einem toten Sensor. **Was A kostet.** Es verengt die Liste in `kern.md` 4.4 Nr. 6: `age` ist dann kein Operator auf `prev` mehr. Und `(time-true true)` ist ein Kniff, den man einmal gesehen haben muss; ein eigener Name für die Zeit im Kontext kann später dazukommen, ohne etwas zu brechen.

**Sätze:** N21; unter B und C ein anderer.

### Karte 3: Gibt `time-true` eine Dauer oder eine Zahl in Sekunden?

**Worum es geht.** `(time-true c)` ist, wie lange `c` schon ununterbrochen wahr ist. `32-scopes` schaltet damit den Ablauf weiter, wenn die Bühne lange genug dunkel war:

```fuga
lange  (> (time-true dunkel) 10.0)
```

**A (Empfehlung): eine Dauer,** `Duration`, wie `tick-dt` und wie `age` in SZ-05. Man vergleicht sie mit einer Dauer oder macht mit `seconds` eine Zahl daraus.

**B: eine Zahl in Sekunden,** `Float`, wie die Zeit, die man `smooth`, `:time` und `:for` gibt.

| Programm | A | B |
| --- | --- | --- |
| 32 Zeile 37 `(> (time-true dunkel) 10.0)` | `E-TYP-09`; `(> (time-true dunkel) (seconds 10.0))`, dazu `time` in `(use …)` | wie geschrieben |
| `(< 2.0 (seconds (time-true c)))`, wie SZ-05 Zeile 21 es mit `age` schreibt | wie geschrieben | `E-TYP-09` |
| `(* 0.1 (time-true c))` für etwas, das langsam wächst | `E-TYP-09`; `(* 0.1 (seconds (time-true c)))` | wie geschrieben |
| `(time-true (not (= t 3)))`, in Sekunden | 0, 1/60, 0, 0, 1/60 | 0, 1/60, 0, 0, 1/60 |

**Warum A.** Alles, was Fuga selbst an Zeit liefert, ist eine Dauer oder ein Zeitpunkt (`tick-dt`, `now`), und SZ-05 behandelt das Alter genauso. Zahlen in Sekunden stehen nur dort, wo ein Mensch sie hinschreibt. Unter B sähe man `(age sensor)` und `(time-true c)` nicht an, dass sie Verschiedenes geben. **Gegenposition.** In einer Zeile wie der in 32 ist `10.0` das, was man schreibt, und `(seconds 10.0)` das, woran man beim zweiten Mal denkt; der Fehler kommt aber sofort und nennt den Vorschlag. Die Genauigkeit spricht für keine der beiden: Gezählt wird auch unter B in Dauern, nur das Ergebnis ist gerundet.

**Sätze:** N19 und N20 (unter B „in Sekunden, als `Float`“).

### Karte 4: Wo in `history` steht der neueste Wert?

**Worum es geht.** `(history x :depth n)` ist eine Liste der letzten n Werte. `14-kamera` macht daraus ein Echo, das Bild von jetzt gemischt mit dem von vor einer Sekunde, bei 30 Bildern je Sekunde:

```fuga
past    (history keyed :depth 30)              ; Ring aus 30 Frames
old     (at past 29)]
(output main (mix keyed old (control echo))))
```

**A (Empfehlung): vorn, der neueste zuerst.** Platz 0 ist der Wert von jetzt, Platz k der von vor k Ticks.

**B: hinten, in der Folge der Zeit.** Platz 0 ist der älteste, der letzte Platz der von jetzt.

| Programm | A | B |
| --- | --- | --- |
| 14 Zeile 18 `(at past 29)` | das Bild von vor 29 Bildern: das Echo | das Bild von jetzt: kein Echo; es heißt `(at past 0)` |
| `(history t :depth 3)`, Ticks 1 bis 4 | [1 1 1], [2 1 1], [3 2 1], [4 3 2] | [1 1 1], [1 1 2], [1 2 3], [2 3 4] |
| 18 Zeile 86, `rms-of` über 256 Samples | gleich laut | gleich laut |
| eine Wellenform aus `verlauf` zeichnen, von links nach rechts | läuft rückwärts, bis man die Folge umdreht | läuft vorwärts |

**Warum A.** Der Platz ist das Alter in Ticks, und das bleibt so, wenn jemand die Tiefe ändert: Unter B zeigt `(at past 0)` ein anderes Bild, sobald jemand aus 30 eine 60 macht. 14 ist so geschrieben. **Gegenposition.** Klang und Kurven denkt man in der Folge der Zeit; B passt dort, ohne die Liste umzudrehen.

**Sätze:** N27.

### Karte 5: Was steht in `history`, bevor es n Werte gab?

**Worum es geht.** Im ersten Tick gibt es einen Wert, nicht dreißig. `kern.md` K6 lässt das offen: „Womit die Plätze gefüllt sind, bevor n Werte da waren, gehört zu NM.“ In 14 ist das die erste Sekunde nach dem Start, und nach jedem Reset wieder.

**A (Empfehlung): mit dem ältesten Wert, den es gibt.** Die Liste hat immer n Elemente.

**B: mit nichts.** Die Liste ist so lang, wie es Werte gab, höchstens n.

| Programm | A | B |
| --- | --- | --- |
| 14 in der ersten Sekunde, `(at past 29)` | das erste Bild; es steht als Geist im Echo, dann läuft es | `(None)`; was dann kommt, sagt das `or-else`, etwa `keyed`, also kein Echo |
| `(history t :depth 3)`, Ticks 1 bis 4 | [1 1 1], [2 1 1], [3 2 1], [4 3 2] | [1], [2 1], [3 2 1], [4 3 2] |
| 18 Zeile 86, `rms-of` über `verlauf` im ersten Sample | der Betrag dieses Samples | derselbe |
| `(last (history t :depth 3))`, Ticks 1 bis 4 | 1, 1, 1, 2 | 1, 1, 1, 2 |

**Warum A.** K6 spricht von Plätzen, die gefüllt sind, und nennt n eine Strukturstelle: Die Größe steht fest, und wer rechnet, muss nicht prüfen, wie lang die Liste gerade ist. **Gegenposition.** Der stehende Geist in der ersten Sekunde sieht nach einem Fehler aus, und `at` gibt nach dem Paket „Text und Daten“ sowieso eine `Option`; B gäbe dem `(None)` einen Sinn. Eine dritte Antwort, ein Startwert an jedem `history`, hieße in 14, jedes Mal ein leeres Bild hinzuschreiben.

**Sätze:** N28 (unter B „Gab es noch keine n Werte, ist die Liste kürzer.“).

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder ändert. Der Merge entscheidet sie.

### W1 Woran `added` und `removed` ein Element erkennen (Konflikt)

**Frage.** E7 schreibt `(removed xs schlüssel)`, der Schlüssel als zweites Argument. Seit [[FADE-42]] schreibt `retain`, das dieselbe Frage stellt, `(retain xs :key f :for t)`, und `for-each` schreibt `:key` seit jeher.

**Empfehlung.** `(added xs :key f)` und `(removed xs :key f)`. `f` ist eine Funktion vom Element auf den Schlüssel, und `:key` ist Pflicht, wie an `retain` ([[FADE-46]]). Das ändert die Schreibweise in E7, nicht die Bedeutung. Doppelte Schlüssel und die Typen von Schlüsseln folgen `retain` ([[FADE-47]], [[FADE-48]]).

**Warum.** Drei Wörter für dasselbe in drei Schreibweisen merkt sich niemand. **Gegenposition.** Bei einer Liste von Zahlen oder Namen ist das Element sein eigener Schlüssel, und `:key (fn [x] x)` ist Schreibarbeit; das gilt für `retain` ebenso. Kein Programm schreibt einen der beiden Operatoren.

| Programm; `xs` ist `[1 2 3]` in Tick 1 und 2 und `[4 3 1]` ab Tick 3 | Ticks 1 bis 4 |
| --- | --- |
| `(added xs :key (fn [x] x))` | [], [], [4], [] |
| `(removed xs :key (fn [x] x))` | [], [], [2], [] |
| `(removed besucher :key (fn [b] b.id))`, der Besucher 7 geht in Tick 3 | in Tick 3 eine Liste mit seinem Record, wie er in Tick 2 war |
| `(added xs)` | `E-AUFRUF-01` |
| `(added [0.5 1.5] :key (fn [x] x))` | `E-TYP-02`: `Float` ist kein Schlüssel |

**Sätze:** N11 bis N15.

### W2 `smooth` und die Kanten über Bildern und Werten auf der GPU (Wurzel)

**Frage.** `32-scopes` Zeile 22 glättet die mittlere Helligkeit, die auf der GPU liegt: `(smooth mittel 0.5)`. Ein Bild könnte man ebenso nachziehen lassen, `(smooth bild 0.2)`. „Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen“ ([[RASTER-31]]); `smooth` hat Zustand.

**Empfehlung.** `smooth` wird nicht geliftet, es nimmt das Raster als einen Wert: „Eine Typvariable steht für jeden Typ, auch für eine Liste“ ([[TYPE-16]]), also auch für ein Raster, und eine Zelle hält ein Raster schon heute. Es braucht `Lerp` für diesen Typ. Ob ein Raster das über seinen Texel-Typ hat, fragt Karte K3 des Pakets „Rechnen mit Bildern“ (Pull Request 365). Mit A dort läuft 32 wie geschrieben, mit B ist die Zeile `E-TYP-12`; hier kommt dafür kein Satz dazu.

`rising`, `falling` und `time-true` nehmen ein `Bool`. Über einem Raster aus `Bool` müssten sie geliftet werden, und das verbietet [[RASTER-31]]: `E-LIFT-02`. `changed?` vergleicht, was auf der CPU liegt (N7): „Ein Wert auf der GPU … gelten als geändert, sobald sie neu gerechnet oder geliefert wurden“ ([[INCR-11]]), eine Antwort auf der CPU gäbe es erst nach einem `readback`.

**Warum.** So entscheidet eine Karte die Frage und nicht zwei. **Gegenposition.** „Welcher Texel ist gerade hell geworden“ schreibt man ohne diese Operatoren, mit `(prev bild bild)` und einem `generate`.

| Programm | ergibt |
| --- | --- |
| 32 Zeile 22 `(smooth mittel 0.5)` | wie geschrieben (Pull Request 365, K3 A) |
| `(rising maske)`, `maske` eine `(Texture Bool)` | `E-LIFT-02` |
| `(changed? bild)`, `bild` eine `(Texture Color)` | `E-LIFT-02` |

**Sätze:** N7; für `smooth` keiner.

### W3 Wann eine Kante von Hand geschrieben ist (Wurzel)

**Frage.** B1 Regel 4: „Für von Hand geschriebene Kanten mit festem Startwert gibt es einen Lint.“ Woran erkennt ihn `check`? Der Grund für den Hinweis: Mit einem festen Startwert feuert die Kante beim ersten Mal, wenn die Bedingung schon gilt, also auch nach einem Neustart ohne `:resume` oder wenn ein Element neu dazukommt.

**Empfehlung.** Zwei Muster, am Text erkannt, mit dem Code `W-HINWEIS-21`: ein `and`, in dem neben h ein `(not g)` steht und das eine aus dem anderen wird, wenn man Namen `x` durch `(prev x s)` ersetzt (N16); und `(not (= a b))` oder `(not= a b)`, wo b so aus a wird (N17). Ist `s` der Name selbst, wie in `(prev c c)`, gibt es keinen Hinweis: Das ist die Schreibweise, die nie bei der Entstehung feuert. Der Hinweis nennt `rising`, `falling`, `became?` oder `changed?`, und, wo die Entstehung mitzählen soll, `(entered?)` dazu.

Über alle Programme des Korpus, der Probe, der Seiten und der Regeln gesucht, treffen die Muster vier Stellen in heutigen Programmen und eine im alten Korpus (`15-strich-leben`, Zeile 91):

| Stelle | heute | was der Hinweis vorschlägt |
| --- | --- | --- |
| `neu/15-strich-leben` Zeile 92 | `(and (is ph Dry) (not (is (prev ph (Wet)) Dry)))` | `(became? ph Dry)`; ein Strich, der trocken dazukommt, meldet sich dann nicht noch einmal |
| `neu/SZ-01` Zeile 9 | `(not (= index (prev index -1)))  ; der Startwert -1 lässt auch Schlag 1 zählen` | `(or (entered?) (changed? index))`; dieselben Werte |
| `neu/SZ-11` Zeile 57 | `(and (is t Schleife) (not (is (prev t (Vorlauf)) Schleife)))` | `(became? t Schleife)` |
| Seite SZ-07 Zeile 87 | `(not (= nr (prev nr 0)))` | `(changed? nr)`; `nr` beginnt bei 0, dieselben Werte |

**Warum.** Alle vier sind Kanten, und keine andere Stelle ist getroffen: Das Muster ist eng genug, dass der Hinweis nie falsch liegt, und weit genug für das, was geschrieben wird. **Gegenposition.** In SZ-01 steht im Kommentar, dass der Startwert Absicht ist; der Hinweis kommt trotzdem. Das ist der Preis dafür, dass die Absicht im Text steht und nicht im Startwert. **Zweifel.** Man sieht den Hinweis beim Schreiben. Wenn du ihn in SZ-01 lästig findest, verlange eine Karte.

| Programm | ergibt |
| --- | --- |
| `(let [c (< 2 t)] (and c (not (prev c false))))` | `W-HINWEIS-21`; F F W F |
| `(let [c (< 2 t)] (and c (not (prev c c))))` | kein Hinweis; F F W F |
| `(let [c (< 0 t)] (and c (not (prev c false))))` | `W-HINWEIS-21`; W F F F |
| `(rising (< 0 t))` | kein Hinweis; F F F F |

**Sätze:** N16, N17.

### W4 `first?` neben `(entered?)` (Wurzel)

**Frage.** `kern.md` nennt `first?` als Operator auf `prev` und daneben `(entered?)` als eigene Form. Beide sagen „zum ersten Mal“. Worin unterscheiden sie sich?

**Empfehlung.** `(first?)` ist einmal wahr, bei der ersten Aktivierung überhaupt und nach einem Reset; `(entered?)` jedes Mal, wenn ein Zweig nach einer Pause wieder drankommt. So folgt es aus „Bibliothek auf `prev`“: `(let [g false] (prev g true))`.

| Programm; der Zweig läuft in den Ticks 2, 3, 5 und 6 | Ticks 1 bis 6 |
| --- | --- |
| `(if (or (= t 1) (= t 4)) false (first?))` | F W F F F F |
| `(if (or (= t 1) (= t 4)) false (entered?))` | F W F F W F |
| `(reset-when (= t 4) (first?))` | W F F W F F |

**Warum.** Hätten beide dieselbe Bedeutung, wäre einer zu viel; und es gibt etwas, das nur einmal geschehen soll, auch wenn der Zweig wiederkommt. **Gegenposition.** Zwei Wörter, die so nah beieinander liegen, verwechselt man. Kein Programm schreibt `first?`; ich nehme es auf, weil `kern.md` es nennt.

**Sätze:** N18.

### W5 Wo `smooth` beginnt und wo es steht (Wurzel)

**Frage.** Die Formel aus `korpus/08-smooth` sagt drei Dinge nicht oder nur im Kommentar: was beim ersten Mal herauskommt, was eine Zeit von 0 heißt, und was geschieht, wenn der Wert angekommen ist. `(lerp a a w)` ist auf dem Bit nicht immer `a`: Bei 1325 von 10000 zufälligen Paaren aus Wert und Gewicht liegt das Ergebnis ein Bit daneben.

**Empfehlung.** Beim ersten Mal und nach einem Reset ist es x, „kein Sprung am Anfang“ (Kommentar in `korpus/08`). Ist t höchstens 0, ist es x, wie `xfade` ohne Zeit springt ([[FADE-34]]). Und ist das vorige Ergebnis auf das Bit x, bleibt es x (N25).

**Warum.** N25 gibt es nicht in `korpus/08`, aber ohne ihn zittert ein Regler, den niemand anfasst, um ein Bit, und alles, was daran hängt, rechnet in jedem Tick neu ([[INCR-10]]). Er macht den häufigsten Fall auch ohne [[NR-77]] bestimmt: Solange x steht, kommt x heraus, und kein `exp` spielt mit. **Gegenposition.** Es ist ein Satz mehr, und unterwegs hilft er nicht: Von 1 nach 2 bleibt `smooth` bei 1.9999996 stehen, weil der Rest zu klein ist, um noch ein Bit zu bewegen.

| Programm | Ticks 1 bis 4 |
| --- | --- |
| `(smooth 0.8 0.05)` | 0.8, 0.8, 0.8, 0.8 |
| `(smooth (if (< t 3) 1.0 5.0) 0.0)` | 1, 1, 5, 5 |
| `(smooth (if (< t 3) 1.0 5.0) 0.1)` | 1, 1, dann nicht bestimmt ([[NR-77]]); rund 1.61, 2.13 |
| `(smooth 3 0.1)` | `E-TYP-12`: `Int` mischt nicht |

**Sätze:** N22 bis N25.

## Kleine Fragen

Jede nennt die Empfehlung und den Satz, in dem sie steht. Kein Programm von der Bühne ändert sich mit der Antwort.

### P1 Wo die Namen liegen

`rising`, `falling`, `changed?`, `added`, `removed`, `first?`, `time-true`, `smooth`, `debounce`, `history`, `gather`, `pulse-rate` und `ease` liegen im Modul `core` (N1). SZ-02, SZ-06, SZ-07 und 18 schreiben `smooth` und `history` und nennen unter `use` kein `time`. `became?` und `hold-when` sind Köpfe von Umschreibungen wie `is` und `every`; sie sind eingebaut und liegen in keinem Modul ([[LIB-02]]).

### P2 Zustand, und was auf der GPU geht

Alle Operatoren hier außer `ease` haben Zustand (N2). Damit gilt für sie, was entschieden ist (Z2). „Jede neue Form sagt in einem eigenen Satz, ob sie auf die GPU darf“ ([[FADE-40]]): Sie dürfen in einem GPU-Körper stehen, wo ein Operator mit Zustand stehen darf, also in einem `for-each` über einen Pool: `(for-each [p teilchen] … (smooth p.x 0.1) …)` hält je Platz einen Wert (N3). `history`, `gather`, `added` und `removed` machen eine Liste, und das ist dort `E-GPU-04` ([[GPU-41]]). `ease` geht überall, auch als Texel-Operator über Raster ([[RASTER-31]]).

### P3 Was `changed?` vergleicht

Bitweise, so steht es in `ne-abschluss.md` 6.5 (N6). Deshalb braucht es kein `Eq`: Es nimmt Zahlen, Strings, Records, Enums, Listen und Kurven. `(changed? x)` und `(not (= x (prev x x)))` unterscheiden sich an zwei Stellen: 0.0 und -0.0 sind gleich, aber nicht dieselben Bits, und ein NaN ist sich selbst nicht gleich, hat aber dieselben Bits. Für eine Funktion ist es `E-FUNKTION-02` wie an `prev`, für Events `E-ZUSTAND-01` ([[PREV-13]]), über einem Raster `E-LIFT-02` (N7, W2).

| Programm | Ticks 1 bis 5 |
| --- | --- |
| `(changed? (/ t 2))` | F W F W F |
| `(changed? (if (< t 3) 0.0 -0.0))` | F F W F F |
| `(changed? [1 (/ t 3)])` | F F W F F |

### P4 `became?` und `debounce`

`(became? x F)` ist `(rising (is x F))` (N9), der Fall ohne Klammern wie in `is`, sonst `E-FORM-03` (N10, wie [[LIB-57]]). Ob sich die Nutzlast ändert, während der Fall bleibt, sieht `became?` nicht: `(Show l)` nach `(Show m)` ist keine Kante.

`debounce` steht nur in `19-fehler` Zeile 28, und der Kommentar darüber sagt, was es soll: „erst nach 0.5 s umschalten“. Es hält den alten Wert, bis der neue t Sekunden lang derselbe geblieben ist (N26). Es entprellt in beide Richtungen, und mit t höchstens 0 gibt es x.

| Programm | Ticks 1 bis 8 |
| --- | --- |
| `(debounce x 0.03)`, x ist 0, 1, 0, 0, 1, 1, 1, 1 | 0 0 0 0 0 0 1 1 |
| `(debounce t 0.03)` | 1 1 1 1 1 1 1 1: Was sich in jedem Tick ändert, kommt nie zur Ruhe |
| `(became? ph Dry)`, `ph` ist `(Wet)`, `(Wet)`, `(Dry)`, `(Dry)` | F F W F |
| `(became? ph Dry)`, `ph` ist von Anfang an `(Dry)` | F F F F |
| `(became? ph (Dry))` | `E-FORM-03` |

### P5 `gather`

`(gather c events)` ist die Liste aller Events nach der letzten früheren Aktivierung mit wahrem `c` bis zu dieser (N31). E14 sagt „Liste aller Events seit dem letzten `c`“. Im Tick mit wahrem `c` ist die Liste voll, im nächsten beginnt sie neu; so liest ein `every-when c` genau, was seit seinem letzten Lauf kam (G05 in der Probe). Wird `c` nie wahr, wächst die Liste immer weiter; das ist bei einem `append` an ein `prev` heute nicht anders, und ich schlage keine Grenze vor.

| Tick | Events | `c` | `(gather c events)` |
| --- | --- | --- | --- |
| 1 | 1 | F | [1] |
| 2 | 2 | W | [1 2] |
| 3 | 3 und 30 | F | [3 30] |
| 4 | 4 | W | [3 30 4] |

### P6 `pulse-every` mit `:phase`

`:phase k` verschiebt um k Aktivierungen nach hinten (N32); ohne Angabe ist k 0, wie [[EVERY-14]] sagt. k ist eine ganze Zahl im Text, mindestens 0, wie n ([[EVERY-21]]), sonst `E-FORM-03` (N33). Zwei teure Teile laufen so abwechselnd.

| Programm | Ticks 1 bis 7 |
| --- | --- |
| `(pulse-every 3)` | W F F W F F W |
| `(pulse-every 3 :phase 1)` | F W F F W F F |
| `(pulse-every 3 :phase 4)` | F W F F W F F |
| `(pulse-every 3 :phase t)`, `(pulse-every 3 :phase -1)` | `E-FORM-03` |

### P7 `pulse-rate`

`(pulse-rate hz)` ist beim ersten Mal wahr und danach jedes Mal, wenn die Zeit im Kontext ein Vielfaches von 1/hz Sekunden erreicht oder überschreitet (N34). Gezählt wird in Dauern, also ohne Drift; der Abstand der Pulse schwankt um einen Tick, ihre Zahl stimmt. Ist hz höher als die Tickrate, ist es in jedem Tick wahr. hz ist eine Zahl über 0 im Text, sonst `E-FORM-03` (N35).

| Programm in `main`, 60 Ticks je Sekunde | wahr in den Ticks |
| --- | --- |
| `(pulse-rate 25)` | 1, 4, 6, 9, 11, 13, 16, 18, 21, 23, 25, 28, 30 |
| `(pulse-rate 0.5)` | 1, 121, 241 |
| `(pulse-rate 120)` | jedem |

### P8 Die Tiefe von `history`

`:depth` ist Pflicht und eine ganze Zahl im Text, mindestens 1, sonst `E-FORM-03` (N29). `kern.md` K6 nennt sie eine Strukturstelle, und die Engine legt den Ring vor dem Start an; bei 30 Bildern in voller Auflösung ist das viel Speicher, und man soll es im Text sehen. Wer später einen Wert braucht, bekommt ihn, ohne dass ein Programm bricht. Der Wert dieses Ticks zählt mit: `:depth 1` ist `(list x)`. `(history mix 256)` ist `E-AUFRUF-01`, wie `kern.md` 10.4 es verlangt („Tiefe positionell (K6)“).

### P9 `history` im Körper eines `every-when`

E14 verlangt einen Hinweis, wenn `history` im Körper auf einem äußeren Namen steht. Es merkt sich dann nur, was es in den Ticks sah, in denen der Körper lief; der Kommentar in 18 Zeile 85 erzählt genau diesen Irrtum. Der Code ist `W-HINWEIS-22`, in der Zeile des `history` (N30). `delay` bekommt ihn mit seinem Paket.

| Programm, `c` ist wahr in geraden Ticks | Ticks 1 bis 5 |
| --- | --- |
| `(every-when c (history t :depth 2))` | `W-HINWEIS-22`; [1 1], [2 1], [2 1], [4 2], [4 2] |
| `(let [h (history t :depth 2)] (every-when c h))` | kein Hinweis; [1 1], [2 1], [2 1], [4 3], [4 3] |

### P10 `history` in einer Zelle, auf der GPU, über Klang

`x` darf sein, was `prev` halten darf, auch ein Bild; dann ist die Liste eine Liste von Bildern auf der CPU, wie eine geschriebene Liste von Bildern. Kein Satz nötig: K6 und [[PREV-01]] sagen es zusammen. In einer Klang-Island sind die Werte Samples.

### P11 `hold-when`

`kern.md` 1.2 schreibt „`(hold-when c k)` mit Startwert“, ohne zu sagen, wo er steht. Empfehlung: `(hold-when c k :init start)`, mit dem Wort, das an Ports den Wert vor der ersten Nachricht nennt; `:init` ist Pflicht, und anders geschrieben ist es `E-FORM-03` (N36, N38). `start` wird nur gebraucht, solange `c` noch nie wahr war. `16-abend` wünscht es sich an Zeile 114: `(hold-when laeuft (akt-bild akt) :init (blank (rel 1.0)))` steht für die drei Zeilen dort. Ein Startwert als drittes Argument ohne Wort wäre kürzer, aber man sähe ihm nicht an, was er ist.

| Programm; `(zaehl)` zählt seine eigenen Läufe | Ticks 1 bis 6 |
| --- | --- |
| `(hold-when (not (or (= t 3) (= t 4))) (zaehl) :init 0)` | 1 2 2 2 3 4 |
| `(hold-when (< 2 t) (zaehl) :init 0)` | 0 0 1 2 3 4 |
| `(hold-when c k)`, `(hold-when c k 0)` | `E-FORM-03` |

### P12 `(prev x start :reset c)`

Steht für `(if c start (prev x start))` (N37), wörtlich aus `kern.md` 1.2; hinter `:reset` steht genau ein Ausdruck, sonst `E-FORM-03` (N38). „Wirkt nur auf diesen Leser“ heißt: Ein zweites `(prev x …)` liest weiter den vorigen Wert.

| Programm | Ticks 1 bis 6 |
| --- | --- |
| `(let [n (+ (prev n 0 :reset (= t 4)) 1)] n)` | 1 2 3 1 2 3 |
| `(prev x 0 :reset)` | `E-FORM-03` |

### P13 `:max-dt`

Hinter `:max-dt` steht eine Zahl über 0 im Text, in Sekunden (N39), wie an `:time` und `:for`; anderes ist `E-FORM-03` (N40). `(defisland a :tick 5 :max-dt 0.5 …)` hat ein `tick-dt` von 0.2 s und keinen Hinweis; ohne `:max-dt` ist es 0.1 s, mit `W-HINWEIS-09` ([[ISLAND-31]]). Der Standard bleibt 100 ms. `main` hat keinen Kopf und kann es nicht ändern. Das Beispiel in [[ISLAND-12]] schreibt `:max-dt 50`; das sind dann fünfzig Sekunden, nicht Millisekunden.

### P14 `ease`

`(ease x :in)`, `(ease x :out)` und `(ease x :in-out)` verziehen eine Zahl zwischen 0 und 1: langsam los, langsam an, oder beides (N41). x wird vorher auf 0 bis 1 begrenzt (N42). Das Wort steht im Text, sonst `E-FORM-03` (N43); ein Wort als Wert braucht niemand, und ein Tippfehler fällt so sofort auf.

Welche Kurve? Empfehlung: die quadratische. Sie ist mit `+` und `*` auf das Bit bestimmt und liegt den Kurven, die man aus CSS und After Effects kennt, am nächsten:

| bei x = 0.25 | `:in` | `:out` | `:in-out` |
| --- | --- | --- | --- |
| CSS (`ease-in`, `ease-out`, `ease-in-out`) | 0.093 | 0.378 | 0.129 |
| quadratisch (Empfehlung) | 0.0625 | 0.4375 | 0.125 |
| kubisch | 0.016 | 0.578 | 0.0625 |

Mit einer Animation aus Pull Request 348 zusammen: `(anim-at a (seconds (* d (ease (/ t d) :in-out))))` spielt sie über d Sekunden und beschleunigt das Ganze. **Zweifel.** Ob quadratisch oder kubisch, sieht man auf der Bühne. Kein Programm in `korpus/neu/` und kein Szenario ruft das `ease` der Bibliothek, `24-delegates` schreibt sich ein eigenes; deshalb keine Karte.

## Folgerungen aus entschiedenem Text und den Empfehlungen

- **Z1 Sie sind Operatoren wie jeder andere mit Zustand.** Zwei Aufrufe sind zwei Instanzen, `reset-when` setzt sie zurück ([[RESET-02]]), im `for-each` hat jedes Element seine eigene, `:resume` holt sie zurück, und beim Swap gelten die Regeln für Zellen; [[FADE-30]] sagt dasselbe von `xfade`.
- **Z2 Wo Zustand verboten ist, sind sie es auch:** in einem `fn` `E-REIN-01`, im Startwert eines `prev` `E-REIN-05`, unter `:pure` `E-REIN-06`, im `for-each` über Events `E-ZUSTAND-01` ([[EACH-31]]). Hinter einer Funktion wie in `filter` geht `rising` deshalb nicht; je Element schreibt man es im `for-each`.
- **Z3 Kanten vergleichen mit der vorigen Aktivierung, nicht mit dem vorigen Tick.** Eine Kante während einer Pause feuert, wenn der Zweig wieder läuft; im Körper eines `every-when` zählt der vorige Lauf.

  | Programm | Ticks 1 bis 6 |
  | --- | --- |
  | `(let [c (and (< 2 t) (< t 6))] (if (or (= t 3) (= t 4)) false (rising c)))` | F F F F W F |
  | `(every-when (= 0 (mod t 2)) (rising (< 3 t)))` | F F F W W F |
  | `(reset-when (= t 4) (rising (< 1 t)))` | F W F F F F |

- **Z4 Wer die Entstehung als Kante will, schreibt `(entered?)` dazu,** wie B1 Regel 4 sagt: `(or (entered?) (rising c))`.
- **Z5 Zeit in einer Pause zählt nicht.** `time-true`, `debounce`, `pulse-rate` und `smooth` rechnen mit `tick-dt`, und das steht in einem Zweig, der pausiert ([[EVERY-13]]); im Körper eines `every-when` ist es die Summe ([[EVERY-07]]). `(every-when (= 0 (mod t 2)) (time-true true))` gibt in Sekunden 0, 1/60, 1/60, 3/60, 3/60, 5/60.
- **Z6 Was `smooth` mischt:** alles mit `Lerp`, also `Float`, `Vec2`, `Vec3`, `Color` ([[LIB-40]]) und Records mit `(derive Lerp T)`; anderes ist `E-TYP-12`.
- **Z7 `:reset` an einem Ausdruck ohne Namen vergisst den Tick des Resets nicht.** `(prev (* t 10) 0 :reset (= t 3))` steht für ein `if`, und das `prev` in seinem Zweig läuft im dritten Tick nicht: 0, 10, 0, 20, 40, 50. Mit einem Namen davor, `(let [z (* t 10)] (prev z 0 :reset (= t 3)))`, ist es 0, 10, 0, 30, 40, 50. `W-ZUSTAND-03` warnt vor dem ersten schon heute.
- **Z8 Ein eigener Operator desselben Namens verdeckt den der Bibliothek,** wie [[DEFOP-08]] es an `rising` zeigt. Das `ease` in `24-delegates` bleibt, was es ist.

**Entschiedene Beispiele, die der Bau ändert.** Sie halten heute an und bekommen ein Ergebnis: [[EVERY-14]] `(pulse-every 2 :phase 1)` (F W F W), [[EVERY-09]] mit `gather`, [[EACH-34]] und [[PORT-28]] mit `smooth` (weiter an [[NR-77]], wo x sich ändert), [[ISLAND-12]] `:max-dt 50`, [[ISLAND-35]], [[PURE-02]] `(prev x 0 :reset true)` in einem `fn` (dann `E-REIN-01`), [[PURE-13]] und [[PURE-21]] mit `smooth` in einer Deklaration. Ihr Wortlaut bleibt. Dazu kommen die Kästen in den Kapiteln: `rewrites` in [[40-state]] fällt weg, `time-values` in [[60-islands]] verliert `:max-dt`.

## Der Korpus unter den Empfehlungen

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/18-klang.fuga` | Zeile 87 `(history mix 256)` | `E-AUFRUF-01` (P8) | `(history mix :depth 256)` |
| `neu/15-strich-leben.fuga` | Zeile 92 | `W-HINWEIS-21` (W3) | `(became? ph Dry)` |
| `neu/SZ-01-cues-und-takt.fuga` | Zeile 9 | `W-HINWEIS-21` | `(or (entered?) (changed? index))` |
| `neu/SZ-11-timeline-mit-spuren.fuga` | Zeile 57 | `W-HINWEIS-21` | `(became? t Schleife)` |
| `product/SZ-07.md` | Zeile 87 | `W-HINWEIS-21` | `(changed? nr)` |

Ich empfehle, dass der Bau die fünf Zeilen so umschreibt. Die Zeilen mit `smooth`, `rising` und `age` bleiben, wie sie sind. Unter Karte 2 B bekommt SZ-05 `E-AUFRUF-01` in Zeile 21, unter C muss sie `(age abstand)` heißen. Karte 1, 4 und 5 ändern keinen Text in `korpus/neu/`.

Im alten Korpus, der bleibt, wie er ist, wird `32-scopes` Zeile 37 unter Karte 3 A `E-TYP-09`, und 14 liest `(at past 29)`, ohne die `Option` zu behandeln, die das Paket „Text und Daten“ dort gibt.

## Neue Codes

Zwei Hinweise: `W-HINWEIS-21` für eine Kante von Hand (W3) und `W-HINWEIS-22` für `history` im Körper eines `every-when` (P9). Auf `main` geht die Reihe bis 16; 17 nimmt das Paket „Zeichnen und Raster“ (Pull Request 337), 20 Kern-Rest (Pull Request 343). Sonst gelten `E-FORM-03`, `E-AUFRUF-01`, `E-TYP-02`, `E-TYP-09`, `E-TYP-12`, `E-LIFT-02`, `E-GPU-04`, `E-REIN-01`, `E-REIN-05`, `E-REIN-06`, `E-FUNKTION-02` und `E-ZUSTAND-01`. Kein Kasten kommt dazu.

## Nicht in diesem Paket

| Was | Wohin | Grund |
| --- | --- | --- |
| `(ok? q)`, `(ready? q)`, wie `(age q)` misst | Geräte und Ausgänge | Karte 2 A |
| `delay`, Zustand in nativem Code | Native Operatoren (NJ) | |
| `:read :interpolated` | Geräte und Ausgänge oder später | E15: „Zwischenwerte sind Bibliothek auf `:all`“; kein Programm in `korpus/neu/` braucht es |
| der Hinweis für einen ungeglätteten Regler im Sample-Takt (E15, `kern.md` 7 Nr. 12) | bleibt offen, `packages/islands.md` nennt ihn | „ungeglättet“ braucht ein Merkmal, das kein Satz nennt: `(* 2.0 (control cutoff))` ist es, `(smooth …)` nicht, aber was ist mit einem eigenen Filter wie `glatt` in SZ-06? |
| Hüllkurven (`adsr`, `huelle`, `blitz`) | bleiben eigene Operatoren | 18, SZ-01 und SZ-02 schreiben sie jeweils anders, in drei Zeilen |
| `approach` (03-foyer), `freeze-last` (19) | keines | `approach` ist ein eigener Operator; `freeze-last` braucht es nach NE1 nicht, denn eine Quelle liefert ihren letzten Wert |
| `:on-enter :reset` | Kern-Rest (Pull Request 343) | |
| `(try e :hold start)` | Fehler | |
| `first`, `last`, `at` | Paket 1 der Bibliothek und „Text und Daten“ | `history` gibt eine Liste, mehr nicht |

## Überschneidungen mit offenen Pull Requests

- Pull Request 343 (Kern-Rest) lässt `kern.md` 4.4 Nr. 6 aus und verweist hierher.
- Pull Request 349 (Rechnen und Farbe) bringt `exp` und `not=`. Der Bau hier kommt nach ihm: In `smooth` steht `exp`, und W3 nennt `not=`.
- Pull Request 374 (Text und Daten) bringt `at` und `derive Lerp`. Ohne ihn hält 14 an `at` an; `history` selbst braucht ihn nicht.
- Pull Request 365 (Rechnen mit Bildern): W2. Er gibt „Operatoren mit Zustand über einem Wert auf der GPU“ hierher.
- Pull Request 348 (Gemälde und Animation) bringt `Anim` und `anim-at` und braucht `ease` nicht, um zu laufen (P14).
- Pull Request 350 (Swap und Übergänge) sagt, welche Stelle eine Zelle hat. Operatoren hier haben Zellen in ihrem Körper wie jeder `defop`; Z1 gilt unter jeder Antwort dort.
- Pull Request 366 (Befunde eines Programms mit mehreren Fehlern): Die Codes in den Tabellen sind die, die das Modell heute an ähnlichen Stellen gibt; wo jenes Paket einen anderen verlangt, gilt er.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0113) mit den Sätzen N1 bis N43 und jedem Punkt ohne Karte; das Kapitel `83-state-operators` (Präfix `STATE`) mit den Regeln dieses Pakets; N36 bis N38 in [[40-state]], N39 und N40 in [[60-islands]], N32 und N33 in [[44-every-when]]; im Modell die Operatoren als Texte in Fuga, soweit das geht, und die zwei Hinweise; die fünf Zeilen im Korpus. Eine Frage, die der Bau trifft, wird eine von NR-120 bis NR-129, die sich dieses Paket mit „Text und Daten“ teilt.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` 7563afa am 22.12.2026: `smooth` in 16 Zeile 96, 18 Zeile 76, SZ-02 Zeile 29, SZ-06-modul Zeile 21, SZ-07 Zeile 56; `history` in 18 Zeile 87; `age` und `rising` in SZ-05 Zeile 21 und 23.
- Die Folgen in den Tabellen gab das Modell an `main` 7563afa, mit diesen Texten statt der Operatoren (an `Int`, wo der Typ frei ist):

```fuga
(defop rising [(c Bool)] -> Bool (and c (not (prev c c))))
(defop falling [(c Bool)] -> Bool (and (not c) (prev c c)))
(defop changed? [(x Int)] -> Bool (not (= x (prev x x))))
(defop first? [] -> Bool (let [g false] (prev g true)))
(defop time-true [(c Bool)] -> Duration
  (let [d (if (and c (prev c false)) (+ (prev d (seconds 0)) tick-dt) (seconds 0))] d))
(defop debounce [(x Int) (s Float)] -> Int
  (let [d (if (changed? x) (seconds 0) (+ (prev d (seconds 0)) tick-dt))
        y (if (<= (seconds s) d) x (prev y x))] y))
(defop history [(x Int) (n Int)] -> (List Int)
  (let [h (if (first?) (for-each [_ (range n)] x)
            (append (list x) (take (prev h (list Int)) (- n 1))))] h))
(defop puls [(n Int) (k Int)] -> Bool (let [i (+ (prev i -1) 1)] (= 0 (mod (- i k) n))))
(defop sammeln [(c Bool) (xs (List Int))] -> (List Int)
  (let [g (append (if (prev c true) (list Int) (prev g (list Int))) xs)] g))
```

- Von Hand aus den Sätzen, weil das Modell dort anhält: `added`, `removed`, `became?` mit falscher Schreibweise, die Zeilen mit -0.0 und einer Liste in P3, B in Karte 4 und 5, `pulse-rate` ab Tick 8 (mit Brüchen gerechnet), alles mit `:max-dt` und die Codes.
- Die Folgen von `smooth`: in Python, jeder Schritt auf `Float` gerundet, `exp` als richtig gerundet angenommen. Mit dem Gewicht 0.28346872 von Hand eingesetzt, gibt das Modell dieselben Werte: 0.8, 0.5732250, 0.4107337, 0.2943035.
- `(lerp a a w)`: 10000 zufällige Paare, a zwischen 0 und 2, w zwischen 0 und 1, auf `Float` gerundet; 1325 Ergebnisse sind nicht a.
- CSS: die Bezier-Kurven (0.42, 0, 1, 1), (0, 0, 0.58, 1) und (0.42, 0, 0.58, 1).
- Kanten von Hand: ein Skript, das die zwei Muster aus W3 in allen 192 `.fuga`-Dateien unter `korpus/` und `probe/` und in allen `fuga`-Blöcken unter `docs/spec/` und `docs/product/` sucht.

## Was danach passiert

Eine frische Durchsicht hält jeden Punkt gegen den entschiedenen Text; was sie findet, wird hier eingearbeitet, und die Liste steht im Pull Request. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1, P2)

- N1: `rising`, `falling`, `changed?`, `added`, `removed`, `first?`, `time-true`, `smooth`, `debounce`, `history`, `gather`, `pulse-rate` und `ease` liegen in `core`.
- N2: Die Operatoren mit Zustand der Bibliothek sind die in N1 außer `ease`, dazu `pulse-every`.
- N3: Ein Operator mit Zustand der Bibliothek darf in einem GPU-Körper stehen, wo ein Operator mit Zustand stehen darf, `ease` in jedem.

**Kanten** (W1, W2, W3, P3, P4)

- N4: `(rising c)` ist wahr, wenn `c` wahr ist und bei der vorigen Aktivierung falsch war.
- N5: `(falling c)` ist wahr, wenn `c` falsch ist und bei der vorigen Aktivierung wahr war.
- N6: `(changed? x)` ist wahr, wenn `x` bitweise ein anderer Wert ist als bei der vorigen Aktivierung.
- N7: Über einem Raster ist `changed?` `E-LIFT-02`.
- N8: `rising`, `falling`, `changed?`, `became?`, `added` und `removed` vergleichen beim ersten Mal mit dem aktuellen Wert.
- N9: `(became? x F)` ist `(rising (is x F))`.
- N10: In `became?` steht der Fall als Name ohne Klammern; anders geschrieben ist es `E-FORM-03`.
- N11: `(added xs :key f)` ist die Liste der Elemente von `xs`, deren Schlüssel bei der vorigen Aktivierung nicht vorkam, in der Folge von `xs`.
- N12: `(removed xs :key f)` ist die Liste der Elemente, deren Schlüssel bei der vorigen Aktivierung vorkam und jetzt fehlt, mit ihren letzten Werten und in ihrer vorigen Folge.
- N13: Ohne `:key` sind `added` und `removed` `E-AUFRUF-01`.
- N14: Doppelte Schlüssel zählen in `added` und `removed` wie in `retain`.
- N15: Schlüssel von `added` und `removed` sind die von `retain`; jeder andere Typ ist `E-TYP-02`.
- N16: Stehen in einem `and` ein Ausdruck h und ein `(not g)`, und wird der eine aus dem anderen, wenn man Namen `x` durch `(prev x s)` ersetzt, mit einem `s`, das nicht `x` ist, gibt `check` den Hinweis `W-HINWEIS-21`.
- N17: Denselben Hinweis gibt `check` an `(not (= a b))` und `(not= a b)`, wenn auf diese Weise a aus b wird oder b aus a.

**Zeit in einem Kontext** (Karte 2, Karte 3, W4)

- N18: `(first?)` ist wahr bei der ersten Aktivierung des Kontexts, in dem es steht, und bei der ersten nach einem Reset, sonst falsch.
- N19: `(time-true c)` ist null, wenn `c` falsch ist oder bei der vorigen Aktivierung nicht wahr war, und sonst der vorige Wert plus `tick-dt`.
- N20 (Karte 3 A): `(time-true c)` ist eine `Duration`. Unter B „ist ein `Float`, in Sekunden“.
- N21 (Karte 2 A): `age` nimmt eine Quelle und gibt das Alter ihres letzten Werts als `Duration`. Unter B „`(age)` ist die Summe von `tick-dt` seit der ersten Aktivierung des Kontexts, in dem es steht, ohne diese, als `Duration`.“ Unter C „`(age x)` ist die Zeit, seit der `x` bitweise derselbe Wert ist, als `Duration`.“

**Glätten** (Karte 1, W5, P4)

- N22 (Karte 1 A): `(smooth x t)` ist `(lerp y x w)`, mit y dem Ergebnis der vorigen Aktivierung und w gleich `(- 1.0 (exp (/ (- (seconds tick-dt)) t)))`. Unter B steht in w `(* 4.6051702 (- (seconds tick-dt)))` statt `(- (seconds tick-dt))`.
- N23: Bei der ersten Aktivierung und nach einem Reset ist `(smooth x t)` x.
- N24: Ist t höchstens 0, ist `(smooth x t)` x.
- N25: War das Ergebnis der vorigen Aktivierung bitweise x, ist `(smooth x t)` x.
- N26: `(debounce x t)` ist x, wenn x seit mindestens t Sekunden bitweise derselbe Wert ist, sonst das Ergebnis der vorigen Aktivierung, und bei der ersten Aktivierung und nach einem Reset x.

**Verlauf und Takt** (Karte 4, Karte 5, P5 bis P9)

- N27 (Karte 4 A): `(history x :depth n)` ist die Liste der Werte von `x` bei dieser und den n − 1 vorigen Aktivierungen, der neueste zuerst. Unter B „der älteste zuerst“.
- N28 (Karte 5 A): Gab es noch keine n Werte, steht auf jedem übrigen Platz der älteste. Unter B „ist die Liste kürzer“.
- N29: Die Zahl hinter `:depth` ist eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`.
- N30: Steht `history` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.
- N31: `(gather c events)` ist die Liste aller Events von `events` nach der letzten früheren Aktivierung mit wahrem `c` bis zu dieser, in ihrer Folge.
- N32: `(pulse-every n :phase k)` ist wahr, wenn die Zahl der Aktivierungen seines Kontexts weniger 1 und weniger k durch n teilbar ist.
- N33: Die Zahl hinter `:phase` ist eine ganze Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.
- N34: `(pulse-rate hz)` ist wahr bei der ersten Aktivierung seines Kontexts und bei jeder, in der die Summe von `tick-dt` seither ein Vielfaches von 1/hz Sekunden erreicht oder überschreitet.
- N35: In `(pulse-rate hz)` ist `hz` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.

**Umschreibungen** (P11, P12)

- N36: `(hold-when c k :init start)` ist `(let [v (if c k (prev v start))] v)`, mit einem Namen `v`, der sonst nirgends steht.
- N37: `(prev x start :reset c)` ist `(if c start (prev x start))`.
- N38: Anders geschrieben sind `hold-when` und ein `prev` mit `:reset` `E-FORM-03`.

**`:max-dt`** (P13)

- N39: `:max-dt` nennt die Obergrenze in Sekunden, als Zahl über 0 im Text.
- N40: Etwas anderes hinter `:max-dt` ist `E-FORM-03`.

**`ease`** (P14)

- N41: `(ease x :in)` ist `(* x x)`, `(ease x :out)` ist `(* x (- 2.0 x))`, und `(ease x :in-out)` ist unter 0.5 `(* 2.0 (* x x))` und sonst `(- 1.0 (* 2.0 (* (- 1.0 x) (- 1.0 x))))`.
- N42: `ease` rechnet mit `(clamp x 0.0 1.0)` statt x.
- N43: Das zweite Argument von `ease` ist `:in`, `:out` oder `:in-out`, als Wort im Text; ein anderes ist `E-FORM-03`.
