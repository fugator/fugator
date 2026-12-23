# Bibliothek Teil 2, Operatoren mit Zustand: Fragen zum Entscheiden

Paket Bibliothek Teil 2, Operatoren mit Zustand, [Issue #378](https://github.com/fugator/fugator/issues/378). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Teil 2 der Bibliothek ist in drei Pakete geteilt: „Rechnen und Farbe“ (Pull Request 349, gebaut), „Text und Daten“ (Pull Request 374, vorbereitet) und dieses. So geschnitten hat es der Koordinator, nicht du. Dieses Paket bringt, was sich etwas merkt:

1. **Kanten**: `rising`, `falling`, `changed?`, `became?`, `added`, `removed`, und den Hinweis zu Kanten, die jemand von Hand schreibt;
2. **Zeit in einem Kontext**: `first?`, `time-true`, `since-enter`, und was `age` heißt;
3. **Glätten**: `smooth` und `debounce`;
4. **Verlauf und Takt**: `history`, `gather`, `pulse-every` mit `:phase`, `pulse-rate`, und den Hinweis zu `history` im Körper eines `every-when`;
5. **zwei Umschreibungen** aus `kern.md` 1.2: `hold-when` und `(prev x start :reset c)`;
6. **`:max-dt`** an einer Island;
7. **`ease-in`, `ease-out`, `ease-in-out`**, die sich nichts merken, aber von Pull Request 348 hierher kommen.

**Stand.** `python model/spec.py run` über die 30 Dateien in `korpus/neu/`: An einem Operator dieses Pakets hält das Modell an acht Stellen in sechs Dateien an, fünfmal an `smooth` (`16-abend`, `18-klang`, SZ-02, SZ-06-modul, SZ-07), je einmal an `history` (`18-klang`), `rising` und `age` (SZ-05). Unter den Empfehlungen bleibt davon `age` stehen (Karte 2). Bei `smooth` nimmt der Prüfer die Zeilen an; welche Zahl herauskommt, hängt an [[NR-77]], denn darin steht `exp`.

**Der Maßstab.** SZ-07 schickt das Saallicht durch `(smooth licht 0.05)`. SZ-05 zählt, wie viele Besucher dem Sensor nahe kommen, und merkt nach zwei Sekunden, dass der Sensor schweigt. `32-scopes` schaltet weiter, wenn die Bühne zehn Sekunden dunkel war, und `14-kamera` mischt das Kamerabild mit sich selbst von etwas früher. Mit diesem Paket ist bei allen vier bestimmt, was sie rechnen, bis auf die Sensoren und Kameras selbst und die Bits von `exp`.

**So liest du es.** Sechs Punkte bekommen eine Karte, weil ein Programm von der Bühne unter der einen Antwort einen Fehler bekommt und unter der anderen nicht, oder etwas anderes zeigt (ADR-0079 Satz 1): was die Zeit in `smooth` heißt (Karte 1), wessen Alter `age` nennt (Karte 2), ob `time-true` eine Dauer oder eine Zahl gibt (Karte 3), wo in `history` der neueste Wert steht (Karte 4), was darin steht, bevor es so viele Werte gab (Karte 5), und wann `debounce` umschaltet (Karte 6). Die Wurzeln und Konflikte W1 bis W7 haben keine Karte; sie stehen mit Empfehlung und Grund in einem eigenen Abschnitt (ADR-0079 Satz 4). Die kleinen Fragen P1 bis P14 und die Folgerungen Z1 bis Z8 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An zwei Punkten zweifle ich, ob man ihre Antwort spürt (W3, P14); sie sagen es, und du kannst für sie eine Karte verlangen (ADR-0079 Satz 5). Jeder Satz, den das Paket vorschlägt, steht am Ende unter „Wortlaut der neuen Sätze“ mit seiner Nummer N1 bis N47.

**Wie gerechnet ist.** Fast jeder Operator hier lässt sich in Fuga selbst schreiben, aus `prev`, `if` und `tick-dt`. Die Ergebnisse in den Tabellen habe ich deshalb nicht nur von Hand aus den Sätzen berechnet: Wo es ging, habe ich den Operator als `defop` geschrieben und das Modell an `main` rechnen lassen (die Texte stehen unter „Belege“). Wo das Modell nicht hinkommt, steht es dabei. In den Beispielen steht `t` für den Zähler der Ticks, `t (+ (prev t 0) 1)`, also 1 im ersten Tick; `main` hat 60 Ticks je Sekunde. „F F W F“ steht für falsch, falsch, wahr, falsch in den Ticks 1 bis 4.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) verlangt „auf der CPU auf das Bit“. Alles hier außer `smooth` rechnet mit Wahrheitswerten, ganzen Zahlen und Dauern oder mit `+`, `*` und Vergleichen an `Float`, und damit ist das Bit bestimmt. In `smooth` steht `exp`; auf welches Bit es rundet, ist [[NR-77]], und das Modell hält dort an. [[ZS-29]] (Der Zustand kehrt zurück) und die Regeln des Swaps gelten für diese Operatoren wie für jeden mit Zustand, denn sie halten nichts, was nicht ein `prev` hält, mit einer Ausnahme, die W6 nennt (Z1). [[ZS-19]] berührt das Paket nicht: `gather` sammelt, was ein Port liefert, und ändert nicht, was ankommt. `:max-dt` ändert, wie groß `tick-dt` außerhalb von `:exact` höchstens wird, und das sagt [[ISLAND-28]] schon. Die Gesetze [[ZS-20]] bis [[ZS-24]] gelten: Jeder Operator lässt sich als Text aus Kernformen lesen. Vier Empfehlungen verengen oder ändern entschiedenen Text: Karte 2 A liest `age` in der Liste von `kern.md` 4.4 Nr. 6 anders, W1 ersetzt die Schreibweise `(removed xs schlüssel)` aus E7, W6 nimmt `changed?` vom Schutz der Zellen vor NaN aus, und W7 verlangt die Tiefe von `history` als Zahl im Text. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Die Grenze

Was die Dokumente vor diesem hierher gegeben haben, und was damit geschieht:

