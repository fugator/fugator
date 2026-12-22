# Abläufe: Fragen zum Entscheiden

Paket Abläufe, [Issue #422](https://github.com/fugator/fugator/issues/422). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Ablauf ist „tu das, warte, tu das“: Licht an, 2 Sekunden warten, Tür auf. Heute zählt man dafür selbst Ticks und Schritte.
2. Ich empfehle eine Form, `(sequence …)`. Ihre Schritte stehen untereinander, und zwischen ihnen darf gewartet werden: auf eine Zeit, auf ein Ereignis oder auf eine Bedingung.
3. Ein Ablauf darf auch einen Wert haben: `(stay (Gelb) :for 1.0)` heißt „bleib eine Sekunde bei Gelb“. Der Rest des Programms leitet daraus Licht und Bild ab, mit den Formen, die es gibt.
4. Der Museumsablauf aus dem Bericht über die Lücken braucht so 72 Wörter statt 157, und im Graph ist er ein Streifen von Kästen statt 73 Knoten.
5. Acht Karten (K1 bis K8). Gebaut wird erst auf dein Wort.

## Worum es geht

**Auftrag.** Johannes hat am 22.12.2026 um 19:22:22 UTC auf die Karte „Sollen wir diese vier Lücken jetzt angehen?“ mit „Ja, alle vier“ geantwortet. Für Abläufe heißt das nach dem Text der Karte: vorbereiten, also dieses Dokument und die Karten; wie sie genau aussehen, entscheidet er auf den Karten.

**Was entschieden ist** und hier nicht zur Wahl steht:

- Es gibt eine Definitionsform. `korpus/befunde.md`, W3 Regel 1: „Es gibt eine Definitionsform, `defop`. `defprocess` in der Bedeutung der Spezifikation v0.2 (Node mit State) entfällt.“
- Die Stelle, an der ein Ablauf steht, ist Zustand und überlebt einen Swap. E16 Regel 8: „**Die Prozess-Position ist eine Zelle.** Sie ist sicher, wenn alle Schritte vor dem laufenden unverändert sind, oder wenn der laufende Schritt unverändert und sein Inhalt eindeutig ist, oder wenn der Schritt einen Namen trägt (`:step name`). Sonst: Flüchtiges beginnt von vorn, Bestand wird abgelehnt. Durchlaufene Schritte laufen nicht erneut.“ Dazu `nd-abschluss.md` N9: „Benannte Schritte eines Ablaufs (`:step`) haben noch keine Schreibweise. E16 Regel 8 gilt als Grundsatz; die Form kommt aus NI.“
- Ein Schritt, der scheitert, hält nichts auf. `ne-abschluss.md` 5.2b: „Scheitert die Aktion eines Schritts in einem Ablauf, bleibt sie aus, und der Ablauf geht weiter, außer seine Bedingung hängt selbst am Fehler (folgt aus Regel 6).“
- Eine abgelaufene Frist ist kein Fehler. `ne-abschluss.md`: „Ein Zeitlimit ist ein Wert (`Option`); `21` schreibt `match` oder `or-else`; die Form des Wartens bleibt NI (N21.4, P6).“ Mehr dazu in K5.
- In einem Zweig, der nicht läuft, steht die Zeit ([[EVERY-12]], [[EVERY-13]]), und `(reset-when c …)` beginnt allen Zustand neu ([[RESET-02]]).
- Ein Event ist nur in dem Tick da, dem es zugestellt ist ([[PORT-05]], [[SRC-20]]).

**Was offen ist.** `kern.md` 10.3 führt unter NI „Form und Schritte von Abläufen (`defprocess` im Korpus)“, und K3 sagt: „Welche Schritte ein Ablauf kennt (`repeat` in `21`), entscheidet NI.“ Das ist dieses Paket. Aus dem Korpus kommen dazu die Befunde N21.2, N21.4, N21.6 und N21.7.

**Wie gerechnet ist.** `sequence` kennt das Modell nicht. Die Ergebnisse unter den Empfehlungen habe ich so gerechnet: Ein Wegwerfprogramm schreibt den Ablauf nach den Sätzen unten in `let`, `match`, `if` und `prev` um, und das Modell an `main` rechnet diese Umschreibung. Zur Probe habe ich dieselben Sätze ein zweites Mal gebaut, als Generator in Python, und beide an 122 zufälligen Abläufen über je 60 Ticks verglichen: dieselben Wirkungen in derselben Reihenfolge. Was unter einer anderen Antwort herauskäme, ist von Hand gerechnet, außer wo „gerechnet“ dabeisteht. Ticks zählen ab 0, `main` hat 60 je Sekunde.

## So sieht es aus

Das Museum: Jemand drückt Start, die Tür geht zu, das Licht aus, der Film läuft, das Licht geht an, die Tür auf. Mit Halt bricht die Aufsicht ab.

```fuga
(defenum Phase (Bereit) (Schliessen) (Dunkel) (Film))
(Trigger start)
(Trigger halt)
(Control tuer-zu :default 0)
(let [phase (reset-when (fired? halt)
        (sequence
          (repeat
            (send 1.0 -> tuer)
            (stay (Bereit) :until (fired? start))
            (send 0.0 -> tuer)
            (if (stay (Schliessen) :until (= (control tuer-zu) 1) :timeout 10.0)
              (do (stay (Dunkel) :for 2.0) (stay (Film) :for 5.0))
              (nothing)))))
      licht (xfade phase :time 2.0
              ((Bereit) 1.0) ((Schliessen) 1.0) ((Dunkel) 0.0) ((Film) 0.0))]
  (send licht -> dimmer)
  phase)
```

Der Ablauf sagt nur, in welcher Phase der Raum ist. Das Licht blendet `xfade` in 2 Sekunden, auch beim Abbruch. Gerechnet, mit Start nach 1 s und „Tür ist zu“ nach 3 s:

| | Phase | Licht |
| --- | --- | --- |
| 0 s | `Bereit`, `1.0 -> tuer` | 1.0 |
| 1 s, Start | `Schliessen`, `0.0 -> tuer` | 1.0 |
| 3 s, Tür zu | `Dunkel` | fällt in 2 s auf 0 |
| 5 s | `Film` | 0.0 |
| 10 s, Ende | `Bereit`, `1.0 -> tuer` | steigt in 2 s auf 1 |
| Halt bei 7 s statt des Endes | sofort `Bereit`, `1.0 -> tuer` | steigt ab dort in 2 s auf 1 |
| die Tür geht nie zu | `Schliessen` bis 11 s, dann `Bereit`, `1.0 -> tuer` | bleibt 1.0 |

**Die Schritte**, alle neu:

| Schritt | was er tut |
| --- | --- |
| eine Wirkung, etwa `(send 1.0 -> tuer)` | geschieht einmal, ohne Zeit zu brauchen |
| `(wait 2.0)` | wartet 2 Sekunden |
| `(wait-for c)` | wartet, bis `c` wahr ist |
| `(stay k :for 2.0)`, `(stay k :until c)`, `(stay k)` | wartet ebenso, und solange ist `k` der Wert des Ablaufs; ohne Angabe für immer |
| `(repeat …)`, `(repeat :times 3 …)` | wiederholt seine Schritte, für immer oder dreimal |
| `(together a b)` | lässt `a` und `b` zugleich laufen und geht weiter, wenn beide fertig sind |
| `let`, `do`, `if`, `when`, `match` | wie sonst, und in ihnen dürfen Schritte stehen |

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt (ADR-0079 Satz 1).

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| K1 | Wie sagt ein Ablauf, was gerade gilt? | Ampel (Bericht, `31`) | A: eine Zeile je Phase. B: zwei Schritte je Phase, und einer lässt sich vergessen. C: Der Ablauf hat keinen Wert, `licht` ist `E-TYP-09` | keiner |
| K2 | Was geschieht am Ende? | Tür und Licht (Bericht, `d1`) | A: Der zweite Besucher drückt vergeblich, bis `repeat` dasteht. B: Es geht von selbst von vorn los | keiner |
| K3 | Hält ein Name im Ablauf seinen Wert? | Farbe vom Regler | A: Boden und Wand bekommen dieselbe Farbe. B: Der Boden bekommt die von jetzt | N21.2 („Lokale Namen muessen ueber wait hinweg leben“) |
| K4 | Wie bricht man ab? | Museum (Bericht, `32`) | A: `reset-when`, zurück an den Anfang. B: eine Form mehr, und es geht dahinter weiter | N21.6 („Abbruch, wenn die Szene verlassen wird (reset-when)“) |
| K5 | Wie sagt man, was bei Zeitablauf geschieht? | Museum, die Tür klemmt | A: `if`, beide Wege stehen da. B: Der Film läuft bei offener Tür. C: `match` auf `Some` und `None` | `ne-abschluss.md` („Ein Zeitlimit ist ein Wert (`Option`)“) |
| K6 | Beginnt ein Schritt jedes Mal neu? | Museum, zweite Besucherin | A: Der Film beginnt von vorn. B: Er läuft bei Bild 300 weiter | [[PREV-03]], [[FADE-24]] |
| K7 | Darf ein Ablauf Schritt eines anderen sein? | dreimal blinken (`21-ablauf`) | A: blinkt dreimal, dann geht die Tür auf. B: `E-ABLAUF-01`. C: Alles beginnt zugleich | keiner |
| K8 | Bleibt ein Ablauf im Takt der Zeit? | Blitz auf Sechzehntel | A: 480 Blitze je Minute. B: 450, nach einer Minute 4 s zu spät | keiner |

Ohne Karte bleiben die Wurzeln und Konflikte W1 bis W6, die kleinen Fragen P1 bis P12 und die Folgerungen Z1 bis Z10. Der Merge des Pull Requests beantwortet sie, und die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). Willst du zu einem davon doch eine Karte, sag es.

