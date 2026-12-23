# Abläufe: Fragen zum Entscheiden

Paket Abläufe, [Issue #422](https://github.com/fugator/fugator/issues/422). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Ablauf ist „tu das, warte, tu das“: Licht an, 2 Sekunden warten, Tür auf. Heute zählt man dafür Ticks und Schritte selbst.
2. Ich empfehle eine Form, `(sequence …)`. Ihre Schritte stehen untereinander, und zwischen ihnen darf man warten: auf eine Zeit, auf ein Ereignis oder darauf, dass etwas wahr wird.
3. Ein Ablauf darf auch einen Wert haben: `(stay (Intro) :for 20.0)` heißt „bleib 20 Sekunden beim Intro“. Licht und Bild leitet der Rest des Programms daraus ab, mit den Formen, die es gibt.
4. Der Museumsablauf unten braucht rund halb so viele Wörter wie heute, und im Graph ist er ein Streifen von Kästen.
5. Sieben Karten. Gebaut wird erst auf dein Wort.

## Worum es geht

**Auftrag.** Johannes hat am 22.12.2026 um 19:22:22 UTC auf die Karte „Sollen wir diese vier Lücken jetzt angehen?“ mit „Ja, alle vier“ geantwortet. Zu Abläufen sagte die Karte, dass sie nur vorbereitet werden und dass er auf Karten entscheidet, wie sie genau aussehen. Dieses Dokument und die Karten sind die Vorbereitung.

**Woher die Lücke kommt.** Aus dem Bericht über die Lücken vom 22.12.2026 (Projektablage, nicht im Repository) und aus zwei Programmen des Korpus, die Abläufe schreiben, ohne dass jemand gesagt hat, was sie bedeuten: `21-ablauf` und `39-kalibrierung`. `kern.md` 10.3 führt das Thema als offene Gruppe NI, „Form und Schritte von Abläufen (`defprocess` im Korpus)“, und Entscheidung K3 im selben Dokument sagt: „Welche Schritte ein Ablauf kennt (`repeat` in `21`), entscheidet NI.“

**Was entschieden ist** und hier nicht zur Wahl steht:

- Es gibt eine Definitionsform. `korpus/befunde.md`, W3 Regel 1: „Es gibt eine Definitionsform, `defop`. `defprocess` in der Bedeutung der Spezifikation v0.2 (Node mit State) entfällt.“
- Die Stelle, an der ein Ablauf steht, ist Zustand und überlebt einen Swap. Dort E16 Regel 8: „**Die Prozess-Position ist eine Zelle.** Sie ist sicher, wenn alle Schritte vor dem laufenden unverändert sind, oder wenn der laufende Schritt unverändert und sein Inhalt eindeutig ist, oder wenn der Schritt einen Namen trägt (`:step name`). Sonst: Flüchtiges beginnt von vorn, Bestand wird abgelehnt. Durchlaufene Schritte laufen nicht erneut.“ Der vorletzte Satz ist überholt; B1 im selben Dokument: „Die Position eines Prozesses ist fest; "Flüchtiges beginnt von vorn" in E16 Regel 8 entfällt dort.“ Ihr Verlust braucht also eine Bestätigung. `nd-abschluss.md`, N9: „Benannte Schritte eines Ablaufs (`:step`) haben noch keine Schreibweise. E16 Regel 8 gilt als Grundsatz; die Form kommt aus NI.“
- Ein Schritt, der scheitert, hält nichts auf. `ne-abschluss.md` 5.2b: „Scheitert die Aktion eines Schritts in einem Ablauf, bleibt sie aus, und der Ablauf geht weiter, außer seine Bedingung hängt selbst am Fehler (folgt aus Regel 6).“
- Eine abgelaufene Frist ist kein Fehler. `ne-abschluss.md`: „Ein Zeitlimit ist ein Wert (`Option`); `21` schreibt `match` oder `or-else`; die Form des Wartens bleibt NI (N21.4, P6).“ Mehr dazu auf Karte 5.
- In einem Zweig, der nicht läuft, steht die Zeit ([[EVERY-12]], [[EVERY-13]]), und `(reset-when c …)` beginnt allen Zustand neu ([[RESET-02]]).
- Ein Event ist nur in dem Tick da, dem es zugestellt ist ([[PORT-05]], [[SRC-20]]).

**Wie gerechnet ist.** `sequence` kennt das Modell nicht. „Gerechnet“ heißt hier: Ein Wegwerfprogramm schreibt den Ablauf nach den Sätzen unten in `let`, `if`, `prev` und `reset-when` um, und das Modell an `main` rechnet diese Umschreibung. Zur Probe habe ich die Sätze ein zweites Mal gebaut, als Generatoren in Python, und beide an 69 zufälligen Abläufen über je 60 Ticks verglichen: dieselben Wirkungen in derselben Reihenfolge. Die Abläufe darin bestehen aus Handlungen, `wait`, `wait-for`, `stay`, `repeat`, `if` und `:timeout`. „Python“ heißt: nur mit den Generatoren gerechnet, so bei `together` und bei einer `Option`. Alles andere, vor allem Swap, Löcher und die Befunde des Prüfers, ist von Hand aus den Sätzen gerechnet. Ticks zählen ab 0, `main` hat 60 je Sekunde.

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

Der Ablauf sagt nur, in welcher Phase der Raum ist. Das Licht blendet `xfade` in 2 Sekunden, auch beim Abbruch. Gerechnet, mit Start nach 1 s und „Tür ist zu“ nach 3 s, auf ein Bild genau:

| Zeit | Phase | Licht |
| --- | --- | --- |
| 0 s | `Bereit`, `1.0 -> tuer` | 1.0 |
| 1 s, Start | `Schliessen`, `0.0 -> tuer` | 1.0 |
| 3 s, Tür zu | `Dunkel` | fällt in 2 s auf 0 |
| 5 s | `Film` | 0.0 |
| 10 s, Ende | `Bereit`, `1.0 -> tuer` | steigt in 2 s auf 1 |
| Halt bei 7 s statt des Endes | sofort `Bereit`, `1.0 -> tuer` | steigt ab dort in 2 s auf 1 |
| die Tür geht nie zu | `Schliessen` bis 11 s, dann `Bereit`, `1.0 -> tuer` | bleibt 1.0 |

Das Programm hat 72 Wörter. Die Fassung im Bericht, die heute läuft, hat 157; sie führt auch das Aufblenden als eigene Phase.

**Die Schritte:**

| Schritt | was er tut |
| --- | --- |
| eine Handlung, etwa `(send 1.0 -> tuer)` | geschieht einmal und braucht keine Zeit |
| `(wait 2.0)` | wartet 2 Sekunden |
| `(wait-for c)` | wartet, bis `c` wahr ist |
| `(stay k :for 2.0)`, `(stay k :until c)`, `(stay k)` | wartet ebenso, und solange ist `k` der Wert des Ablaufs; ohne Angabe für immer |
| `(repeat …)`, `(repeat :times 3 …)` | wiederholt seine Schritte, für immer oder dreimal |
| `(together a b)` | lässt `a` und `b` zugleich laufen und geht weiter, wenn beide fertig sind |
| `let`, `do`, `if`, `when`, `match` | wie sonst, und in ihnen dürfen Schritte stehen |

`wait`, `wait-for` und `stay` heißen unten zusammen Warteschritte.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, gezeigt an einem Programm eines Szenarios oder des Korpus (ADR-0079 Satz 1).

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Wie sagt ein Ablauf, was gerade gilt? | SZ-07, die Akte des Abends | A und B: das Saallicht folgt dem Akt. C: `E-TYP-09` | keiner |
| 2 | Was geschieht am Ende? | `21-ablauf`, das Intro | A: Der Titel erscheint einmal. B: immer wieder | keiner |
| 3 | Hält ein Name im Ablauf seinen Wert? | `39-kalibrierung`; Farbe vom Regler | A: Wand und Boden gleich. B: verschieden | [[LET-06]]; Befund N21.2 |
| 4 | Wie bricht man ab? | SZ-07, Stop | A: `reset-when`, zurück an den Anfang. B: eine Form mehr, und es geht dahinter weiter | keiner; Befund N21.6 |
| 5 | Was geschieht, wenn die Zeit abläuft? | `21-ablauf` Zeile 28, „kein Schlag, weiter ohne“ | A: `if`. B: `:else`. C: `match` | `ne-abschluss.md`: „Ein Zeitlimit ist ein Wert (`Option`)“ |
| 6 | Beginnt ein Schritt jedes Mal neu? | `21-ablauf`, dreimal blitzen | A: drei Blitze. B: einer, dann fast nichts | [[PREV-03]], [[FADE-24]] |
| 7 | Darf ein Ablauf Schritt eines anderen sein? | `21-ablauf`, `(fade title :to 1.0 :in 2.0)` | A: Man schreibt sich `fade` selbst. B: `E-ABLAUF-01`. C: Es läuft nebenher | keiner |

Ohne Karte bleiben die Wurzeln und Konflikte R1 bis R7, die kleinen Fragen P1 bis P14 und die Folgerungen Z1 bis Z10. Der Merge des Pull Requests beantwortet sie, und die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An zweien zweifle ich, ob man sie nicht doch spürt: P1 (Takt) und P11 (Loch). Kein Szenario und kein Programm des Korpus trennt dort die Antworten. Willst du eine Karte, sag es.

## Wurzeln und Konflikte

**R1. `sequence` wird eine Kernform, die achtzehnte.** Ein Ablauf lässt sich in vorhandene Formen umschreiben; so habe ich gerechnet. Für die Werte im laufenden Programm reicht das. An zwei Stellen reicht es nicht:

- *Swap.* In der Umschreibung ist die Stelle eine Zahl. Ein Ablauf steht bei `(stay (Gelb) :for 1.0)`, dem zweiten Schritt, und du fügst ganz vorn einen Schritt ein. Gerechnet springt die Umschreibung zurück auf Grün, weil Schritt 2 jetzt Grün heißt. E16 Regel 8 verlangt, dass er bei Gelb bleibt.
- *Doppelter Text.* Was hinter einem `if` mit Schritten kommt, stünde in beiden Zweigen, und jeder Zustand darin wäre zweimal da.

`kern.md` 1.1 zählt siebzehn Kernformen, und [[LET-10]] schützt „den Namen einer der siebzehn Kernformen“ vor eigenen Bindungen. ADR-0134 nimmt `sequence` in die Liste auf; ein Programm darf den Namen dann nicht binden (`E-NAME-04`). Die Umschreibung bleibt für den Bau nützlich, als zweite Rechnung, die mit der ersten übereinstimmen muss.

**R2. `wait`, `wait-for`, `stay`, `repeat` und `together` sind keine Kernformen (S2).** Entscheidung K3 in `kern.md` hat `repeat` als Form gestrichen und die Schritte an NI gegeben. Sie bedeuten nur in einem Ablauf etwas. Wer einen eigenen Operator `wait` hat, behält ihn.

**R3. Wirkungen folgen der Reihenfolge, in der der Ablauf an ihnen ankommt (S32).** [[EFFECT-14]] sagt: „Die Wirkungen eines Ticks folgen ihrer Stelle im Text des umgeschriebenen Programms, gleich in welcher Reihenfolge gerechnet wird.“ Als eigene Form hat ein Ablauf keinen umgeschriebenen Text, und sein eigener hat die falsche Folge: In `(repeat (send 1.0 -> licht) (wait 0.1) (send 0.0 -> licht))` gehen nach dem Warten beide `send` im selben Tick hinaus, erst 0.0 vom Ende, dann 1.0 vom neuen Anfang. Nach dem Text bliebe die Lampe aus. ADR-0134 ergänzt [[EFFECT-14]] um diesen Fall. Eine Karte gibt es nicht, weil die andere Antwort jedes Blinken zerstört.

**R4. Eine Handlung geschieht einmal (S6).** [[EFFECT-09]] sagt: „Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, auch wenn sich ihr Wert nicht geändert hat“. Das bleibt wahr: Der Kontext einer Handlung ist ihr Schritt, und der läuft nur in dem Tick, in dem der Ablauf ankommt. [[LET-12]] und [[IF-01]] gelten ebenso, weil ein Warteschritt als Ausdruck den Typ `Unit` hat (S14).

**R5. Ein Ablauf hat keinen Namen in der Show.** Zwei entschiedene Texte rechnen damit, dass er einen hat: `kern.md` 1.3 zählt „die Ausgänge von Deklarationen (Quellen und Geräte, Abläufe, `Stored`, Inhalte, die Venue; K22)“ zu dem, was in der Show einen Namen hat, und nach N11 in `nd-abschluss.md` startet `:start` an einem Cue Abläufe. Beides stammt von `(defprocess intro [] :priority 200 …)`. Hier ist ein Ablauf ein Ausdruck: Er steht, wo ein Wert oder eine Wirkung stehen darf, und wer ihm einen Namen geben will, schreibt `(defop intro [] -> Unit (sequence …))`. Ein Cue startet ihn über einen `Trigger`, auf den er wartet: `(wait-for (fired? intro))`. Ob `:start` an einem Cue so einen Trigger auslöst, entscheidet das Paket der Cues (Gruppe NK). Wer gewinnt, wenn zwei auf denselben Fader schreiben (Befund N21.3), ist ebenso eine Frage an die Controls.

**R6. Wie ein Swap den laufenden Schritt findet (S33 bis S35).** E16 Regel 8 nennt drei Wege: Name, Text, unveränderte Schritte davor. S34 macht daraus eine Zuordnung in dieser Reihenfolge, in der jeder Schritt höchstens ein Gegenstück hat. Fügst du direkt vor dem laufenden Schritt einen neuen ein, läuft der alte weiter, denn sein Text ist unverändert; der neue kommt in der nächsten Runde. Das folgt aus dem entschiedenen Satz, deshalb keine Karte. Neu ist, was E16 offenlässt: Löschst du den laufenden Schritt, ist die Stelle verloren. Das braucht eine Bestätigung ([[SWAP-12]], [[SWAP-14]]), und mit ihr beginnt der Ablauf von vorn.

**R7. Abweichungen durch Karten.** Drei Empfehlungen weichen von entschiedenem Text oder von einer Gewohnheit ab, die er stiftet: Karte 3 A (ein Name hält), Karte 5 A (`Bool` statt `Option`) und Karte 6 A (kein Einfrieren). Es steht jeweils auf der Karte.

## Karte 1. Wie sagt ein Ablauf, was gerade gilt?

Der Theaterabend aus SZ-07: Auf Go beginnt das Intro. Nach 20 Sekunden, oder wenn die Inspizienz vorher Go gibt, kommt der Akt Malen, auf das nächste Go das Finale, und es endet mit der Musik. Das Saallicht hängt davon ab, welcher Akt läuft.

**A, empfohlen: `stay`, eine Zeile je Akt.**

```fuga
(sequence
  (repeat
    (stay (Standby) :until go)
    (stay (Intro) :for 20.0 :until go)
    (stay (Malen) :until go)
    (stay (Finale) :until fertig)))
```

**B: erst sagen, was gilt, dann warten.**

```fuga
(sequence
  (repeat
    (set (Standby)) (wait-for go)
    (set (Intro)) (wait 20.0 :until go)
    (set (Malen)) (wait-for go)
    (set (Finale)) (wait-for fertig)))
```

**C: Ein Ablauf tut nur etwas.** Er hat keinen Wert und sendet den Akt an einen Port.

```fuga
(sequence
  (repeat
    (send (Standby) -> akt) (wait-for go)
    (send (Intro) -> akt) (wait 20.0 :until go)
    (send (Malen) -> akt) (wait-for go)
    (send (Finale) -> akt) (wait-for fertig)))
```

| | A | B | C |
| --- | --- | --- | --- |
| Go bei 1 s und 30 s, Musik zu Ende bei 40 s | Intro ab 1 s, Malen ab 21 s, Finale ab 30 s, Standby ab 40 s (gerechnet) | ebenso | ebenso, am Port |
| Go schon bei 5 s | Malen ab 5 s (gerechnet) | ebenso | ebenso |
| `(let [akt (sequence …)] (match akt …))` für das Saallicht, in derselben Island wie in SZ-07 | geht | geht | `E-TYP-09`: Der Ablauf gibt `()`; das Licht muss in eine andere Island und liest den Akt einen Tick später |
| `:until` oder das Warten vergessen | `(stay (Malen))` bleibt für immer stehen; es gibt den Hinweis `W-HINWEIS-25`, weil dahinter noch Schritte kommen | `(set (Malen)) (set (Finale))`: Malen erscheint nie; einen Hinweis könnte es auch hier geben | wie B, ohne Hinweis |
| der Akt soll über mehrere Schritte gelten | der Wert steht an jedem Warteschritt noch einmal | er steht einmal | er steht einmal |

**Sätze unter A:** S15 bis S17. Unter B treten an ihre Stelle „`(set k)` macht `k` zum Wert des Ablaufs, bis das nächste `set` kommt“ und „Vor dem ersten Warten eines Ablaufs mit Werten steht ein `set`“. Unter C fallen sie weg, und `stay` gibt es nur mit einer Wirkung darin.

**Warum A.** Was gilt und wie lange, steht beieinander, im Text und im Kasten des Graphs. **Gegenposition.** Unter A darf in einem Ablauf mit Werten kein bloßes `wait` stehen, kein `together` und kein Aufruf wie `(blinken 0.2)`, weil dann niemand sagt, welcher Wert gilt. Unter B geht das alles. C hält die Sprache kleiner.

## Karte 2. Was geschieht am Ende eines Ablaufs?

Das Intro aus `21-ablauf`, gekürzt: Der Titel erscheint, bleibt drei Sekunden und verschwindet.

```fuga
(sequence
  (send 1.0 -> titel)
  (wait 3.0)
  (send 0.0 -> titel)
  (wait 2.0))
```

| | A, empfohlen: Er ist fertig und steht still | B: Er beginnt von selbst von vorn |
| --- | --- | --- |
| der Titel | an bei 0 s, aus bei 3 s, danach nichts mehr | an bei 0, 5, 10 s und so weiter |
| der Abend aus SZ-07 ohne `repeat` | `E-ABLAUF-03`: Welcher Akt nach dem Finale gilt, muss dastehen, mit `(stay (Standby))` oder `(repeat …)` | nach dem Finale wieder Standby |
| was man für das andere schreibt | `(repeat …)` um die Schritte | `(stay (nothing))` als letzten Schritt |

**Sätze unter A:** S19 und S20. Unter B: „Nach seinem letzten Schritt beginnt ein Ablauf im selben Tick wieder beim ersten“, und `(repeat …)` ohne `:times` fällt weg.

**Warum A.** Es geschieht, was dasteht, und ein Intro läuft einmal. **Gegenposition.** Der Abend, das Museum und eine Ampel wiederholen sich, und B spart dort eine Klammer. Vergisst man unter A das `repeat` in einem Ablauf ohne Werte, merkt man es erst beim zweiten Druck auf den Knopf. Vergisst man unter B das Anhalten, läuft das Intro mitten in der Show noch einmal.

## Karte 3. Hält ein Name im Ablauf seinen Wert?

`39-kalibrierung` nimmt Bilder auf, rechnet daraus eine Verzerrung und legt sie ab, alles über viele Ticks. Dafür müssen Namen über das Warten hinweg gelten. Dieselbe Frage an einem kürzeren Ablauf: Auf Knopfdruck bekommt erst die Wand die Farbe vom Regler, eine Sekunde später der Boden. Dazwischen bewegt jemand den Regler von 0.2 auf 0.9.

```fuga
(sequence
  (let [f (control farbe)]
    (send f -> wand)
    (wait 1.0)
    (send f -> boden)))
```

| | A, empfohlen: Er merkt sich, was bei der Ankunft galt | B: Er gilt immer jetzt |
| --- | --- | --- |
| Wand | 0.2 | 0.2 |
| Boden | 0.2 (gerechnet) | 0.9 |
| `(let [warp (wait-for (first (port rechner warp)))] (wait 1.0) (send warp -> datei))`, wie in 39 | die Antwort des Wartens hält | sie muss auch hier halten, denn das Event ist nach einem Tick weg; es gäbe also zwei Arten von Namen |
| was man für das andere schreibt | `(control farbe)` statt `f`, oder das `let` außen um den Ablauf | ein eigenes Gedächtnis mit `prev` |

**Sätze unter A:** S22 und S23. Unter B: „Ein Name in einem Ablauf wird in jedem Tick gerechnet, außer sein Ausdruck ist ein Warteschritt; dann behält er dessen Antwort“, und S23 entfällt.

**Warum A.** Das `let` ist ein Schritt wie die anderen und geschieht einmal. **Gegenposition.** Überall sonst in Fuga ist ein Name lebendig, und A macht im Ablauf eine Ausnahme. Die Falle: `(let [h (smooth pegel 0.1)] (stay (balken h) :for 5.0))` zeigt unter A fünf Sekunden lang denselben Balken. Dafür gibt es den Hinweis `W-HINWEIS-24`. Richtig steht das `let` dort im `stay`; was darin steht, ist lebendig.

## Karte 4. Wie bricht man einen Ablauf ab?

In SZ-07 bringt Stop den Abend aus jedem Akt zurück auf Standby.

**A, empfohlen: mit `reset-when`, das es gibt.** Der Ablauf steht danach wieder an seinem Anfang:

```fuga
(reset-when stop
  (sequence
    (repeat
      (stay (Standby) :until go)
      (stay (Intro) :for 20.0 :until go)
      (stay (Malen) :until go)
      (stay (Finale) :until fertig))))
```

**B: ein eigener Schritt `until`.** Er bricht ab, was in ihm steht, und danach geht es dahinter weiter:

```fuga
(sequence
  (repeat
    (stay (Standby) :until go)
    (until stop
      (stay (Intro) :for 20.0 :until go)
      (stay (Malen) :until go)
      (stay (Finale) :until fertig))))
```

| | A | B |
| --- | --- | --- |
| Stop bei 25 s | sofort Standby (gerechnet) | ebenso |
| nach dem Abbruch aufräumen, etwa im Museum die Tür öffnen | Die Grundstellung steht am Anfang: `(send 1.0 -> tuer)` als erster Schritt. Sie geht auch beim Start des Programms hinaus | Sie steht hinter dem `until` und geht nur nach einer Vorstellung hinaus |
| nur den Film überspringen, dann weiter | ein Schritt: `(stay (Film) :for 60.0 :until weiter)`. Über mehrere Schritte geht es nicht | `until` um diese Schritte |

**Satz unter A:** keiner, es folgt aus [[RESET-02]] und S4. Unter B kommt dazu: „`(until c s …)` beendet seine Schritte in dem Tick, in dem `c` wahr ist, frühestens im Tick nach ihrem Beginn, und der Ablauf geht dahinter weiter.“

**Warum A.** Es braucht keine neue Form, und die Grundstellung stimmt auch nach einem Neustart. **Gegenposition.** B kann einen Teil abbrechen und den Rest behalten. Es lässt sich später dazunehmen, ohne dass ein Programm sich ändert.

Unter beiden Antworten bleibt nach dem Abbruch stehen, was zuletzt gesendet oder ausgegeben wurde (Befund N21.7): Der Ablauf nimmt nichts von selbst zurück.

## Karte 5. Was geschieht, wenn die Zeit abläuft?

`21-ablauf` wartet auf den nächsten Schlag der Musik, höchstens fünf Sekunden. Kommt keiner, gibt es eine Warnung, und es geht trotzdem weiter:

> `(try (wait-for (port ohr beat) :timeout 5.0)`
> `  :else (emit (Warn "kein Schlag, weiter ohne")))`

Unten steht `schlag` für das Warten auf den Schlag.

| | A, empfohlen: Das Warten antwortet mit ja oder nein | B: Die Frist hat eigene Schritte | C: Die Antwort ist immer eine `Option` |
| --- | --- | --- | --- |
| kein Schlag: warnen und weiter | `(if (wait-for schlag :timeout 5.0) (nothing) (emit (Warn "…")))` | `(wait-for schlag :timeout 5.0 :else (emit (Warn "…")))` | `(match (wait-for schlag :timeout 5.0) ((Some _) (nothing)) ((None) (emit (Warn "…"))))` |
| was geschieht | nach 5 s die Warnung und im selben Tick der nächste Schritt (gerechnet) | ebenso | ebenso |
| die Tür im Museum klemmt: kein Film, sondern eine Meldung | `(if (wait-for zu :timeout 10.0) film meldung)` | geht nicht direkt: Nach der Meldung läuft der Film | `match` mit zwei Fällen |
| Frist gesetzt, Antwort vergessen | `E-TYP-08`, weil der `Bool` übrig bleibt ([[LET-12]]) | es geht nach der Frist still weiter | `E-TYP-08` |
| warten auf etwas mit Inhalt | `(Some x)` oder `(None)`, also `match` oder `or-else` | der Inhalt, und unter `:else` keiner | ebenso wie A |

**Sätze unter A:** S13 und S14. Unter C ist der Typ in S14 `(Option Unit)`. Unter B: „`:else` steht hinter `:timeout` und nennt die Schritte, die laufen, wenn die Zeit abläuft.“

**Warum A.** Man kann beide Fälle getrennt weiterführen, und wer eine Frist setzt, muss sagen, was dann ist. **Gegenposition.** Für „warnen und trotzdem weiter“ ist B kürzer, denn A braucht einen leeren Zweig. A weicht außerdem von der `Option` im entschiedenen Satz ab; dessen Sinn bleibt, die Frist ist ein Wert und kein Fehler. Wem der Ausgang egal ist, der schreibt unter A keine Frist, sondern `(stay k :for 60.0 :until c)`: bis zum ersten von beiden, ohne Antwort.

## Karte 6. Beginnt ein Schritt jedes Mal neu?

`21-ablauf` blitzt dreimal, und jeder Blitz klingt aus. Der Ausklang hat ein Gedächtnis: Jedes Bild ist etwas dunkler als das davor.

```fuga
(defop ausklang [] -> Float
  (let [h (* 0.8 (prev h 1.25))] h))
(sequence
  (repeat
    (stay (ausklang) :for 0.2)
    (stay 0.0 :for 0.2)))
```

| | A, empfohlen: Jeder Schritt beginnt neu | B: Er macht weiter, wo er stand |
| --- | --- | --- |
| erster Blitz | 1.0, 0.8, 0.64, … (gerechnet) | ebenso |
| zweiter Blitz | 1.0, 0.8, 0.64, … (gerechnet) | 0.07, 0.05, 0.04, … (gerechnet) |
| dritter Blitz | 1.0, 0.8, 0.64, … (gerechnet) | 0.005, fast schwarz (gerechnet) |
| ein Film in einem Schritt, zweiter Besucher | beginnt bei Bild 0 (gerechnet) | beginnt bei Bild 300, wo der erste ging (gerechnet) |
| was man für das andere schreibt | den Ablauf nur die Phase geben lassen und den Film außen in ein `match` stellen | `(stay (reset-when (entered?) (film)) :for 5.0)` |

**Satz unter A:** S18. Unter B: „Zustand in einem Schritt friert ein, wenn der Schritt endet, und läuft weiter, wenn er wieder beginnt.“

**Warum A.** Ein Schritt hat einen Anfang und ein Ende, wie ein Element, das verschwindet und wiederkommt ([[PREV-03]]: „ein Element-Körper, solange der Schlüssel vorkommt“). **Gegenposition.** Ein Zweig von `if` und `match` macht weiter, wo er stand, und `xfade` ebenso ([[FADE-24]]: „`:inactive :freeze` (Standard) oder `:reset`“). Das gilt auch unter A für alles, was außerhalb des Ablaufs aus der Phase gerechnet wird. Es kommt also darauf an, ob der Film im Schritt steht oder im `match` daneben.

## Karte 7. Darf ein Ablauf Schritt eines anderen sein?

`21-ablauf` schreibt `(fade title :to 1.0 :in 2.0)` als Schritt, und der nächste beginnt, wenn die Blende fertig ist. Kann man sich so einen Schritt selbst schreiben? Am Blinken gezeigt:

```fuga
(defop blinken [(t Float)] -> Unit
  (sequence
    (send 1.0 -> licht) (wait t)
    (send 0.0 -> licht) (wait t)))
(sequence
  (repeat :times 3 (blinken 0.2))
  (send 1.0 -> tuer))
```

| | A, empfohlen: Ja, und der äußere wartet, bis er fertig ist | B: Nein, Schritte stehen im Ablauf selbst | C: Ja, aber er läuft nebenher |
| --- | --- | --- | --- |
| was geschieht | Licht an bei 0, 0.4 und 0.8 s, Tür bei 1.2 s (gerechnet) | `E-ABLAUF-01` am Aufruf; man schreibt die vier Schritte hin | `E-ABLAUF-02`: Der Aufruf braucht keine Zeit, also wartet in dem `repeat` niemand |
| `(sequence (blinken 0.2) (send 1.0 -> tuer))` | Tür bei 0.4 s | `E-ABLAUF-01` | Tür bei 0 s, das Licht blinkt daneben |

**Sätze unter A:** S27 bis S29. Unter B bleibt davon nur `E-ABLAUF-01`. Unter C: „Der Aufruf eines Operators mit einem Ablauf startet ihn und braucht keine Zeit.“

A gilt nur für Abläufe ohne Wert: Einer mit Werten endet nie (S20), also käme nichts mehr dahinter. `licht` und `tuer` sind hier Geräte, denn an einen Port von `main` darf ein Operator nicht senden ([[EFFECT-07]]).

**Warum A.** `(blinken 0.2)` liest sich wie seine Schritte, und `fade` wird ein gewöhnlicher Operator. Was C kann, gibt es auch so: Zwei `sequence` nebeneinander laufen nebenher, und `(together …)` wartet auf beide. **Gegenposition.** Unter A sieht man einem Aufruf nicht an, ob er Zeit braucht. Im Graph steht es am Kasten.

## Kleine Fragen ohne Karte

- **P1 Im Takt der Zeit (S9, S10).** Ein Ablauf zählt seine Zeiten ab dem Zeitpunkt, an dem die vorige abgelaufen ist, nicht ab dem Bild, in dem er es merkt. `(repeat (send 1.0 -> blitz) (wait 0.125))` blitzt gerechnet in den Ticks 0, 7, 15, 22, 30, 37, das sind 480 Blitze je Minute. Zählte jedes Warten ab seinem Bild, wären es 450, und nach einer Minute Musik fehlten vier Sekunden. Ich zweifle, ob das eine Karte braucht: In SZ-01 sind es 120 Schläge je Minute, genau 30 Bilder, und dort klingt beides gleich. Céu, eine Sprache für Abläufe in Geräten, rechnet wie hier: „the residual `dt` from the preceding timer is reduced from the timer in sequence“ ([Handbuch 0.30](https://ceu-lang.github.io/ceu/out/manual/v0.30/statements)). Nach einem langen Aussetzer hilft auch das nicht, weil `tick-dt` auf 100 ms begrenzt ist ([[ISLAND-28]]); wer auf Musik hören will, wartet auf ihren Schlag.
- **P2 Das nächste Bild, nicht das nächste danach (S9).** `(wait 0.2)` sind zwölf Bilder. 0.2 ist als `Float` ein wenig größer; ohne das halbe Bild in S9 würden es dreizehn.
- **P3 Im selben Tick (S7).** Endet ein Warteschritt, geschehen die Handlungen dahinter im selben Tick, und der nächste Warteschritt beginnt.
- **P4 Mindestens ein Tick (S8, S12).** Sonst ginge ein einziger Druck durch zwei `(wait-for (fired? knopf))` hintereinander, und ein `repeat` könnte in einem Tick endlos laufen. `(wait 0.0)` heißt „einen Tick warten“.
- **P5 Eine Dauer darf sich ändern (S11).** `(wait (control dauer))` liest den Regler in jedem Tick. Zieht man ihn unter die Zeit, die schon vergangen ist, endet das Warten. Kein Programm des Korpus wartet auf einen Regler.
- **P6 Ein Weg wird einmal gewählt (S5).** `(if (> (control x) 0.5) (stay (A) :for 5.0) (stay (B) :for 5.0))` fragt den Regler, wenn der Ablauf ankommt. Fiele er danach mitten ins andere `stay`, stünde er in einem Schritt, an dem er nie angekommen ist.
- **P7 Zeiten sind `Float` in Sekunden**, wie bei `(xfade … :time 2.0)`. Eine `Duration` `d` schreibt man als `(wait (seconds d))`.
- **P8 Ein `repeat` ohne Warteschritt ist ein Fehler (S25),** `E-ABLAUF-02`, auch mit `:times`. Mehrmals in einem Tick tut man etwas mit `for-each`.
- **P9 `together` (S26)** hat keinen Wert; für zwei Werte zugleich schreibt man zwei Abläufe. Kommen zwei Teile im selben Tick an einer Handlung an, gilt die Folge im Text.
- **P10 Ein Weg ohne Wert (S30).** Fehlt einer Bedingung, die über den Weg entscheidet, der Wert, etwa weil ein Sensor noch nichts gemeldet hat, wartet der Ablauf dort.
- **P11 Ein Loch (S31).** Steht in einem Schritt ein `_`, wartet der Ablauf davor, bis du es füllst. Eine Handlung, die aus einem anderen Grund scheitert, bleibt aus, und er geht weiter. `ne-abschluss.md` gibt die Frage an NI: „was ein Ablauf tut, dessen Schritt auf eine Baustelle trifft (warten liegt näher als weitergehen)“. So kann man die nächsten Schritte schreiben, während er läuft.
- **P12 Auf einen Port warten.** `(wait-for (first (port ohr beat)))` wartet auf das erste Event und gibt seinen Inhalt; `first` gibt eine `Option` (S12). Auf einen Trigger wartet man mit `(fired? t)`.
- **P13 Nicht auf der GPU (S36).** Ein Ablauf je Pixel hieße Zustand und Zeit je Pixel; `Duration` liegt nicht auf der GPU.
- **P14 Die Namen.** `sequence` und nicht `process`, weil das an den Process aus VL erinnert (W3 in `korpus/befunde.md`). `stay`, weil `hold` in `hold-when` schon „Wert halten“ heißt. `together` statt `parallel`, weil es das Warten auf beide mitsagt. `(repeat :times 3 …)` statt `(repeat 3 …)` aus `21`, damit die Zahl nicht wie ein Schritt aussieht. `Seq` ist eine Sammlung und steht nur in Typen.

## Folgerungen ohne eigenen Satz

- **Z1 Ein zweiter Druck, während der Ablauf läuft, geht verloren.** Ein Event lebt einen Tick, und niemand wartet darauf. So hält es auch QLab: „QLab-Cues ignorieren standardmäßig weitere Startbefehle, solange sie laufen.“ (`research-showcontrol.md` A5) Wer ihn behalten will, merkt ihn sich außerhalb: `gemerkt (or (fired? knopf) (and (prev gemerkt false) (not fertig)))`.
- **Z2 Ein Ablauf in einem Zweig macht Pause.** `(if (= szene (Museum)) (sequence …) …)`: Verlässt man die Szene, steht er samt seiner Zeit; kommt man zurück, geht es an derselben Stelle weiter. Gerechnet: Licht an, 2 s warten, Licht aus; nach 1 s verlässt man die Szene für 4 s, und das Licht geht bei 6 s aus. Wer von vorn beginnen will, schreibt `(reset-when (entered?) (sequence …))`.
- **Z3 Je Element ein Ablauf.** In einem `for-each` mit `:key` hat jedes Element seinen eigenen und verliert ihn, wenn es verschwindet.
- **Z4 Neustart.** Mit `:resume true` geht es am selben Schritt mit derselben Restzeit weiter ([[STORE-23]]), ohne beginnt der Ablauf von vorn ([[STORE-21]]).
- **Z5 Aus dem Journal** läuft er gleich noch einmal: Er rechnet nur mit `tick-dt` und mit dem, was der Tick liest. In `:exact` ist er erlaubt.
- **Z6 Eine geänderte Dauer beim Swap** ist eine Wertänderung ([[SWAP-02]]). Gerechnet: Aus 1 s Gelb werden während Gelb 3 s, und Gelb dauert 3 s ab seinem Beginn.
- **Z7 Wo kein Zustand sein darf**, ist auch kein Ablauf: im `fn` `E-REIN-01`, im Startwert `E-REIN-05`, in einer Methode `E-FREI-01`, in einem Operator, der sich selbst aufruft, `E-REKURSION-01`.
- **Z8 In einem `every-when`** rechnet der Ablauf nur, wenn der Körper läuft, mit der Summe der Zeit. Auf Events kann er dort nicht warten; das ist `E-TAKT-01` wie jedes Lesen von Events dort.
- **Z9 `(stay (send x -> y) :for 2.0)`** sendet zwei Sekunden lang in jedem Tick, weil sein Körper so lange läuft ([[EFFECT-09]]).
- **Z10 Ein Zustandsautomat bleibt ein `match` auf einem Enum.** Von SZ-07 wird nur die Folge der Akte ein Ablauf. Pause, Notfall und Putzlicht, die von überall kommen und dorthin zurückkehren, stehen besser weiter im Automaten.

## Beispiele zu den Sätzen

`n` zählt die Ticks ab 0. „3: 2“ heißt: In Tick 3 geht 2 an `p`. Bei Abläufen mit Werten stehen die Werte.

| Satz | Programm | Ergebnis | |
| --- | --- | --- | --- |
| S1 | `(sequence)` | `E-FORM-03` | Hand |
| S1 | `(let [sequence 1] sequence)` | `E-NAME-04` | Hand |
| S2 | `(defop wait [(x Int)] -> Int x)` und `(wait 3)` | 3 | Hand |
| S3 | `(+ 1 (wait 1.0))`, auch in einem Ablauf | `E-ABLAUF-01` | Hand |
| S4, S6 | `(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))` | 0: 1; 3: 2 | gerechnet |
| S5 | `(sequence (if (< n 1) (do (wait 0.05) (send 1 -> p)) (do (send 2 -> p) (wait 0.05))))` | 3: 1, obwohl `n` dann 3 ist | gerechnet |
| S7 | `(sequence (wait 0.05) (send 1 -> p) (send 2 -> p) (wait 0.05) (send 3 -> p))` | 3: 1 und 2; 6: 3 | gerechnet |
| S8 | `(sequence (wait 0.0) (send 1 -> p) (wait 0.0) (send 2 -> p))` | 1: 1; 2: 2 | gerechnet |
| S9 | `(sequence (repeat (send 1 -> p) (wait 0.2)))` | 1 in 0, 12, 24, 36 | gerechnet |
| S10 | dasselbe mit `(wait 0.125)` | 1 in 0, 7, 15, 22, 30, 37 | gerechnet |
| S10 | `(sequence (repeat (send 1 -> p) (together (wait 0.125) (wait 0.05))))` | 1 in 0, 7, 15, 22, 30, 37 | Python |
| S11 | `(sequence (wait (if (< n 3) 1.0 0.0)) (send 1 -> p))` | 3: 1 | gerechnet |
| S12 | `(sequence (wait-for (= n 3)) (send 1 -> p))` | 3: 1 | gerechnet |
| S12 | dasselbe mit `(= n 0)` | nie | gerechnet |
| S12, S14 | `(sequence (let [x (wait-for (if (= n 3) (Some 7) (None)))] (send x -> p)))` | 3: 7 | Python |
| S13, S14 | `(sequence (if (wait-for (= n 6) :timeout 0.1) (send 1 -> p) (send 0 -> p)))` | 6: 1 | gerechnet |
| S13, S14 | dasselbe mit `(= n 9)` | 6: 0 | gerechnet |
| S14 | `(sequence (wait-for (= n 6) :timeout 0.1) (send 1 -> p))` | `E-TYP-08` | Hand |
| S15, S16 | `(sequence (stay 1 :for 0.05) (stay 2))` | 1, 1, 1, 2, 2, … | gerechnet |
| S15 | `(sequence (stay 1 :for 0.2 :until (= n 4)) (stay 2))` | 1, 1, 1, 1, 2, … | gerechnet |
| S17 | `(sequence (stay 1 :for 0.05) (wait 0.05) (stay 2))` | `E-TYP-09`, wie `(if true 1 (nothing))` | Hand |
| S18 | `ausklang` auf Karte 6 | jeder Blitz beginnt bei 1.0 | gerechnet |
| S19 | `(sequence (wait 0.05) (send 1 -> p))` | 3: 1, danach nichts | gerechnet |
| S20 | `(sequence (stay 1 :for 0.05) (stay 2 :for 0.05))` | `E-ABLAUF-03` | Hand |
| S21 | `(sequence (stay 1) (stay 2))` | 1, 1, 1, … und `W-HINWEIS-25` | Hand |
| S22 | die Farbe auf Karte 3 | Boden 0.2 | gerechnet |
| S22 | `(sequence (let [a (wait-for (= n 3) :timeout 1.0) b n] (send b -> p)))` | 3: 3, denn an `b` kommt er erst nach dem Warten an | Hand |
| S23 | `(sequence (let [h (ausklang)] (stay h :for 0.05) (stay 0.0)))` | 1.0, 1.0, 1.0, 0.0, … und `W-HINWEIS-24` | Hand |
| S24 | `(sequence (repeat :times 2 (send 1 -> p) (wait 0.05)) (send 2 -> p))` | 0: 1; 3: 1; 6: 2 | gerechnet |
| S25 | `(sequence (repeat (send 1 -> p)))` | `E-ABLAUF-02` | Hand |
| S25 | `(sequence (repeat (repeat :times k (wait 1.0))))` mit gerechnetem `k` | `E-ABLAUF-02` | Hand |
| S26 | `(sequence (together (do (send 1 -> a) (wait 0.1) (send 2 -> a)) (do (send 1 -> b) (wait 0.2) (send 2 -> b))) (send 1 -> c))` | 0: `1 -> a`, `1 -> b`; 6: `2 -> a`; 12: `2 -> b`, `1 -> c` | Python |
| S27, S28 | `blinken` auf Karte 7 | Licht an in 0, 24, 48, Tür in 72 | gerechnet |
| S28 | `(sequence (reset-when stop (blinken 0.2)) (send 1 -> p))`, `stop` in Tick 6 | Licht an in 0 und 6, `p` in 30 | Hand |
| S29 | `(sequence (send (sequence (stay 1)) -> p))` | `E-ABLAUF-01` | Hand |
| S30 | `(sequence (if (< (if (= n 0) _ 1) 2) (do (wait 0.05) (send 1 -> p)) (nothing)))` | 4: 1; in Tick 0 steht er vor dem `if` | Hand |
| S31 | `(sequence (send (if (< n 3) _ 5) -> p) (send 6 -> p))` | 3: 5 und 6 | Hand |
| S31 | dasselbe mit `(raise "x")` aus Pull Request 407 statt `_` | 0: 6 | Hand |
| S32 | `(sequence (repeat (send 1.0 -> licht) (wait 0.1) (send 0.0 -> licht)))` | 0: 1.0; 6: 0.0, dann 1.0; 12: ebenso | gerechnet |
| S33 | `(sequence (stay 1 :for 1.0 :step a) (stay 2 :for 1.0 :step a) (stay 3))` | `E-NAME-02` | Hand |
| S34 | läuft: `(stay (Gelb) :for 1.0)` nach `(stay (Gruen) :for 1.0)`; neu: ganz vorn oder dazwischen ein Schritt mehr | bleibt bei Gelb, mit seiner Restzeit | Hand |
| S34 | dasselbe, neu: Gelb gelöscht, dahinter steht `(stay (Rot) :for 2.0)` wie vorher | Stelle verloren, der Swap braucht eine Bestätigung | Hand |
| S34 | dasselbe, neu: aus Gelb wird `(stay (Blau) :for 1.0)` | läuft als Blau weiter, mit der Restzeit | Hand |
| S35 | läuft: `(wait 1.0)`; neu: `(let [f (control farbe)] (wait 1.0) (send f -> p))` | `f` ist die Farbe im ersten Tick nach dem Swap | Hand |
| S36 | ein Ablauf im Delegate von `generate` | `E-ABLAUF-01` | Hand |

## Zusagen

- [[ZS-10]] und [[ZS-29]] halten: Der Zustand eines Ablaufs ist seine Stelle, eine Zeit und seine Namen, und er rechnet nur mit `tick-dt` und dem, was der Tick liest.
- [[ZS-20]] bis [[ZS-24]]: Unter `(every-when true p)`, `(reset-when false p)`, `(let [w p] w)`, `(if true p p)` und als `v` in `(let [v p] (prev v s))` läuft ein Ablauf in denselben Ticks mit demselben `tick-dt` und gibt dasselbe.
- [[ZS-26]] (gleichbedeutende Fassung) hält, weil S34 den umgeschriebenen Text vergleicht: Jeder Schritt findet sich über seinen Text oder über das, was vor ihm steht.
- [[ZS-28]] (hin und zurück) hält, weil S34 paart: Hat der laufende Schritt ein Gegenstück, ist er auf dem Rückweg dessen Gegenstück. Eine frühere Fassung dieses Dokuments nahm bloß die Zahl der Schritte davor und verletzte das: von Grün, Gelb nach Gelb, Rot und zurück.
- [[ZS-27]] hält: Was der Swap nicht findet, beginnt wie beim Start.
- [[ZS-30]] hält: Ein Ablauf ist Zustand und läuft mit seinem Kontext, auch wenn niemand seinen Wert braucht.
- [[ZS-19]] und [[ZS-25]] berührt das Paket nicht. Eine neue Zusage schlage ich nicht vor. Der Bau vergleicht statt dessen jeden kleinen Ablauf mit seiner Umschreibung (R1).

## Wie es im Graph aussieht

Ein Ablauf ist ein Streifen von Kästen, von links nach rechts, einer je Warteschritt. Im Kasten steht, was gilt und wie lange: „Film, 5 s“. Der laufende ist hell und zeigt die Restzeit. Handlungen sind schmale Striche zwischen den Kästen. `repeat` ist ein Bogen zurück an den Anfang, `if` eine Gabel, `together` zwei Streifen übereinander. Zieht man einen Kasten breiter, ändert sich die Dauer im Text. Das ist eine Vorgabe für das Werkzeug, keine Regel über Fuga. Der Museumsablauf von heute hat im Graph 73 Knoten, und ihre Reihenfolge sieht man nicht.

## Nicht in diesem Paket

- Springen auf einer Timeline und `on-seek`, Rechnen ohne Echtzeit, Cue-Listen und `:start` an einem Cue.
- `collect`, `grab` und `(wait-frames 6)` aus `39-kalibrierung`. Sechs Bilder wartet man bis dahin mit `(repeat :times 6 (wait 0.0))`.
- Warten in Schlägen, `(wait (beats 1 :clock takt))` (Befund N21.5): kommt mit der Uhr.
- Ein `repeat`, das man vorzeitig verlässt, etwa „höchstens dreimal, bis es klappt“. Dafür wäre `until` von Karte 4 B der Weg.
- `fade` und `set` auf Controls aus `21-ablauf`: Unter Karte 7 A schreibt man sie als Operator, sobald entschieden ist, wie ein Programm einen Regler bewegt.

## Wortlaut der neuen Sätze

Unter der jeweiligen Empfehlung. In Klammern die Karte oder der Punkt.

**Form**

- **S1** (R1) „`sequence` ist eine Kernform, `(sequence s …)`, mit mindestens einem Schritt.“
- **S2** (R2) „`wait`, `wait-for` und `stay` sind Warteschritte; sie, `repeat` und `together` haben ihre Bedeutung nur, wo das Programm ihren Namen nicht selbst bindet oder definiert.“
- **S3** (R4) „Ein Warteschritt, ein `repeat` und ein `together` stehen als Schritt eines Ablaufs, ein Warteschritt auch als Ausdruck einer Bindung, als Bedingung eines `if` oder `when` oder als Gegenstand eines `match`, wenn dieses `let`, `if`, `when` oder `match` selbst ein Schritt ist; anderswo meldet der Prüfer `E-ABLAUF-01`.“
- **S4** (Karte 4) „Ein Ablauf ist Zustand seines Kontexts; in dem Tick, in dem dieser Zustand beginnt, beginnt der Ablauf beim ersten Schritt.“
- **S5** (P6) „Steht in einem `let`, `do`, `if`, `when` oder `match` ein Schritt desselben Ablaufs, der warten kann, geht der Ablauf darin Schritt für Schritt und wählt einen Zweig einmal, wenn er ankommt.“
- **S6** (R4) „Jeder andere Schritt ist eine Handlung vom Typ `Unit`; sie geschieht einmal, in dem Tick, in dem der Ablauf an ihr ankommt.“
- **S7** (P3) „Endet ein Warteschritt, kommt der Ablauf in demselben Tick an allem an, was bis zum nächsten Warteschritt folgt, und dieser beginnt.“

**Warten**

- **S8** (P4) „Ein Warteschritt dauert mindestens einen Tick.“
- **S9** (P1, P2) „`(wait t)` endet in dem ersten Tick, dem bis zu dem Zeitpunkt t Sekunden nach seinem Beginn höchstens ein halbes `tick-dt` fehlt.“
- **S10** (P1) „Endet ein Warteschritt durch seine Zeit, beginnt der nächste an dem Zeitpunkt, an dem sie abläuft, höchstens ein `tick-dt` vor dem Tick; nach einem `together` ist es der späteste Zeitpunkt, an dem ein Teil endet.“
- **S11** (P5) „Die Zeit eines Warteschritts wird in jedem Tick gerechnet und gilt sofort.“
- **S12** (P4, P12) „`(wait-for c)` endet in dem ersten Tick nach seinem Beginn, in dem `c` wahr oder ein `(Some x)` ist; gerechnet wird `c` ab dem Tick seines Beginns.“
- **S13** (Karte 5) „Mit `:timeout t` endet ein `wait-for` oder ein `stay` mit `:until` spätestens, wenn `(wait t)` endete; ist `c` in demselben Tick wahr oder ein `(Some x)`, zählt `c`.“
- **S14** (Karte 5) „Als Ausdruck hat ein Warteschritt den Typ `Unit`, mit `:timeout` den Typ `Bool`, wahr, wenn er mit `c` endete; ist `c` vom Typ `(Option T)`, ist er vom Typ T mit dem Wert x, mit `:timeout` vom Typ `(Option T)`.“

**Werte**

- **S15** (Karte 1) „`(stay k :for t)` wartet wie `(wait t)`, `(stay k :until c)` wie `(wait-for c)`, mit beidem bis zum ersten von beiden, und `(stay k)` endet nie.“
- **S16** (Karte 1) „`k` rechnet in jedem Tick vom Beginn des `stay` bis vor den, in dem es endet, und ist dort der Wert des Ablaufs.“
- **S17** (Karte 1) „Alle Warteschritte eines Ablaufs geben ihm Werte eines Typs, `wait` und `wait-for` den Wert `()`; ein anderer Typ ist der Fehler zweier Zweige eines `if`.“
- **S18** (Karte 6) „Zustand in einem Schritt beginnt neu, so oft der Ablauf an ihm ankommt.“
- **S19** (Karte 2) „Nach seinem letzten Schritt tut ein Ablauf nichts mehr, bis sein Zustand neu beginnt.“
- **S20** (Karte 2) „Ein Ablauf, der andere Werte als `()` gibt, endet auf jedem Weg mit `(stay k)` oder einem `repeat` ohne `:times`; sonst meldet der Prüfer `E-ABLAUF-03`.“
- **S21** (Karte 1) „Folgt auf `(stay k)` oder ein `repeat` ohne `:times` noch ein Schritt, gibt `check` den Hinweis `W-HINWEIS-25`.“

**Namen**

- **S22** (Karte 3) „In einem `let` nach S5 rechnet der Ablauf eine Bindung nach der anderen, jede, wenn er an ihr ankommt, und der Name behält diesen Wert.“
- **S23** (Karte 3) „Hat der Ausdruck einer solchen Bindung Zustand und ist er kein Warteschritt, oder hat eine Handlung Zustand, gibt `check` den Hinweis `W-HINWEIS-24`.“

**Aufbau**

- **S24** (R2) „`(repeat s …)` beginnt nach seinem letzten Schritt in demselben Tick wieder beim ersten; mit `:times n` geht er seine Schritte n-mal, mit dem Wert, den `n` bei der Ankunft hat.“
- **S25** (P8) „Auf jedem Weg durch ein `repeat` steht ein Warteschritt, sonst meldet der Prüfer `E-ABLAUF-02`; einer in einem `repeat :times` zählt dafür nur, wenn `n` eine Zahl im Text und mindestens 1 ist.“
- **S26** (P9) „`(together a b …)` beginnt alle seine Teile in demselben Tick und endet, wenn alle geendet haben; in jedem Tick kommen sie in der Folge im Text voran.“
- **S27** (Karte 7) „Ein Ausdruck dauert, wenn er ein Ablauf vom Typ `Unit` ist, ein `let`, `do` oder `reset-when`, dessen Körper dauert, oder der Aufruf eines Operators, dessen Körper dauert.“
- **S28** (Karte 7) „Ein Schritt, der dauert, läuft in jedem Tick, bis sein Ablauf geendet hat; dann geht der äußere weiter, als stünden dessen Schritte an seiner Stelle.“
- **S29** (Karte 7) „Steht ein Ablauf in einer Handlung, auch durch einen Aufruf hindurch, meldet der Prüfer `E-ABLAUF-01`.“
- **S30** (P10) „Hat eine Bedingung, ein Gegenstand oder der Ausdruck einer Bindung, an dem der Ablauf ankommt, keinen Wert, bleibt er dort und fragt im nächsten Tick wieder; einen Wert hat ein Ablauf in diesen Ticks nur, wenn er vom Typ `Unit` ist.“
- **S31** (P11) „Eine Handlung, die scheitert, bleibt aus, und der Ablauf geht weiter; fehlt ihr ein Wert wegen eines Lochs, bleibt er vor ihr, bis der Wert da ist.“
- **S32** (R3) „Die Wirkungen eines Ablaufs in einem Tick folgen der Reihenfolge, in der er an ihnen ankommt, und stehen zusammen an der Stelle des `sequence`.“

**Swap und Ort**

- **S33** (R6) „`:step name` an einem Warteschritt gibt ihm einen Namen, der in seinem Ablauf nur einmal vorkommt; sonst ist es `E-NAME-02`.“
- **S34** (R6) „Ein Swap paart die Warteschritte eines Ablaufs, jeden höchstens einmal: zuerst über gleiche Namen, dann über gleichen umgeschriebenen Text, der in beiden Fassungen einmal vorkommt, dann den laufenden mit dem an seiner Stelle, wenn vor ihm in beiden Fassungen dasselbe steht; ohne Partner ist die Stelle des laufenden ein Verlust.“
- **S35** (R6) „Bindet die neue Fassung einen Namen an einer Stelle, die der Ablauf schon hinter sich hat, und die alte nicht, wird er im ersten Tick nach dem Swap gerechnet; ist sein Ausdruck ein Warteschritt, ist die Stelle des laufenden ein Verlust.“
- **S36** (P13) „Ein Ablauf in einem GPU-Körper ist `E-ABLAUF-01`.“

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

## Was der Bau ändert

Auf Johannes' Wort. Ein Kapitel `87-sequences` mit den Regeln `STEP-01` ff. aus S1 bis S36 (Sätze, die zwei Dinge sagen, werden dort zwei Regeln), die Formen im Prüfer und im Modell, die Stelle eines Schritts im Swap, die Umschreibung als zweite Rechnung in einem Treiber, und ADR-0134. Vorher auf `main` sein muss Pull Request 350 (Swap und Übergänge). S31 braucht das Loch aus Pull Request 407 (Löcher und Fehler) nur für den Unterschied zu `raise`. Der Pull Request ist heute Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Karten

Die sieben Karten kommen zusammen, in der Reihenfolge von oben; jede steht für sich. Unter Karte 1 C bleibt Karte 6 eine Frage, denn auch `(stay (send (ausklang) -> blitz) :for 0.2)` beginnt jedes Mal neu oder nicht. Die Antworten stehen dann als Nachtrag unten und im Text des Pull Requests.

## Nachtrag 1, 22.12.2026, 21:35 UTC: die Antworten, und zwei Nummern

Johannes hat alle sieben Karten beantwortet. Alle Zeiten sind UTC am 22.12.2026.

| Karte | Antwort | Zeit | damit gilt für den Bau |
| --- | --- | --- | --- |
| 1 Wie sagt ein Ablauf, was gerade gilt? | „Eine Zeile je Akt (A)“ | 20:22:05 | S15, S16, S17, S21 |
| 2 Was geschieht am Ende? | „Er ist fertig und steht still (A)“ | 20:24:17 | S19, S20 |
| 3 Hält ein Name seinen Wert? | „Dieselbe Farbe wie die Wand (A)“ | 20:26:07 | S22, S23 |
| 4 Wie bricht man ab? | „Mit reset-when, zurück auf Anfang (A)“ | 20:26:18 | S4, und kein Schritt `until` |
| 5 Was geschieht, wenn die Zeit abläuft? | „Das Warten sagt ja oder nein (A)“ | 20:26:33 | S13, S14 |
| 6 Beginnt ein Schritt jedes Mal neu? | „Ja, jeder Schritt beginnt neu (A)“ | 21:34:37 | S18 |
| 7 Darf ein Ablauf Schritt eines anderen sein? | „Ja, und er wartet darauf (A)“ | 21:34:51 | S27, S28, S29 |

Er hat die Antworten gewählt, nicht den Wortlaut der Sätze. Der Wortlaut und alles ohne Karte (R1 bis R7, P1 bis P14, Z1 bis Z10) stehen im Pull Request zur Wahl und gelten erst mit seinem Merge.

Zwei Nummern ändern sich, weil das Paket „Dateien, Filme und Uhrzeit“ (Pull Request 423) sie vor diesem hatte:

- Das Kapitel heißt `91-sequences`, nicht `87-sequences`.
- Aus `W-HINWEIS-24` (Zustand in einer Bindung oder Handlung) wird `W-HINWEIS-26`, aus `W-HINWEIS-25` (Schritte hinter einem, der nie endet) wird `W-HINWEIS-27`. Das betrifft S21 und S23, ihre Beispiele und die Karten 1 und 3.

Als Nächstes fragt eine Karte, ob gebaut wird.

## Nachtrag 2, 22.12.2026, 22:40 UTC: was der Bau ergab

Johannes hat um 21:36:45 UTC auf der Karte „Soll ich die Abläufe jetzt ins Modell bauen?“ „Ja, bauen“ gewählt. Gebaut ist auf dem Stand von Pull Request 350 (`ace2eea`). Die Sätze S1 bis S36 sind die Regeln STEP-01 bis STEP-36, jede mit derselben Nummer.

**Die Sätze bleiben ganz.** „Was der Bau ändert“ sagte, Sätze, die zwei Dinge sagen, würden zwei Regeln. Das wären neue Wortlaute gewesen, die hier niemand gelesen hat. Jeder Satz ist deshalb eine Regel, mit Beispielen zu jedem seiner Teile.

**Was beim Bauen offen war und die Sätze nicht sagten**, steht in dreizehn weiteren Regeln. Johannes hat keine davon genannt:

- **STEP-37** „Jede Handlung, jeder Warteschritt, jeder Schritt, der dauert, und alles, was der Ablauf an einem `let`, `if`, `when`, `match` oder `repeat` rechnet, ist für `(entered?)` ein eigener Kontext; er tritt ein, so oft der Ablauf dort ankommt.“ Folgt aus Karte 6: Ein Schritt beginnt jedes Mal neu, und `(entered?)` fragt nach dem Beginn.
- **STEP-38** „Ein `together` gibt seinem Ablauf den Wert `()`, und ebenso gibt ihn jeder Warteschritt in ihm.“ In einem `together` steht der Ablauf in mehreren Schritten zugleich, und keiner von ihnen ist der, dessen Wert gilt. Wer zwei Werte zugleich will, schreibt zwei Abläufe.
- **STEP-39** „`:timeout` steht an einem `wait-for` oder an einem `stay` mit `:until` und ohne `:for`; sonst ist es `E-FORM-03`.“ Bei S13 stand das nur in der Tabelle unter Karte 1.
- **STEP-40** „Jeder Schritt hat als Ausdruck den Typ `Unit`, auch der letzte eines Ablaufs; sonst ist es `E-TYP-08`.“ Folgt aus S14 und [[LET-12]]; neu ist nur „auch der letzte“, denn der letzte Schritt ist nicht der Wert des Ablaufs.
- **STEP-41** „Ein Swap ordnet Zustand in einem Warteschritt oder in einem Schritt, der dauert, dem Gegenstück dieses Schritts zu.“
- **STEP-42** „Einen Schritt, der dauert, paart ein Swap wie einen Warteschritt, aber nie mit einem.“ S34 sprach nur von Warteschritten.
- **STEP-43** „Hat ein Schritt, in dem der Ablauf steht, kein Gegenstück, ist aller Zustand dieses Ablaufs ein Verlust, und nach der Bestätigung beginnt er von vorn.“ S34 sagt „ist die Stelle des laufenden ein Verlust“; hier steht, was das für Namen, Runden und die anderen Teile eines `together` heißt.
- **STEP-44** „Ein `repeat :times n`, das ein Swap neu um den laufenden Schritt legt, rechnet `n` im ersten Tick nach dem Swap und zählt die laufende Runde als erste.“
- **STEP-45** „Ein Name, den ein Ablauf hält, ist keine Funktion; sonst ist es `E-FUNKTION-02`.“ Eine Funktion in einer Zelle gibt es nicht ([[FN-19]]).
- **STEP-46** „Ein Name, den ein Ablauf hält, trägt keine Events; sonst ist es `E-ZUSTAND-01`.“ Events leben einen Tick.
- **STEP-47** „Ein `stay` mit `:for` hat als Ausdruck den Typ `Unit`, auch wenn sein `c` eine `Option` ist.“ Endet es durch seine Dauer, gibt es kein `x` aus `(Some x)`.
- **STEP-48** „Bindet in der neuen Fassung ein Muster um den laufenden Schritt einen Namen, den die alte dort nicht bindet, ist die Stelle des laufenden ein Verlust.“ S35 sprach nur vom `let`.
- **STEP-49** „`wait`, `wait-for`, `stay`, `repeat` und `together` haben wie eine Kernform genau die Schreibweise, die ihr Kapitel nennt, und stehen in keiner Kette von `|>`; sonst ist es `E-FORM-03`.“

**Wo ein Beispiel der Tabelle anders ausgeht:**

- S36: Der Ablauf im Delegate von `generate` gibt nicht nur `E-ABLAUF-01`, sondern dazu `E-LIFT-02` und `E-REIN-01`, die dort heute schon stehen.
- S30 und S31 hält das Modell am Kasten `holes` an: Was ein Loch `_` rechnet, kommt erst mit Pull Request 407 (Löcher und Fehler). Die Werte der Tabelle gelten, sobald er auf `main` ist.
- S21 und S23 haben die Nummern aus Nachtrag 1.

**Wie der Bau einzelne Sätze liest:**

- S5 geht S28 vor: Ein `let` oder `do`, das selbst ein Schritt ist und in dem einer warten kann, geht der Ablauf durch, auch wenn es mit einem Schritt endet, der dauert.
- S20 und S21: „Endet nie“ gilt einem Schritt, wenn jeder Weg durch ihn zu einem `(stay k)` oder einem `repeat` ohne `:times` kommt, etwa ein `if`, in dem beide Zweige so enden.
- S23: Den Hinweis gibt es auch für einen Namen, dessen Ausdruck mit `prev` auf sich selbst zurückblickt, denn auch das zählt nicht mit.
- S25: Ein Aufruf zählt mit den Schritten des Ablaufs, mit dem sein Operator endet.
- [[DEFOP-04]]: Derselbe Operator mit Zustand in zwei Schritten ist kein Fall für die Warnung `W-ZUSTAND-01`, an der das Modell anhält, denn in einem Schritt friert nichts ein.
- [[INCR-22]]: Was in einem Schritt steht, darf die Runtime neu rechnen, wenn der Ablauf wiederkommt.

## Nachtrag 3, 22.12.2026, 23:05 UTC: Karte 8, Schritte an einen fertigen Ablauf anhängen

Der Bau ist mit frischem Blick gelesen worden, und dabei fiel eine Frage auf, die kein Satz beantwortet: Was tut ein Ablauf, der fertig ist, wenn ein Swap Schritte hinter seinen letzten setzt? S19 sagt „tut ein Ablauf nichts mehr, bis sein Zustand neu beginnt“, sagt aber nicht, welcher Schritt nach dem Swap der letzte ist. Die Antwort spürt man beim Schreiben auf der Bühne, also bekommt sie eine Karte ([[ADR-0079]], Satz 1).

### Karte 8. Macht ein fertiger Ablauf mit neuen Schritten weiter?

Das Intro aus `21-ablauf`, gekürzt wie bei Karte 2. Es ist fertig, der Titel ist weg:

```fuga
(sequence
  (send 1.0 -> titel)
  (wait 3.0)
  (send 0.0 -> titel))
```

Zehn Sekunden nach dem Start schreibst du die nächsten Schritte darunter und übernimmst sie mit einem Swap:

```fuga
(sequence
  (send 1.0 -> titel)
  (wait 3.0)
  (send 0.0 -> titel)
  (wait 2.0)
  (send 1.0 -> nebel))
```

| | A, empfohlen: Ja, er macht damit weiter | B: Nein, erst beim nächsten Start |
| --- | --- | --- |
| der Nebel | bei 12 s, zwei Sekunden nach dem Swap | gar nicht, bis ein `reset-when` das Intro neu startet; dann fünf Sekunden danach |
| dasselbe, wenn das Intro beim Swap noch läuft (nach 2 s) | bei 5 s | bei 5 s |
| `(repeat …)` um die Schritte des fertigen Intros | die nächste Runde beginnt mit dem Swap | nichts |
| ein neuer Teil `(do (wait 2.0) (send 1.0 -> nebel))` in einem `together`, in dem der Ablauf gerade steht | er beginnt mit dem Swap | er beginnt, wenn der Ablauf das nächste Mal zu dem `together` kommt |

**Sätze unter A:** „Ein fertiger Ablauf geht nach einem Swap mit dem weiter, was in der neuen Fassung hinter dem Partner seines letzten Schritts kommt; hat dieser keinen oder endet er nicht, ist die Stelle ein Verlust.“ und „Kommt bei einem Swap in ein `together`, in dem der Ablauf steht, ein Teil neu hinzu, beginnt er im ersten Tick nach dem Swap.“ Der Partner ist der aus S34: derselbe Name oder Text, sonst dieselbe Stelle, wenn davor dasselbe steht. Änderst du an dem fertigen Intro nur etwas und hängst nichts an, geschieht nichts. Unter B: „Ein fertiger Ablauf bleibt nach einem Swap fertig.“ und „… beginnt er, wenn der Ablauf das nächste Mal zu dem `together` kommt.“

**Warum A.** So schreibt man einen Ablauf auf der Bühne: Schritt für Schritt, während er läuft. Unter B hängt es an einem Augenblick, ob ein neuer Schritt geschieht: Übernimmst du ihn, bevor der letzte vorbei ist, kommt er, danach nicht mehr, und niemand sagt es dir. **Gegenposition.** Unter A geschieht etwas in dem Augenblick, in dem du übernimmst. Wer das Intro nur für die nächste Vorstellung ergänzen will, löst den Nebel jetzt schon aus; er müsste die neuen Schritte hinter ein `(wait-for …)` setzen.

## Nachtrag 4, 22.12.2026, 23:13 UTC: was das Gegenlesen des Baus ergab

Der Bau ist einmal mit frischem Blick gelesen worden: 17 Einwände, 10 davon `must`. Sie sind eingearbeitet. Ohne Swap stimmte alles bis auf die Folge der Wirkungen in einem Warteschritt und einen Rest der Zeit nach einem `together`; bei Swaps konnte ein Ablauf an Stellen geraten, an denen kein Lauf je steht.

**Die Regeln zu Karte 8**, gebaut mit A: **STEP-50** und **STEP-51** haben den Wortlaut aus Nachtrag 3.

**Neue Sätze**, die Johannes nicht genannt hat:

- **STEP-52** „Stehen die Partner zweier laufender Schritte in der neuen Fassung nicht in zwei Teilen eines `together`, ist die Stelle ein Verlust.“ Nur in einem `together` steht ein Ablauf in zwei Schritten zugleich. Macht ein Swap aus dem `together` ein `if`, wären sonst beide Zweige gelaufen.
- **STEP-53** „Einen Namen und die Runden eines `repeat :times` übernimmt ein Swap nur, wenn der laufende Schritt auch in der neuen Fassung hinter der Bindung des Namens und in diesem `repeat` steht; sonst sind sie ein Verlust.“ Sonst verschwänden sie, ohne dass der Swap fragt ([[SWAP-12]]).
- **STEP-54** „Ebenso meldet der Prüfer `E-ABLAUF-01`, wenn ein Ablauf in einer Bindung, einer Bedingung, einem Gegenstand oder einer Zahl hinter `:times` steht, die ein anderer Ablauf nur bei der Ankunft rechnet; in einem Warteschritt an dieser Stelle darf er stehen.“ Der Grund ist der von S29: Er täte seinen ersten Schritt und nie den zweiten. `(let [_ (pause 0.05)] …)` gab bisher nur den Hinweis `W-HINWEIS-26`.

**Anderer Wortlaut** für drei Sätze aus Nachtrag 2; „Partner“ heißt jetzt überall, was S34 so nennt:

- **STEP-41** „Ein Swap ordnet Zustand in einem Warteschritt oder in einem Schritt, der dauert, dem Partner dieses Schritts zu.“
- **STEP-42** „Jeden anderen Schritt paart ein Swap wie einen Warteschritt, aber nur mit einem derselben Art: eine Handlung mit einer Handlung, einen Schritt, der dauert, mit einem, der dauert, eine Form, durch die der Ablauf geht, mit derselben Form.“ Nachtrag 2 sprach nur von Schritten, die dauern; ein fertiger Ablauf steht aber oft hinter einer Handlung.
- **STEP-43** „Hat ein Schritt, in dem der Ablauf steht, keinen Partner, ist aller Zustand dieses Ablaufs ein Verlust, und nach der Bestätigung beginnt er von vorn.“

**Wie der Bau weitere Sätze liest:**

- S9, S16, S32: In einem Warteschritt folgen die Wirkungen dem Text ([[EFFECT-14]]), obwohl `c` vor der Zeit zählt und `k` nur rechnet, wenn der Schritt nicht endet. S32 ordnet nur, woran der Ablauf nacheinander ankommt.
- S10: Nach einem `together` zählt auch ein Teil mit, der in einem früheren Tick geendet hat, dessen Zeit aber später ablief.
- S21: Ein Schritt, der dauert, endet nicht, wenn sein Ablauf nicht endet. Auch hinter ihm gibt es den Hinweis `W-HINWEIS-27`.
- [[EFFECT-01]] fragte, ob die Schritte eines Ablaufs Wirkungen sind: Keiner ist eine, außer er enthält eine. `(wait 1.0)` allein ist also keine Wirkung.

**Was sich für ein Programm ohne `sequence` ändert:** `wait`, `wait-for`, `stay`, `repeat` und `together` waren Namen, die das Modell nicht kannte, und es hielt an. Jetzt ist `(wait 1.0)` außerhalb eines Ablaufs `E-ABLAUF-01` und `(|> 1.0 (wait))` `E-FORM-03` (S3, STEP-49). Wer einen eigenen Operator so nennt, behält ihn (S2).

## Nachtrag 5, 22.12.2026, 23:29 UTC: was ein neuer Teil ist, wenn der Swap Schritte umstellt

Zufällige Swaps, die Schritte eines laufenden Ablaufs in ein `together` setzen, zeigten einen Fall, den Nachtrag 3 nicht nennt: Der Ablauf hat eine Handlung schon hinter sich, und der Swap macht aus ihr einen Teil des `together`, in dem er jetzt steht. Nach dem Satz zu STEP-51 allein wäre dieser Teil neu, und die Handlung geschähe ein zweites Mal.

```
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
;; während des Wartens
(sequence (together (send 1 -> p) (wait 0.05)) (send 2 -> p))
```

**Ein neuer Satz**, den Johannes nicht genannt hat; er gehört zu Karte 8, A:

- **STEP-55** „Ein Teil eines laufenden `together` ist nach einem Swap nicht neu, wenn der Ablauf jeden Schritt darin, bei einem `do` jeden seiner Ausdrücke, mit demselben Text in der alten Fassung schon hinter sich hatte; hat der Swap Teile geändert, die schon geendet hatten, sind ebenso viele der übrigen nicht neu, von vorn gezählt.“ Hier geschieht die 1 also nur einmal. Ist auch nur ein Schritt des Teils neu, beginnt der ganze Teil von vorn.

**Wie der Bau weitere Sätze liest:**

- STEP-50 gilt auch, wenn der Swap den letzten Schritt eines fertigen Ablaufs in ein `together` setzt: Was dahinter kommt, beginnt mit dem ersten Tick nach dem Swap.
- STEP-10 gilt über einen Swap hinweg: Wann ein Teil eines `together` geendet hat, geht nicht verloren.

## Nachtrag 6, 23.12.2026, 03:11 UTC: was die Regeln über Befunde und die Typen der Ports ändern

Vor diesem Paket kommen drei andere auf `main`: die Typen der Ports (#356), eigene Rechenzeichen (#408) und die Regeln dafür, was der Prüfer meldet, wenn mehreres zutrifft ([[92-findings]], #360). Kein Satz des Pakets ändert sich, und kein Beispiel sagt etwas anderes als vorher, bis auf eines (unten). Der Prüfer liest die Sätze so, wie jene Regeln es von jeder Form verlangen:

- Ein falsch geschriebener Schritt, ein Loch und ein Schritt, den der Prüfer nicht kennt, können jeder Schritt sein ([[FIND-03]], [[FIND-12]]). Neben ihnen meldet er kein `E-ABLAUF-02` und kein `E-ABLAUF-03`, gibt keinen Hinweis und nennt keinen Typ des Ablaufs.
- Fehlt einem `if`, einem `when` oder einem `repeat` ein Teil, steht ein Schritt darin trotzdem richtig (S3): `(if (wait-for c :timeout 1.0) (send 1 -> p))` ist nur `E-FORM-02`, nicht auch `E-ABLAUF-01`.
- Passen die Werte zweier Warteschritte nicht zueinander, kommt nur dieser Befund ([[TYPE-25]]). Ein Befund steht an dem Ausdruck, der falsch ist ([[FIND-07]]), bei einem doppelten Namen also am Namen.

**Was offen ist:** P12 sagt, auf einen Port warte man mit `(wait-for (first (port q n)))`. Der Prüfer kennt jetzt den Typ, den `port` liest, und ob `first` Events nimmt, sagt bisher kein entschiedener Satz ([[61-ports]], Kasten `signatures`). Das Modell hält dort an, also auch an diesem Beispiel zu S12. Warten kann man auf das Event trotzdem, mit `(wait-for (> (count (port q n)) 0))`; nur seinen Inhalt gibt das nicht.