| Was | Woher | Wohin | Warum |
| --- | --- | --- | --- |
| `first?`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed` | `kern.md` 4.4 Nr. 6, `bibliothek-1.md`, Pull Request 343 (Kern-Rest) | hierher | Der ganze Satz von `kern.md` gehört diesem Paket; so ist es mit Kern-Rest abgesprochen. |
| `age` | dieselbe Stelle | Karte 2 | Zwei entschiedene Texte meinen zwei verschiedene Dinge. |
| `smooth`, `history` | `bibliothek-1.md` | hierher | |
| `debounce` | `19-fehler` Zeile 28 | hierher (Karte 6) | Kein entschiedener Text nennt es. |
| die Zeit seit dem Eintritt, `(since-enter)` | Befund P.12, `projekt/szenen/finale` Zeile 8 | hierher (Karte 2) | E7 nennt P.12 als eine seiner Quellen. |
| `gather`, `pulse-every` mit `:phase`, `pulse-rate` | E14 (`korpus/befunde.md`) | hierher | `pulse-every` ohne `:phase` steht schon in [[EVERY-14]]. |
| `hold-when`, `(prev x start :reset c)` | `kern.md` 1.2 | hierher | Die Bedeutung ist entschieden, es fehlt die Schreibweise (P11, P12). |
| `:max-dt` mit einem anderen Wert als 100 ms | `bibliothek-1.md` Z2, `bibliothek-2.md` | hierher (P13) | |
| `ease` | Pull Request 348 | hierher, als drei Namen (P14) | Die Kurven zwischen zwei Schlüsseln bringt jenes Paket; `ease-in` und die anderen verziehen die Zeit einer ganzen Animation. |
| der Zähler „wie oft gerechnet“ | `inkrementelles-rechnen.md`, `bibliothek-1.md` | später | Kein Programm schreibt ihn, und was er in zwei Instanzen zählt, ist eine eigene Frage. |
| der Verlauf des Gewichts in `xfade` | `uebergaenge.md` | später, mit den Übergängen | Man schreibt heute `(xfade gewichte …)` mit eigenen Gewichten, und `ease-in-out` verzieht sie. |
| `smooth` über einem Wert auf der GPU | Pull Request 365 | hierher (W2) | |
| `delay`, Zustand in nativem Code | `bibliothek-1.md` | Paket Native Operatoren (NJ) | |
| `(ok? q)`, `(ready? q)`, das Alter einer Quelle | NE 5.2b | Geräte und Ausgänge | Karte 2 A |

## Einteilung: welche Punkte eine Karte bekommen

Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist. Karte 2 kommt vor Karte 3, weil beide dieselbe Zeile in SZ-05 lesen.

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Was heißt die Zeit in `(smooth x 0.05)`? | SZ-07 Zeile 56 `(send (smooth licht 0.05) -> licht)`: Das Saallicht geht von 0.8 auf 0 | A (Zeitkonstante): Nach 0.05 s steht es noch bei 0.29, dunkel ist es nach 0.23 s. B (Ankunft): Nach 0.05 s ist es dunkel | keiner; die Formel in `korpus/08-smooth` |
| 2 | Wessen Alter ist `age`? | SZ-05 Zeile 21 `(< 2.0 (seconds (age sensor)))`: Der Sensor schweigt 20 s | A (das der Quelle; die Zeit seit dem Eintritt heißt `(since-enter)`): SZ-05 wie geschrieben. B (die Zeit seit dem Eintritt): `E-AUFRUF-01`. C (das eines Werts): Wer zwei Sekunden still steht, gilt als weg | `kern.md` 4.4 Nr. 6 und E7 gegen NE1 Punkt 2; `kern.md` K1 Regel 4 |
| 3 | Gibt `time-true` eine Dauer oder eine Zahl in Sekunden? | 32-scopes Zeile 37 `(> (time-true dunkel) 10.0)` | A (Dauer): `E-TYP-09`; es heißt `(seconds 10.0)`. B (Zahl): wie geschrieben | keiner; [[TIME-04]] als Vorbild |
| 4 | Wo in `history` steht der neueste Wert? | 14-kamera Zeile 17 und 18 `(history keyed :depth 30)`, `(at past 29)` | A (vorn): `(at past 29)` ist das Bild von vor 29 Ticks, man sieht das Echo. B (hinten): Es ist das Bild von jetzt, man sieht kein Echo | `kern.md` K6, das die Folge nicht nennt |
| 5 | Was steht in `history`, bevor es n Werte gab? | dieselben Zeilen, in den ersten 29 Ticks nach dem Start | A (der älteste, den es gibt): Das erste Bild steht eine halbe Sekunde lang als Geist im Echo, dann läuft es. B (nichts, die Liste ist kürzer): Das Echo setzt nach einer halben Sekunde ein | `kern.md` K6: „gehört zu NM“ |
| 6 | Wann schaltet `debounce` um? | 19-fehler Zeile 28 und 29 `(debounce (ok? live) 0.5)`: Die Kamera fällt aus oder hat einen Wackelkontakt | A (wenn der neue Wert 0.5 s steht): Ein Aussetzer von 0.2 s löst nichts aus. B (sofort, dann 0.5 s gesperrt): Jeder Aussetzer hält das Bild eine halbe Sekunde an | keiner; ein Kommentar in 19 |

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

**Sätze:** N24 (unter B mit einem anderen w).

### Karte 2: Wessen Alter ist `age`?

**Worum es geht.** Zwei entschiedene Texte nennen `age` und meinen Verschiedenes. `kern.md` 4.4 Nr. 6 führt es in der Reihe `first?`, `age`, `rising` als „Bibliothek auf `prev`“, ohne zu sagen, wovon es das Alter ist. Der Satz kommt aus E7, und E7 nennt als eine Quelle den Befund P.12: „Die Szene will "Zeit seit Eintritt".“ Dort ist `age` also wohl die Zeit, seit der eine Szene läuft. NE1 Punkt 2 (`ne-abschluss.md`) sagt dagegen von einer Quelle, einem Sensor oder einer Kamera: „Daneben liefert sie ihren Status als Wert: `(ok? q)`, `(ready? q)`, `(age q)`. Die Liste gehört zu NG.“ Beides zusammen geht nicht: „Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur“ (`kern.md` K1 Regel 4).

Beides wird gebraucht. SZ-05 fragt nach der Quelle, die alte Szene `finale` nach dem Eintritt, unter dem Namen, den P.12 vorschlägt:

```fuga
still  (< 2.0 (seconds (age sensor)))            ; SZ-05: wie alt der letzte Wert ist
t      (since-enter)                             ; finale: Zeit seit Eintritt
```

**A (Empfehlung): `age` ist das Alter einer Quelle,** und die Zeit seit dem Eintritt heißt `(since-enter)`. `(age q)` ist die Zeit seit der letzten Nachricht der Quelle `q`; wie genau, sagt das Paket Geräte und Ausgänge zusammen mit `ok?` und `ready?`.

**B: `age` ist die Zeit seit dem Eintritt,** `(age)` ohne Argument. Der Status einer Quelle braucht dann einen anderen Namen.

**C: `age` ist das Alter eines Werts.** `(age x)` ist die Zeit, seit der `x` sich nicht geändert hat.

| Programm | A | B | C |
| --- | --- | --- | --- |
| SZ-05 Zeile 21 `(age sensor)` | wie geschrieben; das Modell hält dort weiter an, bis das Paket Geräte da ist | `E-AUFRUF-01`: ein Argument zu viel | `sensor` ist eine Quelle, kein Wert; es heißt `(age abstand)` |
| SZ-05 bei 1:00, der Sensor schweigt 20 s | nach 2 s „niemand nah“, wie die Seite es verlangt | unter einem anderen Namen ebenso | nach 2 s „niemand nah“ |
| SZ-05, ein Besucher steht 3 s still bei 0.8 m, der Sensor misst weiter 0.8 | „nah“ | „nah“ | nach 2 s „niemand nah“, obwohl er da steht |
| `finale` Zeile 8, `(since-enter)` | wie geschrieben | `(age)` | von Hand |
| SZ-01-modul Zeile 30, `alter`, „Sekunden seit dem Eintritt in die Szene“ | von Hand wie heute, oder `(seconds (since-enter))` | von Hand, oder `(seconds (age))` | von Hand |
| ein Zweig läuft in den Ticks 1, 2, 5, 6, 7; `(since-enter)` darin | 0, 1/60, –, –, 0, 1/60, 2/60 s | `(age)` ebenso | |

**Warum A.** Wo ein heutiges Programm `age` schreibt, steht eine Quelle dahinter (SZ-05, im alten Korpus `40-modell`), und `ok?`, `ready?` und `age` lernt man zusammen. `since-enter` sagt, was es misst, und steht so in `finale`. C verwechselt einen Menschen, der stillsteht, mit einem toten Sensor. **Was A kostet.** Es verengt die Liste in `kern.md` 4.4 Nr. 6: `age` ist dann kein Operator auf `prev` mehr, und an seine Stelle tritt ein Name, den bisher nur der Korpus kennt.

**Sätze:** N22, N23; unter B und C andere.

### Karte 3: Gibt `time-true` eine Dauer oder eine Zahl in Sekunden?

**Worum es geht.** `(time-true c)` ist, wie lange `c` schon ununterbrochen wahr ist. `32-scopes` schaltet damit den Ablauf weiter, wenn die Bühne lange genug dunkel war:

```fuga
lange  (> (time-true dunkel) 10.0)
```

Die Antwort gilt auch für `(since-enter)` und für `age` aus Karte 2: Alle drei sind Zeiten, die Fuga misst.

**A (Empfehlung): eine Dauer,** `Duration`, wie `tick-dt` und wie SZ-05 es bei `age` annimmt. Man vergleicht sie mit einer Dauer oder macht mit `seconds` eine Zahl daraus.

**B: eine Zahl in Sekunden,** `Float`, wie die Zeit, die man `smooth`, `:time` und `:for` gibt.

| Programm | A | B |
| --- | --- | --- |
| 32 Zeile 37 `(> (time-true dunkel) 10.0)` | `E-TYP-09`; `(> (time-true dunkel) (seconds 10.0))` | wie geschrieben |
| 40-modell Zeile 31 `(> (age maske) 0.5)` | `E-TYP-09`; `(seconds 0.5)` | wie geschrieben |
| `finale` Zeile 8 `t (since-enter)`, dann `(* 0.05 t)` und `(smoothstep 20.0 60.0 t)` | `E-TYP-09`; `t (seconds (since-enter))` | wie geschrieben |
| SZ-05 Zeile 21 `(< 2.0 (seconds (age sensor)))` | wie geschrieben | `E-TYP-09` |
| `(time-true (not (= t 3)))`, in Sekunden | 0, 1/60, 0, 0, 1/60 | 0, 1/60, 0, 0, 1/60 |

**Warum A.** Alles, was Fuga selbst an Zeit liefert, ist eine Dauer oder ein Zeitpunkt (`tick-dt`, `now`), und SZ-05, das jüngste der vier Programme, behandelt das Alter genauso. Zahlen in Sekunden stehen dort, wo ein Mensch sie hinschreibt. **Gegenposition.** Drei alte Programme schreiben die Zahl, nur eines die Dauer. `10.0` ist das, was man schreibt, und `(seconds 10.0)` das, woran man beim zweiten Mal denkt; der Fehler kommt aber sofort und nennt den Vorschlag. Die Genauigkeit spricht für keine der beiden: Gezählt wird auch unter B in Dauern, nur das Ergebnis ist gerundet.

**Sätze:** N21; N22 und N23 richten sich danach.

### Karte 4: Wo in `history` steht der neueste Wert?

**Worum es geht.** `(history x :depth n)` ist eine Liste der letzten n Werte. `14-kamera` macht daraus ein Echo, das Bild von jetzt gemischt mit einem früheren:

```fuga
past    (history keyed :depth 30)              ; Ring aus 30 Frames
old     (at past 29)]
(output main (mix keyed old (control echo))))
```

`history` zählt die Ticks, nicht die Bilder der Kamera. 14 steht in `main`, und `main` rechnet 60-mal je Sekunde; die 30 Plätze reichen also eine halbe Sekunde zurück und nicht die ganze, die im Kopf der Datei steht. Für eine Sekunde heißt es `:depth 60` und `(at past 59)`. Und weil `at` nach dem Paket „Text und Daten“ eine `Option` gibt, heißt die mittlere Zeile dann unter jeder Antwort `(or-else (at past 29) keyed)`.

**A (Empfehlung): vorn, der neueste zuerst.** Platz 0 ist der Wert von jetzt, Platz k der von vor k Ticks.

**B: hinten, in der Folge der Zeit.** Platz 0 ist der älteste, der letzte Platz der von jetzt.

| Programm | A | B |
| --- | --- | --- |
| 14 Zeile 18 `(at past 29)` | das Bild von vor 29 Ticks: das Echo | das Bild von jetzt: kein Echo; es heißt `(at past 0)` |
| `(history t :depth 3)`, Ticks 1 bis 4 | [1 1 1], [2 1 1], [3 2 1], [4 3 2] | [1 1 1], [1 1 2], [1 2 3], [2 3 4] |
| 18 Zeile 86, `rms-of` über 256 Samples | gleich laut | gleich laut |
| eine Wellenform aus `verlauf` zeichnen, von links nach rechts | läuft rückwärts, bis man die Folge umdreht | läuft vorwärts |

**Warum A.** Der Platz ist das Alter in Ticks, und das bleibt so, wenn jemand die Tiefe ändert: Unter B zeigt `(at past 0)` ein anderes Bild, sobald jemand aus 30 eine 60 macht. 14 ist so geschrieben. **Gegenposition.** Klang und Kurven denkt man in der Folge der Zeit; B passt dort, ohne die Liste umzudrehen.

**Sätze:** N29.

### Karte 5: Was steht in `history`, bevor es n Werte gab?

**Worum es geht.** Im ersten Tick gibt es einen Wert, nicht dreißig. `kern.md` K6 lässt das offen: „Womit die Plätze gefüllt sind, bevor n Werte da waren, gehört zu NM.“ In 14 ist das die erste halbe Sekunde nach dem Start, und nach jedem Reset wieder.

**A (Empfehlung): mit dem ältesten Wert, den es gibt.** Die Liste hat immer n Elemente.

**B: mit nichts.** Die Liste ist so lang, wie es Werte gab, höchstens n.

| Programm | A | B |
| --- | --- | --- |
| 14 in den ersten 29 Ticks, `(or-else (at past 29) keyed)` | das erste Bild; es steht als Geist im Echo, dann läuft es | `keyed`, also kein Echo, bis es eines gibt |
| `(history t :depth 3)`, Ticks 1 bis 4 | [1 1 1], [2 1 1], [3 2 1], [4 3 2] | [1], [2 1], [3 2 1], [4 3 2] |
| 18 Zeile 86, `rms-of` über `verlauf` im ersten Sample | der Betrag dieses Samples | derselbe |
| `(last (history t :depth 3))`, Ticks 1 bis 4 | 1, 1, 1, 2 | 1, 1, 1, 2 |

**Warum A.** K6 spricht von Plätzen, die gefüllt sind, und nennt n eine Strukturstelle: Die Größe steht fest, und wer rechnet, muss nicht prüfen, wie lang die Liste gerade ist. **Gegenposition.** Der stehende Geist am Anfang sieht nach einem Fehler aus, und `at` gibt nach dem Paket „Text und Daten“ sowieso eine `Option`; B gäbe dem `(None)` einen Sinn. Eine dritte Antwort, ein Startwert an jedem `history`, hieße in 14, jedes Mal ein leeres Bild hinzuschreiben.

**Sätze:** N30 (unter B „Gab es noch keine n Werte, ist die Liste kürzer.“).

### Karte 6: Wann schaltet `debounce` um?

**Worum es geht.** `(debounce x t)` lässt einen Wert nicht flackern. `19-fehler` fragt damit, ob die Kamera da ist:

```fuga
ok     (debounce (ok? live) 0.5)
kamera (if ok (texture live) (freeze-last (texture live)))
```

Kein entschiedener Text sagt, was es tut. Der Kommentar darüber sagt: „Dafuer braucht es Entprellen: erst nach 0.5 s umschalten.“

**A (Empfehlung): wenn der neue Wert t Sekunden steht.** Bis dahin bleibt der alte. Beide Richtungen kommen um t später.

**B: sofort, und danach t Sekunden lang nicht wieder.**

| Programm | A | B |
| --- | --- | --- |
| 19, die Kamera setzt 0.2 s aus und ist wieder da | das Bild steht 0.2 s, nicht länger | das Bild steht eine halbe Sekunde |
| 19, die Kamera fällt um 10.0 s ganz aus | Ersatz ab 10.5 s | Ersatz ab 10.0 s |
| 19, ein Wackelkontakt: alle 0.1 s da und wieder weg | das Bild bleibt beim Alten, bis Ruhe ist | es wechselt höchstens jede halbe Sekunde |
| `(debounce x 0.03)`, x ist 0, 1, 0, 0, 1, 1, 1, 1 | 0 0 0 0 0 0 1 1 | 0 1 1 0 0 1 1 1 |

**Warum A.** Was nur kurz falsch ist, erreicht das Bild nicht; so nennt es der Kommentar, und so heißt es bei Tastern und in der Weboberfläche. **Gegenposition.** Unter A sieht man bei einem echten Ausfall eine halbe Sekunde lang, was die Quelle zuletzt gab; bei einer Kamera ist das ohnehin ihr letztes Bild (NE1 Punkt 2). Wer nur eine Richtung verzögern will, sofort weg und erst nach einer ruhigen halben Sekunde zurück, schreibt es unter jeder Antwort mit `time-true`: `(<= (seconds 0.5) (time-true (ok? live)))`.

**Sätze:** N28 (unter B „`(debounce x t)` ist das Ergebnis der vorigen Aktivierung, wenn es sich seit weniger als t Sekunden geändert hat, sonst x.“).

## Wurzeln und Konflikte

Diese Punkte haben keine Karte, weil kein Programm von der Bühne unter einer anderen Antwort anders läuft oder einen anderen Fehler bekommt (ADR-0079 Satz 4). Sie stehen hier, weil an ihnen viele Sätze hängen oder weil die Empfehlung entschiedenen Text auslegt oder ändert. Der Merge entscheidet sie.

### W1 Woran `added` und `removed` ein Element erkennen (Konflikt)

**Frage.** E7 schreibt `(removed xs schlüssel)`, der Schlüssel als zweites Argument. Seit [[FADE-42]] schreibt `retain`, das dieselbe Frage stellt, `(retain xs :key f :for t)`, und `for-each` schreibt `:key` seit jeher.

**Empfehlung.** `(added xs :key f)` und `(removed xs :key f)`. `f` ist eine Funktion vom Element auf den Schlüssel, und `:key` ist Pflicht, wie an `retain` ([[FADE-46]]). Das ändert die Schreibweise in E7, nicht die Bedeutung. Welches Element dasselbe ist, wenn ein Schlüssel zweimal vorkommt, und welche Typen Schlüssel sind, sagt `retain` ([[FADE-47]], [[FADE-48]]): Die zweite 1 in `[1 1]` ist ein anderes Element als die erste.

**Warum.** Drei Wörter für dasselbe in drei Schreibweisen merkt sich niemand. **Gegenposition.** Bei einer Liste von Zahlen oder Namen ist das Element sein eigener Schlüssel, und `:key (fn [x] x)` ist Schreibarbeit; das gilt für `retain` ebenso. Kein Programm schreibt einen der beiden Operatoren.

| Programm; `xs` ist `[1 2 3]` in Tick 1 und 2 und `[4 3 1]` ab Tick 3 | Ticks 1 bis 4 |
| --- | --- |
| `(added xs :key (fn [x] x))` | [], [], [4], [] |
| `(removed xs :key (fn [x] x))` | [], [], [2], [] |
| `(removed besucher :key (fn [b] b.id))`, der Besucher 7 geht in Tick 3 | in Tick 3 eine Liste mit seinem Record, wie er in Tick 2 war |
| `(added ys :key (fn [y] y))`, `ys` ist `[1]` in Tick 1 und 2 und `[1 1]` ab Tick 3 | [], [], [1], [], dazu die Warnung zur Laufzeit |
| `(added xs)` | `E-AUFRUF-01` |
| `(added [0.5 1.5] :key (fn [x] x))` | `E-TYP-02`: `Float` ist kein Schlüssel |

**Sätze:** N11 bis N16.

### W2 `smooth` und die Kanten über Bildern und Werten auf der GPU (Wurzel)

**Frage.** `32-scopes` Zeile 22 glättet die mittlere Helligkeit, die auf der GPU liegt: `(smooth mittel 0.5)`. Ein Bild könnte man ebenso nachziehen lassen, `(smooth bild 0.2)`. „Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen“ ([[RASTER-31]]); `smooth` hat Zustand.

**Empfehlung.** `smooth` wird nicht geliftet, es nimmt das Raster als einen Wert: „Eine Typvariable steht für jeden Typ, auch für eine Liste“ ([[TYPE-16]]), also auch für ein Raster, und eine Zelle hält ein Raster schon heute. Es braucht `Lerp` für diesen Typ. Ob ein Raster das über seinen Texel-Typ hat, fragt Karte K3 des Pakets „Rechnen mit Bildern“ (Pull Request 365). Mit A dort läuft 32 wie geschrieben, mit B ist die Zeile `E-TYP-12`; hier kommt dafür kein Satz dazu. Ob das vorige Ergebnis schon x ist (W5), entscheidet über einem Raster jeder Texel für sich (N27); auf der CPU wüsste man es erst nach einem `readback`.

`rising`, `falling` und `time-true` nehmen ein `Bool`. Über einem Raster aus `Bool` müssten sie geliftet werden, und das ist ein Fehler: „Ein Operator mit Zustand, über ein Raster geliftet, ist ein Fehler.“ ([[GPU-31]]), `E-LIFT-02`. `changed?` und `debounce` vergleichen, was auf der CPU liegt (N7): „Ein Wert auf der GPU … gelten als geändert, sobald sie neu gerechnet oder geliefert wurden“ ([[INCR-11]]), eine Antwort auf der CPU gäbe es erst nach einem `readback`.

**Warum.** So entscheidet eine Karte die Frage und nicht zwei. **Gegenposition.** „Welcher Texel ist gerade hell geworden“ schreibt man ohne diese Operatoren, mit `(prev bild bild)` und einem `generate`.

| Programm | ergibt |
| --- | --- |
| 32 Zeile 22 `(smooth mittel 0.5)` | wie geschrieben (Pull Request 365, K3 A) |
| `(rising maske)`, `maske` eine `(Texture Bool)` | `E-LIFT-02` |
| `(changed? bild)`, `(debounce bild 0.5)`, `bild` eine `(Texture Color)` | `E-LIFT-02` |

**Sätze:** N7, N27.

### W3 Wann eine Kante von Hand geschrieben ist (Wurzel)

**Frage.** B1 Regel 4: „Für von Hand geschriebene Kanten mit festem Startwert gibt es einen Lint.“ Woran erkennt ihn `check`? Der Grund für den Hinweis: Mit einem festen Startwert feuert die Kante beim ersten Mal, wenn die Bedingung schon gilt, also auch nach einem Neustart ohne `:resume` oder wenn ein Element neu dazukommt.

**Empfehlung.** Zwei Muster, am Text erkannt, mit dem Code `W-HINWEIS-21`: ein `and`, in dem neben h ein `(not g)` steht und das eine aus dem anderen wird, wenn man Namen `x` durch `(prev x s)` ersetzt (N17); und `(not (= a b))` oder `(not= a b)`, wo b so aus a wird (N18). Ist `s` der Name selbst, wie in `(prev c c)`, gibt es keinen Hinweis: Das ist die Schreibweise, die nie bei der Entstehung feuert. Der Hinweis nennt `rising`, `falling`, `became?` oder `changed?`, und, wo die Entstehung mitzählen soll, `(entered?)` dazu.

Er nennt auch den Ort: dort, wo der Name gebunden ist. Denn `(prev c false)` liest in einem Zweig oder im Körper eines `every-when`, was der äußere Name im vorigen äußeren Tick war ([[EVERY-04]]), ein `(rising c)` an derselben Stelle dagegen, was `c` beim vorigen Lauf des Zweigs war. Neben der Bindung sind beide gleich.

Über alle Programme des Korpus, der Probe, der Seiten und der Regeln gesucht, treffen die Muster vier Stellen in heutigen Programmen und eine im alten Korpus (`15-strich-leben`, Zeile 91):

| Stelle | heute | was der Hinweis vorschlägt |
| --- | --- | --- |
| `neu/15-strich-leben` Zeile 92 | `(and (is ph Dry) (not (is (prev ph (Wet)) Dry)))` | `(became? ph Dry)`; ein Strich, der trocken dazukommt, meldet sich dann nicht noch einmal |
| `neu/SZ-01` Zeile 9 | `(not (= index (prev index -1)))  ; der Startwert -1 lässt auch Schlag 1 zählen` | `(or (entered?) (changed? index))`; dieselben Werte |
| `neu/SZ-11` Zeile 57, in einem Zweig des `match`; `t` steht außen im `let` | `(and (is t Schleife) (not (is (prev t (Vorlauf)) Schleife)))` | im `let` neben `t` eine Bindung `hinein (became? t Schleife)`, im Zweig `(if hinein …)`; dieselben Werte |
| Seite SZ-07 Zeile 87 | `(not (= nr (prev nr 0)))` | `(changed? nr)`; `nr` beginnt bei 0, dieselben Werte |

**Warum.** Alle vier sind Kanten, und keine andere Stelle ist getroffen: Das Muster ist eng genug für den Text, der heute da ist, und weit genug für das, was man schreibt. **Gegenposition.** In SZ-01 steht im Kommentar, dass der Startwert Absicht ist; der Hinweis kommt trotzdem. Das ist der Preis dafür, dass die Absicht im Text steht und nicht im Startwert. **Zweifel.** Man sieht den Hinweis beim Schreiben. Wenn du ihn in SZ-01 lästig findest, verlange eine Karte.

| Programm | ergibt |
| --- | --- |
| `(let [c (< 2 t)] (and c (not (prev c false))))` | `W-HINWEIS-21`; F F W F |
| `(let [c (< 2 t)] (and c (not (prev c c))))` | kein Hinweis; F F W F |
| `(let [c (< 0 t)] (and c (not (prev c false))))` | `W-HINWEIS-21`; W F F F |
| `(rising (< 0 t))` | kein Hinweis; F F F F |
| `(every-when d (and c (not (prev c false))))`, `d` wahr in Tick 4 und 8, `c` ab Tick 3 | `W-HINWEIS-21`; feuert nie: `c` war schon im vorigen Tick wahr |
| `(every-when d (rising c))` | kein Hinweis; feuert im Lauf von Tick 4 |

**Sätze:** N17, N18.

### W4 `first?` neben `(entered?)` (Wurzel)

**Frage.** `kern.md` nennt `first?` als Operator auf `prev` und daneben `(entered?)` als eigene Form. Beide sagen „zum ersten Mal“. Worin unterscheiden sie sich?

**Empfehlung.** `(first?)` ist einmal wahr, bei der ersten Aktivierung überhaupt und nach einem Reset; `(entered?)` jedes Mal, wenn ein Zweig nach einer Pause wieder drankommt. So folgt es aus „Bibliothek auf `prev`“: `(let [g false] (prev g true))`.

| Programm; der Zweig läuft in den Ticks 2, 3, 5 und 6 | Ticks 1 bis 6 |
| --- | --- |
| `(if (or (= t 1) (= t 4)) false (first?))` | F W F F F F |
| `(if (or (= t 1) (= t 4)) false (entered?))` | F W F F W F |
| `(reset-when (= t 4) (first?))` | W F F W F F |

**Warum.** Hätten beide dieselbe Bedeutung, wäre einer zu viel; und es gibt etwas, das nur einmal geschehen soll, auch wenn der Zweig wiederkommt. **Gegenposition.** Zwei Wörter, die so nah beieinander liegen, verwechselt man. Kein Programm schreibt `first?`; ich nehme es auf, weil `kern.md` es nennt.

**Sätze:** N19.

### W5 Wo `smooth` beginnt und wo es steht (Wurzel)

**Frage.** Die Formel aus `korpus/08-smooth` sagt drei Dinge nicht oder nur im Kommentar: was beim ersten Mal herauskommt, was eine Zeit von 0 heißt, und was geschieht, wenn der Wert angekommen ist. `(lerp a a w)` ist auf dem Bit nicht immer `a`: Bei 1325 von 10000 zufälligen Paaren aus Wert und Gewicht liegt das Ergebnis ein Bit daneben.

**Empfehlung.** Beim ersten Mal und nach einem Reset ist es x, „kein Sprung am Anfang“ (Kommentar in `korpus/08`). Ist t höchstens 0, ist es x, wie `xfade` ohne Zeit springt ([[FADE-34]]). Und ist das vorige Ergebnis auf das Bit x, bleibt es x (N27).

**Warum.** N27 gibt es nicht in `korpus/08`. Ohne ihn stünde ein Regler, den niemand anfasst, oft ein Bit neben seinem Wert, und wo `tick-dt` von Bild zu Bild schwankt, könnte dieses Bit hin und her springen; alles, was daran hängt, rechnete dann neu ([[INCR-10]]). Und er macht den häufigsten Fall auch ohne [[NR-77]] bestimmt: Solange x steht, kommt x heraus, und kein `exp` spielt mit. **Gegenposition.** Es ist ein Satz mehr, und unterwegs hilft er nicht: Mit t = 0.1 von 1 nach 2 bleibt `smooth` bei 1.9999996 stehen, weil der Rest zu klein ist, um noch ein Bit zu bewegen.

| Programm | Ticks 1 bis 4 |
| --- | --- |
| `(smooth 0.8 0.05)` | 0.8, 0.8, 0.8, 0.8 |
| `(smooth (if (< t 3) 1.0 5.0) 0.0)` | 1, 1, 5, 5 |
| `(smooth (if (< t 3) 1.0 5.0) 0.1)` | 1, 1, dann nicht bestimmt ([[NR-77]]); rund 1.61, 2.13 |
| `(reset-when (= t 3) (smooth (if (< t 3) 1.0 5.0) 0.1))` | 1, 1, 5, 5 |
| `(smooth 3 0.1)` | `E-TYP-12`: `Int` mischt nicht |

**Sätze:** N25 bis N27, dazu N24 aus Karte 1.

### W6 NaN in `changed?` und in dem, was sich etwas merkt (Konflikt)

**Frage.** `ne-abschluss.md` 6.5 sagt von `changed?`, es werde „bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung“. Dasselbe Kapitel sagt aber, dass eine Zelle ein NaN gar nicht annimmt, sondern ihren alten Wert behält (`kern.md` 4.1 Nr. 8). Wäre `(changed? x)` nur `x` gegen `(prev x x)`, stünde in der Zelle weiter die alte Zahl, und ein NaN, das drei Ticks steht, zählte dreimal als Änderung. Das ist genau, was der erste Satz verhindern will.

**Empfehlung.** Für `changed?` gilt der Satz, der es beim Namen nennt: Es vergleicht mit dem Wert, den x wirklich hatte, auch wenn er NaN war (N6). Damit ist es, mit `debounce`, das einzige, was sich hier etwas merkt, das ein `prev` nicht hielte. Alles andere hält seinen Zustand in Zellen, und dort gilt der Schutz: In dem Tick, in dem x NaN ist, kommt NaN heraus, im nächsten geht es mit dem letzten endlichen Wert weiter.

**Warum.** Der Schutz ist für Rückkopplungen da, damit ein NaN nicht für immer bleibt; `changed?` gibt ein `Bool`, und da kann nichts hängen bleiben. **Gegenposition.** Zählte ein NaN gar nicht als Änderung, käme man ohne die Ausnahme aus; dann sähe man aber auch nicht, dass ein Sensor von 1.0 auf NaN gesprungen ist.

| Programm; x ist 1.0, NaN, NaN, 2.0 | Ticks 1 bis 4 |
| --- | --- |
| `(changed? x)` | F W F W |
| dasselbe nur mit einem `prev` geschrieben | F W W W |
| `(history x :depth 3)` | [1 1 1], [NaN 1 1], [NaN 1 1], [2 1 1] |
| `(smooth x 0.0)` | 1, NaN, NaN, 2 |

Das Modell hält an NaN heute am Kasten `non-finite`; die Zeilen sind von Hand aus den Sätzen.

**Sätze:** N6; für den Rest keiner, `kern.md` 4.1 Nr. 8 gilt schon.

### W7 Die Tiefe von `history` steht als Zahl im Text (Konflikt)

**Frage.** `kern.md` K6 nennt n „eine Strukturstelle (W8)“. `kern.md` 3 Nr. 9 lässt eine Strukturstelle auch durch einen Aufruf hindurch gelten: „wenn ein Literal an ihm eine Strukturstelle ist“, darf es ein Parameter sein, und `(defop echo [(bild (Texture Color)) (n Int)] … (history bild :depth n))` mit `(echo bild 30)` wäre richtig.

**Empfehlung.** `:depth` ist Pflicht und eine ganze Zahl im Text, mindestens 1, sonst `E-FORM-03` (N31), wie n an `every` und `pulse-every` ([[EVERY-21]]). Das ist enger als der entschiedene Text: Ein `echo` mit einem Parameter für die Tiefe geht damit nicht.

**Warum.** Die Engine legt den Ring vor dem Start an, bei 60 Bildern in voller Auflösung viel Speicher, und den soll man im Text sehen. Was durch Aufrufe hindurch eine Strukturstelle ist, leitet heute keine Regel ab; das gehört in ein Paket, das es für alle Stellen auf einmal tut, für `:capacity`, Takte und Größen. Wird es dann erlaubt, bricht kein Programm. **Gegenposition.** `echo` mit einer Tiefe ist das Erste, was man aus `history` baut. Bis dahin schreibt man es mit fester Tiefe und wählt den Platz: `(at past n)`.

`kern.md` K6 nennt `history` außerdem „nativ“. Das bleibt: Die Engine darf es als Ring bauen. Was herauskommt, sagen N29 und N30, und das Modell rechnet es als Text in Fuga.

| Programm | ergibt |
| --- | --- |
| `(history t :depth 1)`, Ticks 1 bis 3 | [1], [2], [3] |
| `(history t :depth 0)`, `(history t :depth t)`, `:depth n` mit einem Parameter n | `E-FORM-03` |
| `(history mix 256)` | `E-AUFRUF-01`, wie `kern.md` 10.4 es verlangt: „Tiefe positionell (K6)“ |

**Sätze:** N31.

## Kleine Fragen

Jede nennt die Empfehlung und den Satz, in dem sie steht. Kein Programm in `korpus/neu/` und keines auf einer Seite eines Szenarios bekommt unter einer anderen Antwort einen Fehler oder zeigt etwas anderes.

### P1 Wo die Namen liegen

Im Modul `core` (N1), auch `pulse-every`, für das es noch kein Satz sagt. Das merkt man nur, wenn man einen Vorsatz schreibt, etwa `c/smooth` nach `(use core :as c)`; ohne Vorsatz sieht jedes Modul jeden Namen der Bibliothek ([[MOD-05]]). `core` hat aus den ersten beiden Paketen alles, was nicht zu einem Gerät oder zur Bühne gehört, und `time` nur die Typen für Zeit, `seconds` und `cycle` ([[LIB-02]]). `became?` und `hold-when` sind Köpfe von Umschreibungen wie `is` und `every`; sie sind eingebaut und liegen in keinem Modul. Wo `age` liegt, sagt das Paket Geräte. Beispiel: `(use core :as c)` und `(c/rising true)` gibt F F F F; mit `(use time :as c)` ist es `E-NAME-07`.

### P2 Zustand, und was auf der GPU geht

Alle Operatoren hier haben Zustand, außer `ease-in`, `ease-out` und `ease-in-out` (N2). Damit gilt für sie, was entschieden ist (Z2). In einem GPU-Körper, wo ein Operator mit Zustand stehen darf, also in einem `for-each` über einen Pool, dürfen die stehen, deren Zustand dort Platz hat (N3): `(for-each [p teilchen] (if (rising (< 0.0 p.y)) 1.0 0.0))` geht heute schon, wenn man `rising` von Hand schreibt. Die übrigen gehen dort nicht, und dafür braucht es keinen Satz:

- `history`, `gather`, `added` und `removed` legen eine Liste an, `E-GPU-04` ([[GPU-29]]);
- `time-true`, `since-enter`, `debounce` und `pulse-rate` zählen in `Duration`, und die liegt nicht auf der GPU (Paket „Rechnen mit Bildern“, W1 dort). Wer je Teilchen Zeit braucht, zählt `(seconds tick-dt)` in einem `Float`.

| Programm | ergibt |
| --- | --- |
| `(for-each [p teilchen] (smooth p.x 0.1))` über einen Pool auf der GPU | je Platz ein eigener Wert |
| `(for-each [p teilchen] (count (history p.x :depth 3)))`, ebenso | `E-GPU-04` |
| `(let [f (fn [x] (falling x))] (f true))` | `E-REIN-01` |

### P3 Was `changed?` vergleicht

Bitweise, so steht es in `ne-abschluss.md` 6.5 (N6). Deshalb braucht es kein `Eq`: Es nimmt Zahlen, Strings, Records, Enums, Listen und Kurven. `(changed? x)` und `(not (= x (prev x x)))` unterscheiden sich an zwei Stellen: 0.0 und -0.0 sind gleich, aber nicht dieselben Bits, und ein NaN ist sich selbst nicht gleich, hat aber dieselben Bits. Für eine Funktion ist es `E-FUNKTION-02` wie an `prev`, für Events `E-ZUSTAND-01` ([[PREV-13]]), über einem Raster `E-LIFT-02` (N7, W2). Was mit NaN über mehrere Ticks geschieht, sagt W6.

| Programm | Ticks 1 bis 5 |
| --- | --- |
| `(changed? (/ t 2))` | F W F W F |
| `(changed? (if (< t 3) 0.0 -0.0))` | F F W F F |
| `(changed? [1 (/ t 3)])` | F F W F F |

### P4 `became?`, `falling` und `debounce` am Rand

`(became? x F)` ist `(rising (is x F))` (N9), der Fall ohne Klammern wie in `is`, sonst `E-FORM-03` (N10, wie [[LIB-57]]). Ob sich die Nutzlast ändert, während der Fall bleibt, sieht `became?` nicht: `(Show l)` nach `(Show m)` ist keine Kante. `debounce` gibt beim ersten Mal und nach einem Reset x, und mit t höchstens 0 immer x (N28).

| Programm | Ticks 1 bis 7 |
| --- | --- |
| `(became? ph Dry)`, `ph` ist `(Wet)`, `(Wet)`, dann `(Dry)` | F F W F F F F |
| `(became? ph Dry)`, `ph` ist von Anfang an `(Dry)` | F F F F F F F |
| `(became? ph (Dry))` | `E-FORM-03` |
| `(falling (< t 3))` | F F W F F F F |
| `(debounce x 0.03)`, x ist 0, 0, dann 1 | 0 0 0 0 1 1 1 |
| `(reset-when (= t 3) (debounce x 0.03))`, dasselbe x | 0 0 1 1 1 1 1 |
| `(debounce t 0.03)` | 1 1 1 1 1 1 1: Was sich in jedem Tick ändert, kommt nie zur Ruhe |

### P5 `gather`

E14 sagt „Liste aller Events seit dem letzten `c`“. Genauer: Im Tick mit wahrem `c` ist die Liste voll, im nächsten beginnt sie neu (N33). Zwei Ränder:

- Der Körper eines `every-when` läuft auch bei der ersten Aktivierung ([[EVERY-02]]). Ist `c` da noch falsch, sieht er deren Events zweimal, jetzt und im ersten Tick mit wahrem `c`. Wer jedes Event genau einmal will, nimmt für beide dieselbe Bedingung `(or (entered?) c)`.
- Pausiert der Kontext, liest dort niemand den Port, und was in der Pause kam, fehlt.

Wird `c` nie wahr, wächst die Liste immer weiter; das ist bei einem `append` an ein `prev` heute nicht anders, und ich schlage keine Grenze vor.

| Programm; ein Event je Tick, seine Zahl ist die des Ticks; `c` ist wahr in geraden Ticks | Ticks 1 bis 5 |
| --- | --- |
| `(gather c events)` | [1], [1 2], [3], [3 4], [5] |
| `(let [g (gather c events)] (every-when c g))` | [1], [1 2], [1 2], [3 4], [3 4] |
| `(let [d (or (entered?) c) g (gather d events)] (every-when d g))` | [1], [2], [2], [3 4], [3 4] |
| `(if (or (= t 3) (= t 4)) (list Int) (gather false events))`, Ticks 1 bis 6 | [1], [1 2], [], [], [1 2 5], [1 2 5 6] |

### P6 `pulse-every` mit `:phase`

`:phase k` verschiebt die Pulse um k Aktivierungen; es zählt nur der Rest von k durch n (N34). Ohne Angabe ist k 0, wie [[EVERY-14]] sagt. k ist eine ganze Zahl im Text, mindestens 0, wie n ([[EVERY-21]]), sonst `E-FORM-03` (N35). Zwei teure Teile laufen so abwechselnd.

| Programm | Ticks 1 bis 7 |
| --- | --- |
| `(pulse-every 3)` | W F F W F F W |
| `(pulse-every 3 :phase 1)` | F W F F W F F |
| `(pulse-every 3 :phase 4)` | F W F F W F F |
| `(pulse-every 3 :phase t)`, `(pulse-every 3 :phase -1)` | `E-FORM-03` |

### P7 `pulse-rate`

`(pulse-rate hz)` ist beim ersten Mal wahr und danach jedes Mal, wenn die Zeit im Kontext ein Vielfaches von 1/hz Sekunden erreicht oder überschreitet (N36). Gezählt wird in Dauern, also ohne Drift; der Abstand der Pulse schwankt um einen Tick. hz ist ein `Float` wie jede Zahl mit Punkt: 0.7 ist dort ein wenig kleiner als 0.7, und der Puls, der genau auf Tick 601 fiele, kommt in Tick 602. Ist hz höher als die Tickrate, ist es in jedem Tick wahr. hz ist eine Zahl über 0 im Text, sonst `E-FORM-03` (N37).

| Programm in `main`, 60 Ticks je Sekunde | wahr in den Ticks |
| --- | --- |
| `(pulse-rate 25)` | 1, 4, 6, 9, 11, 13, 16, 18, 21, 23, 25, 28, 30 |
| `(pulse-rate 0.5)` | 1, 121, 241 |
| `(pulse-rate 0.7)` | 1, 87, 173, 259, 344, 430, 516, 602 |
| `(pulse-rate 120)` | jedem |
| `(pulse-rate 0)`, `(pulse-rate t)` | `E-FORM-03` |

### P8 Was in `history` darf

`x` darf sein, was `prev` halten darf, auch ein Bild; dann ist die Liste eine Liste von Bildern auf der CPU, wie eine geschriebene. Kein Satz nötig: K6 und [[PREV-01]] sagen es zusammen. Der Wert dieses Ticks zählt mit. In einer Klang-Island sind die Werte Samples: `(history mix :depth 256)` in 18 sind die letzten 256.

### P9 `history` im Körper eines `every-when`

E14 verlangt einen Hinweis, wenn `history` im Körper auf einem äußeren Namen steht. Es merkt sich dann nur, was es in den Ticks sah, in denen der Körper lief; der Kommentar in 18 Zeile 85 erzählt genau diesen Irrtum. Der Code ist `W-HINWEIS-22`, in der Zeile des `history` (N32). `delay` bekommt ihn mit seinem Paket.

| Programm, `c` ist wahr in geraden Ticks | Ticks 1 bis 5 |
| --- | --- |
| `(every-when c (history t :depth 2))` | `W-HINWEIS-22`; [1 1], [2 1], [2 1], [4 2], [4 2] |
| `(let [h (history t :depth 2)] (every-when c h))` | kein Hinweis; [1 1], [2 1], [2 1], [4 3], [4 3] |

### P10 Die Zeit seit dem Eintritt

`(since-enter)` ist null in jedem Tick, in dem `(entered?)` an derselben Stelle wahr ist, und wächst sonst um `tick-dt` (N22). Es beginnt also bei jedem Eintritt neu, ohne ein `reset-when` darum. `(time-true true)` tut das nicht: Es steht in der Pause und zählt danach weiter. Auf oberster Ebene ist es die Zeit, seit der die Island läuft. Unter Karte 2 B heißt derselbe Operator `(age)`.

| Programm; der Zweig läuft in den Ticks 1, 2, 5, 6, 7 | Sekunden |
| --- | --- |
| `(since-enter)` | 0, 1/60, –, –, 0, 1/60, 2/60 |
| `(time-true true)` | 0, 1/60, –, –, 2/60, 3/60, 4/60 |
| `(since-enter)` auf oberster Ebene | 0, 1/60, 2/60, 3/60, 4/60, 5/60, 6/60 |

### P11 `hold-when`

`kern.md` 1.2 schreibt „`(hold-when c k)` mit Startwert“, ohne zu sagen, wo er steht. Empfehlung: `(hold-when c k :init start)`, mit dem Wort, das an Ports den Wert vor der ersten Nachricht nennt; `:init` ist Pflicht, und anders geschrieben ist es `E-FORM-03` (N38, N39). `start` wird nur gebraucht, solange `c` noch nie wahr war. `16-abend` wünscht es sich an Zeile 114: `(hold-when laeuft (akt-bild akt) :init (blank (rel 1.0)))` steht für die drei Zeilen dort. Ein Startwert als drittes Argument ohne Wort wäre kürzer, aber man sähe ihm nicht an, was er ist.

| Programm; `(zaehl)` zählt seine eigenen Läufe | Ticks 1 bis 6 |
| --- | --- |
| `(hold-when (not (or (= t 3) (= t 4))) (zaehl) :init 0)` | 1 2 2 2 3 4 |
| `(hold-when (< 2 t) (zaehl) :init 0)` | 0 0 1 2 3 4 |
| `(hold-when c k)`, `(hold-when c k 0)` | `E-FORM-03` |

### P12 `(prev x start :reset c)`

Steht für `(if c start (prev x start))` (N40), wörtlich aus `kern.md` 1.2. Hinter dem Startwert steht nichts oder genau `:reset` mit einem Ausdruck, sonst `E-FORM-03` (N41). „Wirkt nur auf diesen Leser“ heißt: Ein zweites `(prev x …)` liest weiter den vorigen Wert.

| Programm | Ticks 1 bis 6 |
| --- | --- |
| `(let [n (+ (prev n 0 :reset (= t 4)) 1)] n)` | 1 2 3 1 2 3 |
| `(prev x 0 :reset)`, `(prev x 0 1)` | `E-FORM-03` |
| `(prev x :reset c)` | `E-FORM-03`: Der Startwert fehlt, und an seiner Stelle steht das Wort `:reset` |

### P13 `:max-dt`

Hinter `:max-dt` steht eine Zahl über 0 im Text, in Sekunden (N42), wie an `:time` und `:for`; anderes ist `E-FORM-03` (N43). `(defisland a :tick 5 :max-dt 0.5 …)` hat ein `tick-dt` von 0.2 s und keinen Hinweis; ohne `:max-dt` ist es 0.1 s, mit `W-HINWEIS-09` ([[ISLAND-31]]). Der Standard bleibt 100 ms. `main` hat keinen Kopf und kann es nicht ändern. Das Beispiel in [[ISLAND-12]] schreibt `:max-dt 50`; das sind dann fünfzig Sekunden, nicht Millisekunden. `:max-dt 0`, `:max-dt -1` und `:max-dt (seconds 0.5)` sind `E-FORM-03`.

### P14 `ease-in`, `ease-out`, `ease-in-out`

Sie verziehen eine Zahl zwischen 0 und 1: langsam los, langsam an, oder beides (N44 bis N46). x wird vorher auf 0 bis 1 begrenzt (N47). Mit dem Thread von Pull Request 348 war `(ease x :in-out)` als Schreibweise vorgeschlagen. Drei Namen sind besser: Ein Keyword ist kein Texel-Typ, `(ease bild :in)` würde also nicht geliftet ([[RASTER-31]]), `(ease-in maske)` schon; und ein Tippfehler ist ein unbekannter Name. Es sind die Namen aus CSS.

Welche Kurve? Empfehlung: die quadratische. Sie ist mit `+` und `*` auf das Bit bestimmt und liegt den Kurven aus CSS am nächsten:

| bei x = 0.25 | `ease-in` | `ease-out` | `ease-in-out` |
| --- | --- | --- | --- |
| CSS | 0.093 | 0.378 | 0.129 |
| quadratisch (Empfehlung) | 0.0625 | 0.4375 | 0.125 |
| kubisch | 0.016 | 0.578 | 0.0625 |

| Programm | ergibt |
| --- | --- |
| `(ease-in-out 0.0)`, `(ease-in-out 0.5)`, `(ease-in-out 0.75)`, `(ease-in-out 1.0)` | 0, 0.5, 0.875, 1 |
| `(ease-in 1.5)`, `(ease-out -1.0)` | 1, 0 |

Mit einer Animation aus Pull Request 348 zusammen: `(anim-at a (seconds (* d (ease-in-out (/ t d)))))` spielt sie über d Sekunden und beschleunigt das Ganze. **Zweifel.** Ob quadratisch oder kubisch, sieht man auf der Bühne. Kein Programm ruft diese Operatoren; `24-delegates` schreibt sich ein eigenes `ease`, und SZ-11 Zeile 19 schreibt `(Key 00:02:00:00 1.0 :ease :out)`, ein Wort an einem Schlüssel der Timeline. Welche Kurve dort gilt, sagt das Paket Timeline; ich empfehle, dass es dieselbe nimmt, aber dieser Satz bindet es nicht. Deshalb hier keine Karte.

## Folgerungen aus entschiedenem Text und den Empfehlungen

- **Z1 Sie sind Operatoren wie jeder andere mit Zustand.** Zwei Aufrufe sind zwei Instanzen, `reset-when` setzt sie zurück ([[RESET-02]]), im `for-each` hat jedes Element seine eigene, `:resume` holt sie zurück, und beim Swap gelten die Regeln für Zellen; [[FADE-30]] sagt dasselbe von `xfade`. Was sich `changed?` und `debounce` von einem NaN merken (W6), kehrt ebenso zurück.
- **Z2 Wo Zustand verboten ist, sind sie es auch:** in einem `fn` `E-REIN-01`, im Startwert eines `prev` `E-REIN-05`, unter `:pure` `E-REIN-06`, im `for-each` über Events `E-ZUSTAND-01` ([[EACH-31]]). Hinter einer Funktion wie in `filter` geht `rising` deshalb nicht; je Element schreibt man es im `for-each`.
- **Z3 Kanten vergleichen mit der vorigen Aktivierung, nicht mit dem vorigen Tick.** Eine Kante während einer Pause feuert, wenn der Zweig wieder läuft; im Körper eines `every-when` zählt der vorige Lauf.

  | Programm | Ticks 1 bis 6 |
  | --- | --- |
  | `(let [c (and (< 2 t) (< t 6))] (if (or (= t 3) (= t 4)) false (rising c)))` | F F F F W F |
  | `(every-when (= 0 (mod t 2)) (rising (< 3 t)))` | F F F W W F |
  | `(reset-when (= t 4) (rising (< 1 t)))` | F W F F F F |

- **Z4 Wer die Entstehung als Kante will, schreibt `(entered?)` dazu,** wie B1 Regel 4 sagt: `(or (entered?) (rising c))`.
- **Z5 Zeit in einer Pause zählt nicht.** `time-true`, `since-enter`, `debounce`, `pulse-rate` und `smooth` rechnen mit `tick-dt`, und das steht in einem Zweig, der pausiert ([[EVERY-13]]); im Körper eines `every-when` ist es die Summe ([[EVERY-07]]). `(every-when (= 0 (mod t 2)) (time-true true))` gibt in Sekunden 0, 1/60, 1/60, 3/60, 3/60, 5/60.
- **Z6 Was `smooth` mischt:** alles mit `Lerp`, also `Float`, `Vec2`, `Vec3`, `Color` ([[LIB-40]]) und Records mit `(derive Lerp T)`; anderes ist `E-TYP-12`.
- **Z7 `:reset` an einem Ausdruck ohne Namen vergisst den Tick des Resets nicht.** `(prev (* t 10) 0 :reset (= t 3))` steht für ein `if`, und das `prev` in seinem Zweig läuft im dritten Tick nicht: 0, 10, 0, 20, 40, 50. Mit einem Namen davor, `(let [z (* t 10)] (prev z 0 :reset (= t 3)))`, ist es 0, 10, 0, 30, 40, 50. `W-ZUSTAND-03` warnt vor dem ersten schon heute.
- **Z8 Ein eigener Operator desselben Namens verdeckt den der Bibliothek,** wie [[DEFOP-08]] es an `rising` zeigt. Das `ease` in `24-delegates` bleibt, was es ist.

**Entschiedene Beispiele, die der Bau ändert.** Sie halten heute an und bekommen ein Ergebnis; ihr Wortlaut bleibt.

| Regel | Beispiel | dann |
| --- | --- | --- |
| [[EVERY-14]] | `(pulse-every 2 :phase 1)` | F W F W |
| [[EVERY-09]] | `gather` außen, der Körper zählt | eine Zahl |
| [[DEFOP-08]] | `(rising true)` | F F F F |
| [[LIB-02]] | `(c/smooth 1.0)` | `E-AUFRUF-01`: Die Zeit fehlt |
| [[EACH-34]] | `(if (< 0.0 x) (smooth x 0.1) (smooth x 0.1))` im `for-each` über `[0.5 -0.5]` | 0.5 und -0.5 |
| [[PORT-28]], [[ISLAND-35]] | `smooth` über einem Regler oder einer Zahl, die steht | der Wert selbst |
| [[PURE-02]] | `(prev x 0 :reset true)` in einem `fn` | `E-REIN-01` |
| [[PURE-13]], [[PURE-21]] | `smooth` in einer Deklaration | der Befund, den die Regel nennt |
| [[ISLAND-12]] | `:max-dt 50` | nimmt der Prüfer an |

Dazu kommen Beispiele in den Texten der Kapitel: `(smooth 3)` an drei Stellen in [[20-expressions]] (dann `E-AUFRUF-01`), `(prev a 0 :reset true)` und `(prev a 0 1)` in [[40-state]], `(prev s … :reset)` in [[67-rasters]] (dann `E-FORM-03`), `smooth` in [[72-sources]] und [[73-library]]. Der Kasten `rewrites` in [[40-state]] fällt weg, und `time-values` in [[60-islands]] verliert `:max-dt`.

## Der Korpus unter den Empfehlungen

| Datei | Stelle | unter den Empfehlungen | was die Datei dann schreibt |
| --- | --- | --- | --- |
| `neu/18-klang.fuga` | Zeile 87 `(history mix 256)` | `E-AUFRUF-01` (W7) | `(history mix :depth 256)` |
| `neu/15-strich-leben.fuga` | Zeile 92 | `W-HINWEIS-21` (W3) | `(became? ph Dry)` |
| `neu/SZ-01-cues-und-takt.fuga` | Zeile 9 | `W-HINWEIS-21` | `(or (entered?) (changed? index))` |
| `neu/SZ-11-timeline-mit-spuren.fuga` | Zeile 57 | `W-HINWEIS-21` | im `let` neben `t`: `hinein (became? t Schleife)`, im Zweig `(if hinein …)` |
| `product/SZ-07.md` | Zeile 87 | `W-HINWEIS-21` | `(changed? nr)` |

Ich empfehle, dass der Bau die fünf Zeilen so umschreibt. Die Zeilen mit `smooth`, `rising` und `age` bleiben, wie sie sind. Unter Karte 2 B bekommt SZ-05 `E-AUFRUF-01` in Zeile 21, unter C muss sie `(age abstand)` heißen. Karte 3 B macht aus derselben Zeile `(< 2.0 (age sensor))`. Karte 1, 4, 5 und 6 ändern keinen Text in `korpus/neu/`.

Im alten Korpus, der bleibt, wie er ist, werden `32-scopes` Zeile 37, `40-modell` Zeile 31 und `finale` Zeile 10 unter Karte 3 A `E-TYP-09`, und 14 liest `(at past 29)`, ohne die `Option` zu behandeln, die das Paket „Text und Daten“ dort gibt.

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
- Pull Request 348 (Gemälde und Animation) bringt `Anim` und `anim-at` und braucht `ease-in` und die anderen nicht, um zu laufen (P14).
- Pull Request 350 (Swap und Übergänge) sagt, welche Stelle eine Zelle hat. Operatoren hier haben Zellen in ihrem Körper wie jeder `defop`; Z1 gilt unter jeder Antwort dort.
- Pull Request 366 (Befunde eines Programms mit mehreren Fehlern): Die Codes in den Tabellen sind die, die das Modell heute an ähnlichen Stellen gibt; wo jenes Paket einen anderen verlangt, gilt er.

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0113) mit den Sätzen N1 bis N47 und jedem Punkt ohne Karte; das Kapitel `83-state-operators` (Präfix `STATE`) mit den Regeln dieses Pakets; N38 bis N41 in [[40-state]], N42 und N43 in [[60-islands]], N34 und N35 in [[44-every-when]]; im Modell die Operatoren als Texte in Fuga, soweit das geht, und die zwei Hinweise; die fünf Zeilen im Korpus. Eine Frage, die der Bau trifft, wird eine von NR-120 bis NR-129, die sich dieses Paket mit „Text und Daten“ teilt.

## Belege

- Halte je Datei: `python model/spec.py run` über jede Datei in `korpus/neu/`, an `main` 7563afa am 22.12.2026: `smooth` in 16 Zeile 96, 18 Zeile 76, SZ-02 Zeile 29, SZ-06-modul Zeile 21, SZ-07 Zeile 56; `history` in 18 Zeile 87; `age` und `rising` in SZ-05 Zeile 21 und 23.
- Die Folgen in den Tabellen gab das Modell an `main` 7563afa, mit diesen Texten statt der Operatoren (an `Int`, wo der Typ frei ist):

```fuga
(defop rising [(c Bool)] -> Bool (and c (not (prev c c))))
(defop falling [(c Bool)] -> Bool (and (not c) (prev c c)))
(defop changed? [(x Int)] -> Bool (not (= x (prev x x))))
(defop first? [] -> Bool (let [g false] (prev g true)))
(defop since-enter [] -> Duration
  (let [d (if (entered?) (seconds 0) (+ (prev d (seconds 0)) tick-dt))] d))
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