## Wurzeln und Konflikte

**W1. Eine eigene Form, keine Umschreibung.** Ein Ablauf lässt sich in vorhandene Formen umschreiben, so habe ich gerechnet. Für die Werte im laufenden Programm reicht das. An drei Stellen reicht es nicht:

- *Swap.* In der Umschreibung ist die Stelle eine Zahl. Ein Ablauf steht bei `(stay (Gelb) :for 1.0)`, dem zweiten Schritt, und du fügst ganz vorn einen Schritt ein. Gerechnet springt die Umschreibung zurück auf Grün, weil Schritt 2 jetzt Grün heißt. E16 Regel 8 verlangt, dass er bei Gelb bleibt.
- *Reihenfolge.* Am Ende eines `repeat` laufen im selben Tick die letzten und die ersten Schritte, siehe W2.
- *Doppelter Text.* Was hinter einem `if` mit Schritten kommt, stünde in beiden Zweigen, und jeder Zustand darin wäre zweimal da.

Die Umschreibung bleibt für den Bau nützlich: als zweite Rechnung, die mit der ersten übereinstimmen muss.

**W2. Wirkungen folgen der Reihenfolge, in der der Ablauf sie erreicht (N25).** [[EFFECT-14]] sagt: „Die Wirkungen eines Ticks folgen ihrer Stelle im Text des umgeschriebenen Programms, gleich in welcher Reihenfolge gerechnet wird.“ In `(repeat (send 1.0 -> licht) (wait 0.1) (send 0.0 -> licht))` gehen nach dem Warten beide `send` im selben Tick hinaus: erst 0.0 vom Ende, dann 1.0 vom neuen Anfang. Nach dem Text wäre es umgekehrt, und die Lampe bliebe aus. ADR-0134 nimmt deshalb die Schritte eines Ablaufs von diesem Satz aus: Der ganze Ablauf steht an seiner Stelle im Text, und darin gilt die Reihenfolge der Schritte.

**W3. Kein `defprocess`, kein Name, keine Priorität.** Der Korpus schreibt `(defprocess intro [] :priority 200 …)`. Ein Ablauf ist hier ein Ausdruck wie jeder andere: Er steht, wo ein Wert oder eine Wirkung stehen darf, und wer ihm einen Namen geben will, schreibt `(defop intro [] -> Unit (sequence …))`. Wer gewinnt, wenn zwei auf denselben Fader schreiben (N21.3), ist eine Frage an die Ausgänge und Controls, nicht an den Ablauf.

**W4. Wie ein Swap den laufenden Schritt findet (N26, N27).** E16 Regel 8 nennt drei Wege und keine Rangfolge. Sie können sich widersprechen: Du fügst direkt vor dem laufenden Schritt einen neuen ein. Alle Schritte davor sind unverändert, das zeigt auf den neuen; der Text des laufenden ist eindeutig, das zeigt auf den alten. Ich empfehle: zuerst der Name, dann der Text, dann die Zahl der Schritte davor. So läuft der alte Schritt weiter, und der neue gilt als durchlaufen. Findet keiner der drei Wege den Schritt, ist die Stelle verloren. Das ist ein Verlust und braucht eine Bestätigung ([[SWAP-12]], [[SWAP-14]]); mit ihr beginnt der Ablauf von vorn.

**W5. `repeat` ist ein Schritt, keine Form des Kerns.** K3 hat `repeat` als Form gestrichen und die Schritte an NI gegeben. `wait`, `wait-for`, `stay`, `repeat` und `together` gibt es nur in einem `sequence`; wo es keines gibt, bleiben es freie Namen (N1).

**W6. Verengungen durch Karten.** Zwei Empfehlungen weichen von entschiedenem Text ab: K5 A gibt `Bool` statt `Option`, wo auf eine Bedingung gewartet wird, und K6 A nimmt Schritte vom Einfrieren aus. Beide stehen auf ihrer Karte.

## K1. Wie sagt ein Ablauf, was gerade gilt?

Die Fußgängerampel: Grün, bis jemand drückt, dann noch 2 s Grün, 1 s Gelb, 5 s Rot, 1 s Rot-Gelb.

**A, empfohlen: `stay`, eine Zeile je Phase.**

```fuga
(sequence
  (repeat
    (stay (Gruen) :until (fired? knopf))
    (stay (Gruen) :for 2.0)
    (stay (Gelb) :for 1.0)
    (stay (Rot) :for 5.0)
    (stay (RotGelb) :for 1.0)))
```

**B: erst sagen, was gilt, dann warten.**

```fuga
(sequence
  (repeat
    (show (Gruen)) (wait-for (fired? knopf)) (wait 2.0)
    (show (Gelb)) (wait 1.0)
    (show (Rot)) (wait 5.0)
    (show (RotGelb)) (wait 1.0)))
```

**C: Ein Ablauf tut nur etwas.** Er hat keinen Wert; die Ampel ist ein Port, an den er sendet.

```fuga
(sequence
  (repeat
    (send (Gruen) -> ampel) (wait-for (fired? knopf)) (wait 2.0)
    (send (Gelb) -> ampel) (wait 1.0)
    (send (Rot) -> ampel) (wait 5.0)
    (send (RotGelb) -> ampel) (wait 1.0)))
```

| | A | B | C |
| --- | --- | --- | --- |
| Knopf bei 1 s | Gelb ab 3 s, Rot ab 4 s, Rot-Gelb ab 9 s, Grün ab 10 s (gerechnet) | ebenso | ebenso, an dem Port |
| `(let [licht (sequence …)] …)` | `licht` ist der Wert der Phase | ebenso | `licht` ist `()`; wer es als `Licht` benutzt, bekommt `E-TYP-09` |
| ein vergessenes Warten | eine Phase hat immer ihre Dauer | `(show (Gelb)) (show (Rot))`: Gelb erscheint nie, ohne Fehler | ebenso |
| ein Bild, das sich bewegt, 5 s lang | `(stay (film t) :for 5.0)` | `(show (film t)) (wait 5.0)` | geht nicht; ein `send` geschieht einmal |

**Sätze unter A:** N12 und N13. Unter B treten an ihre Stelle „`(show k)` macht `k` zum Wert des Ablaufs, bis das nächste `show` kommt“ und „Vor dem ersten Warten eines Ablaufs mit Werten steht ein `show`“. Unter C fallen sie weg, und `stay` gibt es nur mit einer Wirkung darin.

**Warum A.** Dauer und Phase stehen beieinander, im Text und im Kasten des Graphs. **Gegenposition.** Unter B gibt es nur ein Warten statt dreier Angaben an `stay`, und Grün steht nur einmal da. C hält die Sprache kleiner, aber dann muss jeder Ablauf, der ein Bild steuert, über einen Port gehen, und den liest das eigene Programm erst einen Tick später.

## K2. Was geschieht am Ende eines Ablaufs?

```fuga
(sequence
  (wait-for (fired? start))
  (send 1.0 -> licht)
  (wait 2.0)
  (send 1.0 -> tuer)
  (wait 3.0)
  (send 0.0 -> licht)
  (send 0.0 -> tuer))
```

Der erste Besucher drückt nach 1 s, der zweite nach 8 s.