- Von Hand aus den Sätzen, weil das Modell dort anhält oder der Text oben fehlt: `added`, `removed`, die Zeilen mit -0.0 und einer Liste in P3, alles mit NaN (W6), B in den Karten 4 bis 6, `pulse-rate` (mit Brüchen gerechnet), alles mit `:max-dt` und die Codes.
- Die Folgen von `smooth`: in Python, jeder Schritt auf `Float` gerundet, `exp` als richtig gerundet angenommen. Mit dem Gewicht 0.28346872 von Hand eingesetzt, gibt das Modell dieselben Werte: 0.8, 0.5732250, 0.4107337, 0.2943035.
- `(lerp a a w)`: 10000 zufällige Paare, a zwischen 0 und 2, w zwischen 0 und 1, auf `Float` gerundet; 1325 Ergebnisse sind nicht a. Mit festem w kommt jede Folge zur Ruhe; bei 20000 zufälligen Werten und üblichen Gewichten standen 863 neben ihrem Ziel (gerechnet in der Durchsicht).
- CSS: die Bezier-Kurven (0.42, 0, 1, 1), (0, 0, 0.58, 1) und (0.42, 0, 0.58, 1).
- Kanten von Hand: ein Skript, das die zwei Muster aus W3 in allen 192 `.fuga`-Dateien unter `korpus/` und `probe/` und in allen `fuga`-Blöcken unter `docs/spec/` und `docs/product/` sucht.

## Was danach passiert

Eine frische Durchsicht hat jeden Punkt gegen den entschiedenen Text gehalten (18 Einwände, 9 davon zwingend). Was sie fand, ist hier eingearbeitet; die Liste steht im Pull Request. Nun warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Danach baut der Pull Request; er nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel. Wo eine Karte ihn ändert, steht es dabei.

**Namen und Eigenschaften** (P1, P2)

- N1: `rising`, `falling`, `changed?`, `added`, `removed`, `first?`, `time-true`, `since-enter`, `smooth`, `debounce`, `history`, `gather`, `pulse-every`, `pulse-rate`, `ease-in`, `ease-out` und `ease-in-out` liegen in `core`.
- N2: `rising`, `falling`, `changed?`, `became?`, `added`, `removed`, `first?`, `time-true`, `since-enter`, `smooth`, `debounce`, `history`, `gather`, `pulse-every` und `pulse-rate` haben Zustand.
- N3: `rising`, `falling`, `changed?`, `became?`, `first?`, `smooth` und `pulse-every` dürfen in einem GPU-Körper stehen, wo ein Operator mit Zustand stehen darf.

**Kanten** (W1, W2, W3, W6, P3, P4)

- N4: `(rising c)` ist wahr, wenn `c` wahr ist und bei der vorigen Aktivierung falsch war.
- N5: `(falling c)` ist wahr, wenn `c` falsch ist und bei der vorigen Aktivierung wahr war.
- N6: `(changed? x)` ist wahr, wenn `x` bitweise ein anderer Wert ist als bei der vorigen Aktivierung, auch wenn einer der beiden nicht endlich ist.
- N7: Über einem Raster sind `changed?` und `debounce` `E-LIFT-02`.
- N8: `rising`, `falling`, `changed?`, `became?`, `added` und `removed` vergleichen beim ersten Mal mit dem aktuellen Wert.
- N9: `(became? x F)` ist `(rising (is x F))`.
- N10: In `became?` steht der Fall als Name ohne Klammern; anders geschrieben ist es `E-FORM-03`.
- N11: `(added xs :key f)` ist die Liste der Elemente von `xs`, die bei der vorigen Aktivierung nicht darin waren, in der Folge von `xs`.
- N12: `(removed xs :key f)` ist die Liste der Elemente, die bei der vorigen Aktivierung in `xs` waren und jetzt fehlen, mit ihren letzten Werten und in ihrer vorigen Folge.
- N13: Ohne `:key` sind `added` und `removed` `E-AUFRUF-01`.
- N14: Für `added` und `removed` sind zwei Elemente dasselbe, wenn ihr Schlüssel und ihr Rang unter denen mit gleichem Schlüssel dieselben sind.
- N15: Doppelte Schlüssel in `added` und `removed` geben eine Warnung zur Laufzeit.
- N16: Schlüssel von `added` und `removed` sind die von `retain`; jeder andere Typ ist `E-TYP-02`.
- N17: Stehen in einem `and` ein Ausdruck h und ein `(not g)`, und wird der eine aus dem anderen, wenn man Namen `x` durch `(prev x s)` ersetzt, mit einem `s`, das nicht `x` ist, gibt `check` den Hinweis `W-HINWEIS-21`.
- N18: Denselben Hinweis gibt `check` an `(not (= a b))` und `(not= a b)`, wenn auf diese Weise a aus b wird oder b aus a.