| | A, empfohlen: Er ist fertig und steht still | B: Er beginnt von selbst von vorn |
| --- | --- | --- |
| erster Besucher | Licht 1 s, Tür 3 s, beides aus 6 s (gerechnet) | ebenso |
| zweiter Besucher | nichts geschieht | Licht 8 s, Tür 10 s, aus 13 s (gerechnet) |
| was man für das andere schreibt | `(repeat …)` um die Schritte | `(stay (nothing))` als letzten Schritt |
| ein Ablauf mit Werten, etwa `(sequence (stay 0.0 :for 3.0) (stay 1.0 :for 2.0))` | `E-ABLAUF-03`, bis er mit `(stay k)` oder `(repeat …)` endet: Welcher Wert danach gilt, muss dastehen | nach 5 s wieder 0.0 |

**Sätze unter A:** N15 und N16. Unter B: „Nach seinem letzten Schritt beginnt ein Ablauf im selben Tick wieder beim ersten“, und `(repeat …)` ohne `:times` fällt weg.

**Warum A.** Es geschieht, was dasteht, und ein Intro läuft nur einmal. **Gegenposition.** Ampel, Museum und Anfrage aus dem Bericht wiederholen sich; B spart dort eine Klammer. Vergisst man unter A das `repeat`, fällt es erst beim zweiten Druck auf. Vergisst man unter B das Anhalten, läuft das Intro in der Show ein zweites Mal.

## K3. Hält ein Name im Ablauf seinen Wert?

Auf Knopfdruck bekommt erst die Wand die Farbe vom Regler, eine Sekunde später der Boden. Dazwischen bewegt jemand den Regler von 0.2 auf 0.9.

```fuga
(sequence
  (let [f (control farbe)]
    (send f -> wand)
    (wait 1.0)
    (send f -> boden)))
```

| | A, empfohlen: Er merkt sich, was beim Erreichen galt | B: Er gilt immer jetzt |
| --- | --- | --- |
| Wand | 0.2 | 0.2 |
| Boden | 0.2 (gerechnet) | 0.9 |
| was man für das andere schreibt | `(control farbe)` statt `f`, oder das `let` außen um den Ablauf | nichts; man baut sich mit `prev` ein Gedächtnis |

**Sätze unter A:** N17 und N18. Unter B entfallen beide.

**Warum A.** Das `let` ist ein Schritt wie die anderen und geschieht einmal. **Gegenposition.** Überall sonst in Fuga ist ein Name lebendig, und A macht im Ablauf eine Ausnahme. Die Falle: `(let [h (smooth pegel 0.1)] (stay (balken h) :for 5.0))` zeigt unter A fünf Sekunden lang denselben Balken. Dafür gibt es unter A den Hinweis `W-HINWEIS-24` an einem Namen, dessen Ausdruck Zustand hat. Richtig steht das `let` dort im `stay`; was darin steht, ist lebendig.

## K4. Wie bricht man einen Ablauf ab?

Im Museum läuft der Film, die Aufsicht drückt Halt. Die Tür muss auf, das Licht an, und der nächste Besucher muss wieder starten können.

**A, empfohlen: mit `reset-when`, das es gibt.** Der Ablauf steht danach wieder am Anfang, und seine ersten Schritte sind die Grundstellung:

```fuga
(reset-when (fired? halt)
  (sequence
    (repeat
      (send 1.0 -> tuer)
      (stay (Bereit) :until (fired? start))
      (send 0.0 -> tuer)
      …)))
```

**B: ein eigener Schritt `until`.** Er bricht ab, was in ihm steht, und danach geht es dahinter weiter:

```fuga
(sequence
  (repeat
    (stay (Bereit) :until (fired? start))
    (until (fired? halt)
      (send 0.0 -> tuer)
      …)
    (send 1.0 -> tuer)))
```

| | A | B |
| --- | --- | --- |
| Halt im Film, bei 7 s | im selben Tick `1.0 -> tuer` und `Bereit`, das Licht kommt in 2 s (gerechnet) | ebenso |
| beim Start des Programms | die Tür bekommt einmal `1.0`, die Grundstellung | nichts; die Tür steht, wie sie steht |
| Halt, während niemand den Film sieht | die Grundstellung geht noch einmal hinaus | nichts |
| nur den Film überspringen, dann weiter | `(stay (Film) :until (fired? weiter) :timeout 60.0)` für einen Schritt; über mehrere Schritte geht es nicht | `until` um diese Schritte |

**Satz unter A:** keiner, es folgt aus [[RESET-02]] und N3. Unter B kommt dazu: „`(until c s …)` beendet seine Schritte in dem Tick, in dem `c` wahr ist, frühestens im Tick nach ihrem Beginn, und der Ablauf geht dahinter weiter.“

**Warum A.** Keine neue Form, und die Grundstellung stimmt auch nach einem Neustart. **Gegenposition.** B kann einen Teil abbrechen und den Rest behalten. Es lässt sich später dazunehmen, ohne dass ein Programm sich ändert.

Unter beiden Antworten bleibt nach dem Abbruch stehen, was zuletzt gesendet oder ausgegeben wurde (N21.7): Der Ablauf nimmt nichts von selbst zurück.

## K5. Wie sagt man, was bei Zeitablauf geschieht?

Die Tür klemmt und meldet nie „zu“. Nach 10 s soll sie wieder aufgehen, und die Aufsicht bekommt eine Meldung.

**A, empfohlen: Das Warten antwortet mit ja oder nein.**

```fuga
(if (wait-for zu :timeout 10.0)
  (do (send 0.0 -> licht) (wait 60.0))
  (send "Tür klemmt" -> regie))
```

**B: Die Frist hat eigene Schritte, danach geht es weiter.**

```fuga
(wait-for zu :timeout 10.0
  :else (send "Tür klemmt" -> regie))
(send 0.0 -> licht)
(wait 60.0)
```