**Zeit in einem Kontext** (Karte 2, Karte 3, W4, P10)

- N19: `(first?)` ist wahr bei der ersten Aktivierung des Kontexts, in dem es steht, und bei der ersten nach einem Reset, sonst falsch.
- N20: `(time-true c)` ist null, wenn `c` falsch ist, wenn es bei der vorigen Aktivierung falsch war und bei der ersten Aktivierung, und sonst der vorige Wert plus `tick-dt`.
- N21 (Karte 3 A): `(time-true c)` ist eine `Duration`. Unter B „ist ein `Float`, in Sekunden“.
- N22 (Karte 2 A): `(since-enter)` ist als `Duration` die Summe von `tick-dt` seit dem letzten Tick, in dem `(entered?)` an derselben Stelle wahr war, ohne diesen. Unter Karte 2 B heißt der Operator `age`, unter C fällt der Satz weg; unter Karte 3 B ist er „als `Float` in Sekunden“.
- N23 (Karte 2 A): `(age q)` ist als `Duration` das Alter des letzten Werts der Quelle `q`. Unter B fällt der Satz weg, unter C „ist als `Duration` die Zeit, seit der `q` bitweise derselbe Wert ist“; unter Karte 3 B „als `Float` in Sekunden“.

**Glätten** (Karte 1, Karte 6, W2, W5)

- N24 (Karte 1 A): `(smooth x t)` ist `(lerp y x w)`, mit y dem Ergebnis der vorigen Aktivierung und w gleich `(- 1.0 (exp (/ (- (seconds tick-dt)) t)))`. Unter B steht in w `(* 4.6051702 (- (seconds tick-dt)))` statt `(- (seconds tick-dt))`.
- N25: Bei der ersten Aktivierung und nach einem Reset ist `(smooth x t)` x.
- N26: Ist t höchstens 0, ist `(smooth x t)` x.
- N27: War das Ergebnis der vorigen Aktivierung bitweise x, ist `(smooth x t)` x, über einem Raster Texel für Texel.
- N28 (Karte 6 A): `(debounce x t)` ist x, wenn die Summe von `tick-dt` seit der letzten Änderung von x mindestens t Sekunden ist, sonst das Ergebnis der vorigen Aktivierung, und bei der ersten Aktivierung und nach einem Reset x. Unter B „ist das Ergebnis der vorigen Aktivierung, wenn es sich seit weniger als t Sekunden geändert hat, sonst x“.

**Verlauf und Takt** (Karte 4, Karte 5, W7, P5 bis P9)

- N29 (Karte 4 A): `(history x :depth n)` ist die Liste der Werte von `x` bei dieser und den n − 1 vorigen Aktivierungen, der neueste zuerst. Unter B „der älteste zuerst“.
- N30 (Karte 5 A): Gab es noch keine n Werte, steht auf jedem übrigen Platz der älteste. Unter B „ist die Liste kürzer“.
- N31: Die Zahl hinter `:depth` ist eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`.
- N32: Steht `history` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.
- N33: `(gather c events)` ist die Liste der Events, die bei dieser Aktivierung und bei den vorigen nach der letzten mit wahrem `c` in `events` waren, in ihrer Folge.
- N34: `(pulse-every n :phase k)` ist wahr, wenn die Zahl der Aktivierungen seines Kontexts weniger 1 und weniger k durch n teilbar ist.
- N35: Die Zahl hinter `:phase` ist eine ganze Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.
- N36: `(pulse-rate hz)` ist wahr bei der ersten Aktivierung seines Kontexts und bei jeder, in der die Summe von `tick-dt` seither ein Vielfaches von 1/hz Sekunden erreicht oder überschreitet, mit `hz` als `Float` genau gerechnet.
- N37: In `(pulse-rate hz)` ist `hz` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.

**Umschreibungen** (P11, P12)

- N38: `(hold-when c k :init start)` ist `(let [v (if c k (prev v start))] v)`, mit einem Namen `v`, der sonst nirgends steht.
- N39: Anders geschrieben ist `hold-when` `E-FORM-03`.
- N40: `(prev x start :reset c)` ist `(if c start (prev x start))`.
- N41: Steht hinter dem Startwert eines `prev` etwas anderes als `:reset` mit einem Ausdruck, ist es `E-FORM-03`.

**`:max-dt`** (P13)

- N42: `:max-dt` nennt die Obergrenze in Sekunden, als Zahl über 0 im Text.
- N43: Etwas anderes hinter `:max-dt` ist `E-FORM-03`.

**Kurven für die Zeit** (P14)

- N44: `(ease-in x)` ist `(* x x)`.
- N45: `(ease-out x)` ist `(* x (- 2.0 x))`.
- N46: `(ease-in-out x)` ist unter 0.5 `(* 2.0 (* x x))` und sonst `(- 1.0 (* 2.0 (* (- 1.0 x) (- 1.0 x))))`.
- N47: `ease-in`, `ease-out` und `ease-in-out` rechnen mit `(clamp x 0.0 1.0)` statt x.

## Nachtrag 1, 22.12.2026, 18:42 UTC: deine Antworten

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 1 Was heißt die Zeit in `(smooth licht 0.05)`? | „A: Zeitkonstante, läuft weich aus“ (empfohlen) | 18:36:27 |
| 2 Wovon gibt `age` das Alter? | „A: Von einer Quelle, etwa einem Sensor“ (empfohlen) | 18:38:51 |
| 3 Gibt `time-true` eine Dauer oder eine Zahl in Sekunden? | „A: Eine Dauer“ (empfohlen) | 18:39:01 |
| 4 Wo steht in `history` der neueste Wert? | „A: Vorn, Platz 0 ist jetzt“ (empfohlen) | 18:39:14 |
| 5 Was steht in `history`, bevor genug Werte da waren? | „A: Der älteste Wert, den es gibt“ (empfohlen) | 18:39:28 |
| 6 Wann schaltet `debounce` um? | „A: Wenn der neue Wert t Sekunden steht“ (empfohlen) | 18:39:53 |

Als du gewählt hast, stand kein Nachtrag im Dokument. Karte 1 kam um 18:29 UTC, die anderen fünf um 18:38 UTC auf einmal, weil du sie alle sehen wolltest. An allen sechs hast du gewählt, was ich empfohlen habe: Die Sätze gelten so, wie sie oben unter A stehen, und kein Wortlaut ändert sich. Die Karten kamen damit nicht in der Reihenfolge „eine nach der anderen“, die das Dokument oben ankündigt; keine hing an der Antwort einer anderen.

## Nachtrag 2, 22.12.2026, 21:32 UTC: was der Bau gezeigt hat

Du hast um 18:41:33 UTC „Ja, bauen“ gewählt. Alle 47 Sätze sind jetzt Regeln, und das Modell rechnet sie. Was es zu den Programmen aus den Tabellen oben sagt, stimmt mit dem überein, was ich dort von Hand oder mit einem `defop` ausgerechnet habe, bis auf das Folgende. Ein Satz bekommt ein Wort dazu, eine Frage bleibt offen, und an einer Stelle hält das Modell an, wo oben ein Ergebnis steht. Eine Karte braucht nichts davon: Kein Programm in `korpus/neu/` und keines auf einer Seite eines Szenarios läuft unter einer anderen Antwort anders.

**N41 bekommt „oder `:resize`“.** Der Satz oben sagt, hinter dem Startwert eines `prev` stehe nichts oder genau `:reset`. [[RASTER-59]] ist aber entschieden und nennt an einer Zelle auch `:resize`; was es annimmt, fragt [[NR-82]]. Der Satz heißt deshalb:

- N41 (neu): Steht hinter dem Startwert eines `prev` etwas anderes als `:reset` mit einem Ausdruck oder `:resize`, ist es `E-FORM-03`.

**Eine offene Frage: `changed?` und `debounce` über einem Pool auf der GPU, [[NR-121]].** N7 sagt „über einem Raster“, und ein Pool ist kein Raster. Der Grund ist derselbe, der Code könnte ein anderer sein. Das Modell hält dort an. Empfohlen ist `E-LIFT-02` wie über einem Bild.

**Dasselbe Wort an zwei Stellen, eine davon in einem Zweig.** [[EACH-34]] verlangt dort die Warnung `W-ZUSTAND-01`. Das Modell gibt sie heute für keinen Operator; an einem eigenen Operator mit Zustand hält es deshalb an ([[DEFOP-04]]), und an denen dieses Pakets nun auch. Das Beispiel in [[EACH-34]] gibt darum nicht 0.5 und -0.5, wie oben unter „Entschiedene Beispiele“ steht, sondern hält am Kasten `instances` an. Rechnen könnte es das Modell; es fehlt nur die Warnung. Sie gehört in ein kleines Issue für alle Operatoren zugleich.

**Nicht als Text in Fuga.** Ich hatte angekündigt, das Modell rechne die Operatoren „als Texte in Fuga, soweit das geht“. Es rechnet sie jetzt in einem Schritt je Aktivierung, aus dem, was ihre Zelle hält, und den Argumenten. Das ist kürzer, ein Fehler zeigt auf die Zeile des Programms und nicht auf eine in der Bibliothek, und `changed?`, `history` und `gather` nehmen jeden Typ, was ein `defop` heute nicht könnte.

**Kleinigkeiten, die kein Satz oben sagt:**

- Bei `(prev x start :reset c)` steht der Startwert nach N40 zweimal im Baum. Ist in ihm ein Fehler, meldet `check` ihn zweimal, in derselben Zeile.
- `(since-enter)` nach einem Reset ohne neuen Eintritt beginnt mit dem `tick-dt` dieses Ticks, nicht mit null. So rechnet auch der `defop` unter „Belege“; N22 zählt genau genommen seit dem letzten Eintritt, aber ein Reset nimmt dem Operator, was er sich gemerkt hat ([[RESET-02]]).
- „Mindestens t Sekunden“ in `debounce` ist genau gerechnet, mit der `Float`, die da steht: 0.05 ist dort ein wenig mehr als 0.05, und `(debounce x 0.05)` schaltet bei 60 Ticks in der Sekunde im vierten Tick nach der Änderung, nicht im dritten. Ebenso ist `:max-dt 0.1` ein wenig mehr als die 100 ms, die ohne Angabe gelten.
- Ändert ein Swap die Tiefe von `history`, behält die Liste, was passt: Größer steht auf den neuen Plätzen der älteste Wert, kleiner fallen die ältesten weg.
- `changed?`, `debounce` und `history` über Events sind `E-ZUSTAND-01`, wie `prev` ([[PREV-13]]). `(changed? f)` mit einer Funktion ist `E-FUNKTION-02`, wie oben gesagt; `debounce` und `history` ebenso.
- `W-HINWEIS-21` kommt nur an einem Namen, nicht an einem Feld: `p.an` ist kein Name. `W-HINWEIS-22` kommt auch an einem Feld eines äußeren Namens, denn dort steht der Name.
- `hold-when` steht in keiner Pipe, wie jede Form außer `for-each` ([[DEFOP-32]]).
- `(pulse-rate t)` mit einem `Int` gibt zwei Befunde, `E-FORM-03` und `E-TYP-09`; mit einem `Float` nur den ersten.
- `time-true`, `since-enter`, `debounce` und `pulse-rate` in einem `for-each` über einen Pool auf der GPU sind noch kein Fehler: Dass eine `Duration` dort nicht liegen darf, sagt erst das Paket „Rechnen mit Bildern“ (Pull Request 365). Bis dahin hält das Modell an. Ebenso hält es an `smooth` und den drei `ease-` über einem Bild.

**Der Korpus.** Die fünf Zeilen sind umgeschrieben, wie oben vorgeschlagen. Drei alte Dateien und eine aus der Probe bekommen jetzt einen Fehler, weil der Prüfer erst jetzt so weit kommt:

| Datei | Zeile | Befund |
| --- | --- | --- |
| `korpus/18-klang` (die alte Fassung) | 86 `(history mix 256)` | `E-AUFRUF-01`, wie W7 es sagt |
| `korpus/32-scopes` | 37 `(> (time-true dunkel) 10.0)` | `E-TYP-09`, wie Karte 3 A es sagt |
| `korpus/projekt/szenen/finale` | 10 `(* 0.05 t)`, `t` ist `(since-enter)` | `E-TYP-09`: Auch `(since-enter)` ist eine Dauer |
| Probe `G08-zustand-ueber-range-und-geschachtelt` | 9 `(control ziel)` | `E-PORT-03`: Das Control ist nicht deklariert; bisher hielt der Prüfer davor an `smooth` an |

## Nachtrag 3, 22.12.2026, 22:07 UTC: was die Durchsicht gefunden hat

Eine Durchsicht mit frischem Blick hat den Bau gegen dieses Dokument gelesen. Sie fand Fehler im Modell, die behoben sind und keinen Satz ändern, und einen Satz, der nicht sagt, was sein eigenes Beispiel zeigt. Eine Karte braucht nichts davon: Kein Programm in `korpus/neu/` und keines auf einer Seite eines Szenarios ruft `since-enter` unter einem Reset oder ändert einen dieser Operatoren in einem Swap.

**N22 sagt jetzt auch, was ein Reset tut.** Oben zählt `(since-enter)` die Zeit „seit dem letzten Tick, in dem `(entered?)` an derselben Stelle wahr war“. Ein Reset ist kein Eintritt; nach dem Satz liefe die Zeit also weiter, obwohl ein Reset dem Operator alles nimmt, was er sich gemerkt hat ([[RESET-02]]). Nachtrag 2 ließ sie dann mit einem `tick-dt` beginnen. Im Tick eines Resets ist aber `(time-true true)` null und `(first?)` wahr, und `(since-enter)` soll dort dasselbe sagen. Der Satz heißt deshalb, gebaut wie N20:

- N22 (neu): `(since-enter)` ist als `Duration` null, wenn `(entered?)` an derselben Stelle wahr ist, bei der ersten Aktivierung und nach einem Reset, und sonst der vorige Wert plus `tick-dt`.

Der Punkt zu `(since-enter)` unter „Kleinigkeiten“ in Nachtrag 2 gilt damit nicht mehr. An den Beispielen oben ändert sich nichts. Mit `t` als Zähler gibt `(reset-when (= t 3) (seconds (since-enter)))` jetzt 0, 1/60, 0, 1/60. Bringt erst ein Swap den Operator in einen Kontext, der schon läuft, beginnt die Zeit mit dem Swap.

**[[NR-121]] fragt mehr.** Nicht nur über einem Pool auf der GPU, auch über einer Liste oder einem `Option`, in dem ein Bild oder ein solcher Pool steckt, müssten `changed?` und `debounce` auf der CPU vergleichen, was auf der GPU liegt: `(changed? [bild bild])`, `(changed? (Some bild))`, `(debounce (history bild :depth 2) 0.03)`. Das Modell hält auch dort an. Empfohlen bleibt `E-LIFT-02`.

**Swap: zwei Fälle, die kein Text sagt, stehen jetzt in [[NR-60]].**

- Ein Operator dieses Pakets ist ein ganzer Zweig eines `if`, und nach dem Swap steht dort derselbe oder ein anderer. Bisher bekam der neue die Zelle des alten, auch wenn beide Verschiedenes darin halten.
- Der Swap legt ein zweites `hold-when` um ein `hold-when` oder nimmt es weg. Welches von beiden den gehaltenen Wert behält, sagt N38 nicht.

An beiden hält das Modell an. Ändert ein Swap den Typ von `x` in `(changed? x)` oder den des Schlüssels in `added` und `removed`, hält es am Kasten `shapes` an, wie überall, wo eine Zelle ihren Typ wechselt ([[SWAP-11]]).

**Was hinter einem Port steht.** Den Typ dessen, was ein Port liefert, sieht der Prüfer noch nicht. Kommt dort ein `Int` an, wo einer dieser Operatoren ein `Bool`, ein `Float` oder Events nimmt, oder trüge er Events in einen späteren Tick, hält das Modell im Lauf an, statt einen Wert zu geben oder abzustürzen.

**Kleinigkeiten:**

- Der Halt am Kasten `instances` aus Nachtrag 2 gilt für die Operatoren des neuen Kapitels, nicht für `pulse-every` und `prev`. Dort fehlt die Warnung `W-ZUSTAND-01`, wie schon bisher.
- Eine Zahl hinter `:max-dt`, die so klein ist, dass sie zur Dauer 0 wird, etwa `0.0000000000001`, macht `tick-dt` zu null. Einen Kehrwert hat es dann nicht; wer dort `tick-rate` liest, für den hält das Modell an.
- Im alten Korpus wird `40-modell` Zeile 31, `(> (age maske) 0.5)`, noch nicht `E-TYP-09`, wie oben unter Karte 3 A steht. Das Modell hält davor an `age` an, das erst das Paket „Geräte und Ausgänge“ bringt.
- `E-ZUSTAND-01` für diese Operatoren im `for-each` über Events (Z2) meldet das Modell nicht; es hält dort an, wie bei einem `prev` ([[EACH-31]]).
- `smooth` und was in `Duration` zählt lesen `tick-dt`, ohne dass der Text es zeigt. Welche Rate das ist, sagt kein Text; den Hinweis auf teure Rechnungen in jedem Tick ([[INCR-28]]) leitet das Modell daraus nicht ab.

## Nachtrag 4, 23.12.2026, 14:02 UTC: was vorher auf `main` kommt

Vor diesem Paket kommen „Rechnen und Farbe“ (Pull Request 349), „Rechnen mit Bildern“ (365), „Text und Daten“ (374) und einige kleinere Pull Requests auf `main`. Sie beantworten Fragen, an denen das Modell hier bisher anhielt. Kein Satz N1 bis N47 ändert sich. Zwei Fragen bleiben offen und bekommen eine eigene Notiz; das Paket entscheidet sie nicht.

**Swap.** Nachtrag 3 stellte zwei Fälle zu [[NR-60]]. Die Frage ist inzwischen beantwortet ([[ADR-0108]], [[SWAP-19]], [[SWAP-20]]), und die Antwort deckt den ersten Fall:

- Ist ein Operator dieses Pakets ein ganzer Zweig, findet der Swap seine Zelle wie die eines `prev` über einem Ausdruck: Steht dort danach derselbe Operator, läuft er weiter; steht dort ein anderer, ist die Zelle verloren, und ohne `confirm` lehnt der Swap ab.
- Legt der Swap ein `hold-when` um ein anderes oder nimmt er das äußere weg, sagt die Antwort nicht, welches den gehaltenen Wert behält. Das fragt jetzt [[NR-124]], und das Modell hält dort an. Empfohlen ist: Die Stelle entscheidet, das neue äußere steht dort, wo das alte stand, und hält dessen Wert.

**Eine Zeit in einer Zelle auf der GPU, [[NR-125]].** Oben und in Nachtrag 2 steht, `time-true`, `since-enter`, `debounce` und `pulse-rate` gingen in einem `for-each` über einen Pool auf der GPU nicht, weil „Rechnen mit Bildern“ sagt, dass eine `Duration` dort nicht liegt. Das Paket sagt es für Texel und für Pools ([[RASTER-90]], [[GPU-84]]), für eine Zelle sagt es kein Text. Das Modell hält weiter an, auch an einem `prev`, dessen Zelle eine Zeit hält. Empfohlen ist `E-TYP-09` wie am Pool. Mit `(seconds tick-dt)` in einem `Float` geht es heute schon.

**Über Bildern rechnet es jetzt.** `(smooth bild 0.5)` steht bei einem Bild, das sich nicht ändert, auf diesem Bild; wo ein Operator `Lerp` braucht, genügt einem Bild jetzt das `Lerp` seiner Texel ([[FADE-52]]). `ease-in`, `ease-out` und `ease-in-out` rechnen Texel für Texel ([[LIB-59]]). Ein Bild aus `Int` ist an `smooth` `E-TYP-12`, wie ein `Int`.

**`:resize` an einer Zelle.** [[NR-82]] ist beantwortet: `r` in `:resize r` ist `:nearest` oder `:reset` ([[RASTER-70]]). N41 bleibt, wie er in Nachtrag 2 steht; `:reset c` und `:resize r` dürfen nebeneinander stehen.

**Was ein Port liefert.** Den Typ sieht der Prüfer jetzt ([[PORT-17]]). Ein `Int` aus einem Port an `rising` oder `smooth` ist deshalb ein Fehler und kein Halt mehr. Anhalten muss das Modell nur noch, wo Events hinter einem Aufruf stehen.

**[[NR-121]] fragt auch nach einem Record, einem Paar und einer Map,** in denen ein Bild steckt. Der Grund ist derselbe wie in Nachtrag 3.

**Beispiele, die anders werden, ohne dass sich ein Satz ändert:**

- Zwei entschiedene Beispiele in [[SWAP-20]] schreiben eine Kante von Hand, `(and nah (not (prev nah false)))`. Sie bekommen jetzt den Hinweis `W-HINWEIS-21` nach N17; ihre Werte bleiben.
- `(hold-when (< 2 t) 0.5 :init 0)` hat noch einen Befund statt zwei, wie dasselbe `let` von Hand.
- In [[POSE-08]] steht statt `smooth` ein Name, den es nicht gibt; die Notiz will zeigen, dass das Modell an einem unbekannten Namen anhält.