**C: Das Warten antwortet immer mit `Option`**, wie `ne-abschluss.md` es sagt.

```fuga
(match (wait-for zu :timeout 10.0)
  ((Some _) (do (send 0.0 -> licht) (wait 60.0)))
  ((None) (send "Tür klemmt" -> regie)))
```

| | A | B | C |
| --- | --- | --- | --- |
| die Tür geht zu | Licht aus, 60 s Film | ebenso | ebenso |
| die Tür klemmt | Meldung, kein Film (gerechnet: Meldung und Tür auf im selben Tick) | Meldung, und der Film läuft bei offener Tür | wie A |
| die Frist steht da, aber niemand fragt nach der Antwort | `E-TYP-08`, weil der `Bool` übrig bleibt ([[LET-12]]) | es geht nach 10 s still weiter | `E-TYP-08` |

Wer auf etwas wartet, das einen Inhalt hat, bekommt unter A und C ohnehin die `Option`: `(match (wait-for antwort :timeout 5.0) ((Some a) …) ((None) …))`.

**Satz unter A:** N9. Unter C lautet er „… ist sein Wert `(Some ())`, wenn `c` wahr wurde, sonst `(None)`“. Unter B: „`:else` steht hinter `:timeout` und nennt die Schritte, die laufen, wenn die Zeit abläuft.“

**Warum A.** Beide Wege stehen da, und `if` liest sich wie die Frage. **Gegenposition.** A weicht von der `Option` im entschiedenen Satz ab. Der Sinn bleibt: Die Frist ist ein Wert und kein Fehler.

## K6. Beginnt ein Schritt jedes Mal neu?

Der Film zählt seine Bilder. Die erste Besucherin drückt nach 1 s und sieht ihn 5 s lang, die zweite drückt nach 8 s.

```fuga
(sequence
  (repeat
    (stay (Warten) :until (fired? start))
    (stay (film) :for 5.0)))
```

| | A, empfohlen: Jeder Schritt beginnt neu | B: Er macht weiter, wo er stand |
| --- | --- | --- |
| erste Besucherin | Bild 0 bis 299 (gerechnet) | ebenso |
| zweite Besucherin | Bild 0 bis 299 (gerechnet) | Bild 300 bis 599 (gerechnet) |
| was man für das andere schreibt | den Film außen an einen Namen binden; er läuft dann immer | `(stay (reset-when (entered?) (film)) :for 5.0)` |

**Satz unter A:** N14. Unter B: „Zustand in einem Schritt friert ein, wenn der Schritt endet, und läuft weiter, wenn er wieder beginnt.“

**Warum A.** Ein Schritt hat einen Anfang und ein Ende, wie ein Element, das verschwindet und wiederkommt ([[PREV-03]]: „ein Element-Körper, solange der Schlüssel vorkommt“). **Gegenposition.** Ein Zweig von `if` und `match` macht weiter, und `xfade` ebenso ([[FADE-24]]: „`:inactive :freeze` (Standard) oder `:reset`“). Wer die Regel für Zweige kennt, erwartet B.

## K7. Darf ein Ablauf Schritt eines anderen sein?

Dreimal blinken, dann geht die Tür auf.

```fuga
(defop blinken [(t Float)] -> Unit
  (sequence
    (send 1.0 -> licht) (wait t)
    (send 0.0 -> licht) (wait t)))
(sequence
  (repeat :times 3 (blinken 0.2))
  (send 1.0 -> tuer))
```

| | A, empfohlen: Ja, und der äußere wartet, bis er fertig ist | B: Nein, Schritte stehen im Ablauf selbst | C: Ja, er läuft nebenher |
| --- | --- | --- | --- |
| was geschieht | an bei 0, 0.4 und 0.8 s, Tür bei 1.2 s (gerechnet) | `E-ABLAUF-01` am Aufruf; man schreibt die vier Schritte hin | alle drei beginnen bei 0 s, es blinkt einmal, und die Tür geht bei 0 s auf |

**Sätze unter A:** N19 und N20. Unter B entfällt N19. Unter C: „Der Aufruf eines Operators mit einem Ablauf startet ihn und braucht keine Zeit.“

`licht` und `tuer` sind hier Geräte; an einen Port von `main` darf ein Operator nicht senden ([[EFFECT-07]]).

**Warum A.** `(blinken 0.2)` liest sich wie seine Schritte. C braucht man auch, und es gibt es: Zwei `sequence` nebeneinander im `let` laufen nebenher, und `(together …)` wartet auf beide. **Gegenposition.** Unter A sieht man einem Aufruf nicht an, ob er Zeit braucht; im Graph steht es am Kasten.

## K8. Bleibt ein Ablauf im Takt der Zeit?

Ein Blitz auf jede Sechzehntel bei 120 BPM, also alle 0.125 s. Das sind siebeneinhalb Bilder.

```fuga
(sequence
  (repeat (send 1.0 -> blitz) (wait 0.125)))
```

| | A, empfohlen: Er zählt ab dem Zeitpunkt | B: Jedes Warten zählt ab seinem Bild |
| --- | --- | --- |
| Blitze in den Ticks | 0, 7, 15, 22, 30, 37 (gerechnet) | 0, 8, 16, 24, 32, 40 |
| je Minute | 480 | 450 |
| nach einer Minute Musik | auf dem Schlag, höchstens ein halbes Bild daneben | 4 s zu spät |

**Sätze unter A:** N7 und N8. Unter B lautet N7 „… endet in dem ersten Tick, in dem mindestens t Sekunden vergangen sind“, und N8 entfällt.

**Warum A.** Über Minuten bleibt der Ablauf bei der Musik. Dazu kommt eine Kleinigkeit: 0.2 ist als `Float` ein wenig größer als zwölf Bilder, und unter B dauert `(wait 0.2)` deshalb 13 Bilder statt 12. **Gegenposition.** Unter A dauert dasselbe Warten einmal 7 und einmal 8 Bilder. Ein Ablauf, der auf die Musik hören soll, wartet besser auf ihren Schlag als auf eine Zahl. Céu, eine Sprache für Abläufe in Geräten, rechnet wie A: „the residual `dt` from the preceding timer is reduced from the timer in sequence“ ([Handbuch 0.30](https://ceu-lang.github.io/ceu/out/manual/v0.30/statements)).

## Kleine Fragen ohne Karte

- **P1 Im selben Tick.** Endet ein Warten, laufen die Handlungen dahinter im selben Tick, und das nächste Warten beginnt (N4). Ein Ablauf verliert keine Bilder zwischen den Schritten.
- **P2 Mindestens ein Tick.** Ob ein Warten endet, entscheidet sich frühestens im Tick nach seinem Beginn (N5). Sonst ginge ein einziger Druck durch zwei `(wait-for (fired? knopf))` hintereinander, und ein `repeat` könnte in einem Tick endlos laufen. `(wait 0.0)` heißt „einen Tick warten“.
- **P3 Die Bedingung rechnet ab dem Beginn mit (N6).** So zählt `(wait-for (> (time-true still) (seconds 2.0)))` ab dem Bild, in dem der Schritt beginnt. Gefragt wird ab dem nächsten.
- **P4 Eine Dauer darf sich ändern (N11).** `(wait (control dauer))` liest den Regler in jedem Tick. Zieht man ihn unter die Zeit, die schon vergangen ist, endet das Warten.
- **P5 Beides im selben Tick.** Wird `c` in dem Tick wahr, in dem die Frist abläuft, zählt `c` (N9).
- **P6 Zeiten sind `Float` in Sekunden**, wie bei `(xfade … :time 2.0)`. Eine `Duration` nimmt `wait` nicht; man schreibt `(wait (seconds d))`.
- **P7 Ein `repeat` ohne Warten ist ein Fehler (N22),** `E-ABLAUF-02`, auch mit `:times`. Mehrmals in einem Tick tut man etwas mit `for-each`.
- **P8 Die Frist und die Bedingung in einem Wert (N10).** Wartet man auf eine `Option`, ist der Inhalt gleich da: `(let [a (wait-for antwort)] …)`.
- **P9 `together` (N23)** beginnt alle Teile im selben Tick, in der Folge im Text, und endet mit dem letzten. Einen Wert hat es nicht; für zwei Werte zugleich schreibt man zwei Abläufe.
- **P10 Wo ein Warten stehen darf (N2):** als Schritt, als Ausdruck einer Bindung und als Bedingung von `if` und `when` oder Gegenstand von `match`. In einem Argument, im Körper von `fn` und `for-each` und außerhalb eines Ablaufs ist es `E-ABLAUF-01`.
- **P11 Ein Weg ohne Wert (N24).** Hat die Bedingung eines `if` oder der Gegenstand eines `match` mit Schritten keinen Wert, weil sie gescheitert ist, wartet der Ablauf dort, bis sie einen hat. Der Satz aus NE sagt nur, dass er dann nicht weitergeht.
- **P12 Die Namen.** `sequence` und nicht `process`, weil „Process“ aus VL etwas anderes heißt (`korpus/befunde.md`, Vorgabe an NI). `stay`, weil `hold` in `hold-when` schon „Wert halten“ heißt. `together` statt `parallel`, weil es das Warten auf beide mitsagt. `Seq` ist etwas anderes, eine Sammlung; ich halte die Verwechslung für klein, weil sie nur in Typen steht.

## Folgerungen ohne eigenen Satz

- **Z1 Ein zweiter Druck, während der Ablauf läuft, geht verloren.** Ein Event lebt einen Tick, und niemand wartet darauf. Gerechnet an der Ampel: Ein Druck bei 5 s, während Rot ist, ändert nichts. So hält es QLab auch: „QLab-Cues ignorieren standardmäßig weitere Startbefehle, solange sie laufen“ (`research-showcontrol.md` A5). Wer ihn behalten will, merkt ihn sich außerhalb, `gemerkt (and (or (fired? knopf) (prev gemerkt false)) (not (= (prev licht (Rot)) (Gelb))))`, und wartet auf `gemerkt`; dann folgt gerechnet auf Grün bei 10 s Gelb bei 12 s.
- **Z2 Ein Ablauf in einem Zweig macht Pause.** `(if (= szene (Museum)) (sequence …) …)`: Verlässt man die Szene, steht er samt seiner Zeit. Kommt man zurück, geht es an derselben Stelle weiter. Gerechnet: Licht an, nach 1 s verlässt man die Szene für 4 s, und das Licht geht bei 6 s aus statt bei 2 s. Wer von vorn beginnen will, schreibt `(reset-when (entered?) (sequence …))`.
- **Z3 Je Element ein Ablauf.** In einem `for-each` mit `:key` hat jedes Element seinen eigenen und verliert ihn, wenn es verschwindet.
- **Z4 Neustart.** Mit `:resume true` geht es am selben Schritt mit derselben Restzeit weiter ([[STORE-23]]), ohne beginnt der Ablauf von vorn ([[STORE-21]]).
- **Z5 Aus dem Journal** läuft er gleich noch einmal: Er rechnet nur mit `tick-dt` und mit dem, was der Tick liest. In `:exact` ist er erlaubt.
- **Z6 Eine geänderte Dauer beim Swap** ist eine Wertänderung ([[SWAP-02]]). Gerechnet: Aus 1 s Gelb werden während Gelb 3 s, und Gelb dauert 3 s ab seinem Beginn.
- **Z7 Wo kein Zustand sein darf**, ist auch kein Ablauf: im `fn` `E-REIN-01`, im Startwert `E-REIN-05`, in einer Methode `E-FREI-01`, in einem Operator, der sich selbst aufruft, `E-REKURSION-01`.
- **Z8 In einem `every-when`** rechnet der Ablauf nur, wenn der Körper läuft, mit der Summe der Zeit.
- **Z9 `(stay (send x -> y) :for 2.0)`** sendet zwei Sekunden lang in jedem Tick, weil sein Körper so lange läuft ([[EFFECT-09]]).
- **Z10 Ein Zustandsautomat bleibt ein `match` auf einem Enum.** Ein Aufzug, der von jeder Etage zu jeder fährt, wird als Ablauf nicht kürzer.

## Zusagen

- [[ZS-10]] und [[ZS-29]] halten: Der Zustand eines Ablaufs ist seine Stelle, eine Zeit und seine Namen, und er rechnet nur mit `tick-dt` und dem, was der Tick liest.
- [[ZS-20]] bis [[ZS-24]]: Ein Ablauf unter `(every-when true p)`, `(reset-when false p)`, `(let [w p] w)` und `(if true p p)` läuft in denselben Ticks mit demselben `tick-dt` und gibt dasselbe.
- [[ZS-26]] bis [[ZS-28]] (Swap) halten mit W4: Dieselbe Fassung findet jeden Schritt über den Text oder über die Zahl der Schritte davor. Hin und zurück ergibt dieselbe Stelle, weil jeder der drei Wege in beide Richtungen gleich fragt. Was er nicht findet, beginnt wie beim Start.
- [[ZS-30]] hält: Ein Ablauf ist Zustand und läuft mit seinem Kontext, auch wenn niemand seinen Wert braucht.
- [[ZS-19]] und [[ZS-25]] berührt das Paket nicht. Eine neue Zusage schlage ich nicht vor. Der Bau vergleicht statt dessen jeden kleinen Ablauf mit seiner Umschreibung (W1).

## Wie es im Graph aussieht

Ein Ablauf ist ein Streifen von Kästen, von links nach rechts, einer je Schritt. Im Kasten steht, was gilt und wie lange: „Film, 5 s“. Der laufende ist hell und zeigt die Restzeit. Handlungen sind schmale Striche zwischen den Kästen. `repeat` ist ein Bogen zurück an den Anfang, `if` eine Gabel, `together` zwei Streifen übereinander. Einen Kasten zieht man breiter, und die Dauer im Text ändert sich. Das ist eine Vorgabe für das Werkzeug, keine Regel über Fuga.

## Nicht in diesem Paket

- Springen auf einer Timeline und `on-seek`, Rechnen ohne Echtzeit, Cue-Listen: bleiben in NI.
- `collect` und `grab` aus `39-kalibrierung`, also Werte über viele Schritte einsammeln.
- Warten in Schlägen, `(wait (beats 1 :clock takt))` (N21.5): kommt mit der Uhr. Bis dahin wartet man auf das Event des Schlags.
- Ein `repeat`, das man vorzeitig verlässt, etwa „höchstens dreimal, bis es klappt“. Dafür wäre `until` aus K4 B der Weg.
- `(fade title :to 1.0 :in 2.0)` aus `21-ablauf` als Schritt. Mit `stay` und `xfade` braucht man es selten; als Operator lässt es sich unter K7 A schreiben, sobald das Paket Geräte und Ausgänge entschieden ist.
- Ablauf-Operatoren mit Werten als Schritt: `(defop gelbphase [] -> Licht …)` endet nach K2 A nie, und dahinter käme nichts mehr.

## Wortlaut der neuen Sätze

Unter der jeweiligen Empfehlung. In Klammern die Karte oder der Punkt.

**Form**

- **N1** (W1, W5) „`(sequence s …)` ist eine Form mit mindestens einem Schritt; `wait`, `wait-for`, `stay`, `repeat` und `together` haben ihre Bedeutung nur in ihr.“
- **N2** (P10) „Ein Warten, ein `repeat` oder ein `together` steht als Schritt eines Ablaufs, ein Warten auch als Ausdruck einer Bindung, als Bedingung eines `if` oder `when` oder als Gegenstand eines `match`, die Schritt sind; anderswo meldet der Prüfer `E-ABLAUF-01`.“
- **N3** (W1) „Ein Ablauf ist Zustand seines Kontexts: Er hält seine Stelle, die Zeit seit deren Beginn und seine Namen, und in dem Tick, in dem dieser Zustand beginnt, beginnt er beim ersten Schritt.“
- **N4** (P1) „Jeder andere Schritt ist eine Handlung vom Typ `Unit`: Sie geschieht einmal, in dem Tick, in dem der Ablauf sie erreicht; endet ein Warten, erreicht er in demselben Tick alles bis zum nächsten Warten, und dieses beginnt.“

**Warten**

- **N5** (P2) „Ein Warten dauert mindestens einen Tick.“
- **N6** (P3) „`(wait-for c)` endet in dem ersten Tick nach seinem Beginn, in dem `c` wahr ist; gerechnet wird `c` ab dem Tick, in dem es beginnt.“
- **N7** (K8) „`(wait t)` endet in dem Tick, der dem Zeitpunkt t Sekunden nach seinem Beginn am nächsten liegt, bei Gleichstand in dem früheren.“
- **N8** (K8) „Endet ein Warten, weil seine Zeit abgelaufen ist, beginnt die Zeit des nächsten an diesem Zeitpunkt, höchstens einen Tick vor dem Tick, in dem es beginnt.“
- **N9** (K5, P5) „Mit `:timeout t` endet ein `wait-for` oder ein `stay` mit `:until` auch nach t Sekunden; sein Wert ist `true`, wenn `c` wahr wurde, auch im selben Tick, sonst `false`.“
- **N10** (K5) „Ist `c` vom Typ `(Option T)`, endet das Warten mit dem ersten `(Some x)`; sein Wert ist x, mit `:timeout` `(Some x)` oder `(None)`.“
- **N11** (P4) „Eine Zeit in einem Schritt gilt in jedem Tick, wie sie in ihm gerechnet wird.“

**Werte**

- **N12** (K1) „`(stay k :for t)`, `(stay k :until c)` und `(stay k)` warten wie `(wait t)`, wie `(wait-for c)` und für immer; `k` rechnet in jedem Tick des Wartens und ist in ihm der Wert des Ablaufs.“
- **N13** (K1) „Alle Warten eines Ablaufs geben denselben Typ, `wait`, `wait-for` und `together` den Typ `Unit`; anderes ist derselbe Fehler wie an den Zweigen eines `if`.“
- **N14** (K6) „Zustand in einem Schritt beginnt neu, so oft der Schritt beginnt.“
- **N15** (K2) „Ein Ablauf, dessen Typ nicht `Unit` ist, endet auf jedem Weg mit `(stay k)` oder `(repeat …)` ohne `:times`; sonst meldet der Prüfer `E-ABLAUF-03`.“
- **N16** (K2) „Nach seinem letzten Schritt tut ein Ablauf nichts mehr, bis sein Zustand neu beginnt.“

**Namen**

- **N17** (K3) „Ein Name, den ein `let` mit Schritten im Körper bindet, wird gerechnet, wenn der Ablauf das `let` erreicht, und behält diesen Wert.“
- **N18** (K3) „Hat der Ausdruck einer solchen Bindung Zustand, gibt `check` den Hinweis `W-HINWEIS-24`.“

**Aufbau**

- **N19** (K7) „Ist ein Schritt selbst ein `sequence` vom Typ `Unit` oder ruft er einen Operator auf, dessen Körper eines ist, laufen dessen Schritte an dieser Stelle, und der Ablauf geht weiter, wenn sie enden.“
- **N20** (K7) „Ein Ablauf in einer Handlung, der nicht selbst der Schritt ist, ist `E-ABLAUF-01`.“
- **N21** (W5) „`(repeat s …)` beginnt nach seinem letzten Schritt wieder beim ersten; mit `:times n` läuft es n-mal, mit dem Wert, den `n` beim Beginn hat.“
- **N22** (P7) „Steht auf einem Weg durch ein `repeat` kein Warten, meldet der Prüfer `E-ABLAUF-02`.“
- **N23** (P9) „`(together a b …)` beginnt alle seine Teile in demselben Tick und endet, wenn alle geendet haben.“
- **N24** (P11) „Hat eine Bedingung oder ein Gegenstand, nach dem der Ablauf seinen Weg wählt, in einem Tick keinen Wert, fragt er im nächsten wieder.“
- **N25** (W2) „Die Wirkungen eines Ablaufs in einem Tick folgen der Reihenfolge, in der er die Schritte erreicht; zusammen stehen sie an der Stelle des `sequence`.“

**Swap**

- **N26** (W4) „`:step name` an einem Warten gibt ihm einen Namen, der im Ablauf nur einmal vorkommt; sonst ist es `E-NAME-02`.“
- **N27** (W4) „Ein Swap findet den laufenden Schritt über seinen Namen, sonst über seinen Text, wenn der in beiden Fassungen genau einmal im Ablauf steht, sonst über die Zahl der Schritte davor, wenn alle davor unverändert sind; in jedem Teil eines `together` für sich.“
- **N28** „In einem GPU-Körper ist ein Ablauf `E-ABLAUF-01`.“

## Belege

Die Umschreibung an einem kleinen Ablauf, `(sequence (repeat (stay (Gelb) :for 1.0) (stay (Rot) :for 2.0)))`. Das Modell an `main` nimmt sie an und rechnet 60 Ticks `(Gelb)`, 120 Ticks `(Rot)` und so weiter:

```fuga
(defenum Licht (Gelb) (Rot))
(defrecord Lauf (schritt Int) (seit Duration))
(let [lauf (if (entered?) (Lauf :schritt 0 :seit (seconds 0))
             (let [v (prev lauf (Lauf :schritt 0 :seit (seconds 0)))
                   t (+ v.seit tick-dt)
                   d (if (= v.schritt 0) (seconds 1.0) (seconds 2.0))
                   rest (- t d)]
               (if (< (+ t t tick-dt) (+ d d))
                 (with v :seit t)
                 (Lauf :schritt (- 1 v.schritt)
                       :seit (if (< rest tick-dt) rest tick-dt)))))]
  (if (= lauf.schritt 0) (Gelb) (Rot)))
```

Alle anderen mit „gerechnet“ bezeichneten Ergebnisse stammen aus derselben Umschreibung, die ein Programm in Python schreibt; für die Tasten standen dort Zähler oder ein Drehbuch mit Zeilen `;; @`.

## Was der Bau ändert

Auf Johannes' Wort. Ein Kapitel `87-sequences` mit den Regeln `STEP-01` ff. aus N1 bis N28, die Formen im Prüfer und im Modell, die Stelle eines Schritts im Swap, die Umschreibung als zweite Rechnung in einem Treiber, und ADR-0134. Vorher auf `main` sein muss Pull Request 350 (Swap und Übergänge). `(since-enter)` und `(time-true …)` aus Pull Request 380 kommen in Beispielen vor, der Bau braucht sie nicht. Der Pull Request ist heute Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Karten

Alle acht kommen zusammen, keine hängt an einer anderen. Sagst du bei K1 C, betrifft K6 nur noch Bedingungen und gesendete Werte.
