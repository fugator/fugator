# Zustände und Timeline: Fragen zum Entscheiden

Paket Zustände und Timeline, [Issue #546](https://github.com/fugator/fugator/issues/546). Stand vor der ersten Karte: 23.12.2026, geprüft an `main` bei f62532b5. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Eine Show hat Zustände: Aus, Standby, Show, Pause, Notfall. Heute stecken die Wege zwischen ihnen in geschachtelten `match`, verteilt auf drei Operatoren. Ich empfehle eine Form, `(states …)`, in der jede Zeile ein Pfeil ist. Dann zeigt der Graph das Diagramm, und wer einen Pfeil zieht, schreibt eine Zeile.
2. Ein Stück hat eine Timeline: Spuren aus Werten, Filmen und Tönen über der Zeit. Ich empfehle eine Deklaration `(Timeline …)`, deren Spuren das Programm an einer Stelle liest, die es selbst bestimmt, so wie es einem Film seine Zeit gibt.
3. Die Automaten von SZ-07 und die Timeline von SZ-11 habe ich in der neuen Schreibweise gerechnet. Der Automat braucht 93 statt 174 Wörter, das ganze Programm von SZ-11 294 statt 536.
4. Acht Karten: drei zu den Zuständen, fünf zur Timeline. Gebaut wird erst auf dein Wort.

## Worum es geht

**Auftrag.** Johannes hat am 23.12.2026 um 22:17:22 UTC geschrieben: „Graphs und Fragen für Timeline und State Machine vorbereiten“. Dieses Dokument sind die Fragen. Den Graph zeichnet ein anderes Issue ([#544](https://github.com/fugator/fugator/issues/544)).

**Woher die Lücke kommt.** `03-foyer` schreibt eine `StateMachine`, `15-strich-leben` und `16-abend` wünschen sich eine im Kommentar, und vier Programme schreiben eine `Timeline` (`10-video`, `29-springen`, SZ-05, SZ-11), ohne dass jemand gesagt hat, was sie bedeuten. `kern.md` 10.3 gibt beides an die offenen Gruppen NI und NK. Der Entwurf `blueprint-v4.md` sah für beides Editoren vor, den für die Timeline nach der ersten Version.

**Was entschieden ist** und hier nicht zur Wahl steht:

- Ein Zustand ist ein Wert eines Enums, und wer ihn liest, schreibt `match` oder, mit Blende, `xfade` ([[MATCH-11]]).
- Ein Ablauf „tu das, warte, tu das“ ist `(sequence …)` ([[STEP-01]]). Dazu sagt ADR-0134 unter Z10: „Ein Zustandsautomat bleibt ein `match` auf einem Enum. Ein Rat, keine Regel.“ Karte 1 fragt, ob dieser Rat bleibt.
- `kern.md` 7 Nr. 4: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island und hängt nie an der Zeit einer Timeline.“ Eine Simulation läuft also gleich schnell weiter, wenn jemand die Timeline zieht.
- In einem Zweig, der nicht läuft, steht der Zustand still ([[PREV-03]]).
- Ein Film und ein Ton bekommen ihre Zeit vom Programm: `(texture film t)` und `(audio ton t)` (Pull Request 423, auf dem Weg nach `main`). Johannes hat das am 22.12. gewählt: „Das Programm, mit einer Zeit“.

**Wie gerechnet ist.** `states`, `playhead` und `track` kennt das Modell nicht. „Gerechnet“ heißt hier: Ein Wegwerfprogramm schreibt sie nach den Sätzen unten in `let`, `match`, `prev` und `fold` um, und das Modell rechnet diese Umschreibung. Genommen habe ich das Modell von Pull Request 537 (0b6fcdfe), weil es `time-true` schon hat. „Hand“ heißt: aus den Sätzen hergeleitet. Als Probe lief der Automat von SZ-07 neben dem Programm von heute, 100 Ticks mit neun Befehlen: Unter Antwort B von Karte 2 geben beide in jedem Tick dasselbe.

## So sieht es aus

### Der Theaterabend (SZ-07)

Die Inspizienz schaltet mit Go, Anhalten, Weiter, Stop, Alarm und Entwarnung. Das Intro geht nach 20 Sekunden von selbst weiter, das Finale endet mit der Musik.

```fuga
(defenum Akt (Intro) (Malen) (Finale))
(defenum Betrieb (Aus) (Standby) (Show (akt Akt)) (Pause) (Notfall))
(let [betrieb (states (Aus) :events op
        (_               (to (Notfall) :on (Alarm)))
        ((Aus)           (to (Standby) :on (Go)))
        ((Standby)       (to (Show (Intro)) :on (Go)) (to (Aus) :on (Stop)))
        ((Show (Intro))  (to (Show (Malen)) :on (Go)) (to (Show (Malen)) :after 20.0))
        ((Show (Malen))  (to (Show (Finale)) :on (Go)))
        ((Show (Finale)) (to (Standby) :on (Go)) (to (Standby) :when fertig))
        ((Show _)        (to (Pause) :on (Anhalten)) (to (Standby) :on (Stop)))
        ((Pause)         (back-to (Show _) :on (Weiter)) (to (Standby) :on (Stop)))
        ((Notfall)       (to (Standby) :on (Entwarnung))))
      licht (match betrieb ((Show _) 0.0) ((Pause) 0.3) ((Notfall) 1.0) (_ 0.8))]
  …)
```

Jede Zeile sagt: In welchem Zustand, wohin, und wodurch. `_` heißt „von überall“, `(Show _)` „aus jedem Akt“. Was in einem Zustand zu sehen ist, steht wie heute in einem `match` daneben. Im Graph ist das ein Kasten je Zustand und ein Pfeil je Zeile:

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Aus
    Aus --> Standby: Go
    Standby --> Aus: Stop
    Standby --> Intro: Go
    state Show {
        Intro --> Malen: Go oder 20 s
        Malen --> Finale: Go
    }
    Finale --> Standby: Go oder Musik zu Ende
    Show --> Pause: Anhalten
    Pause --> Show: Weiter, wo es stand
    Show --> Standby: Stop
    Pause --> Standby: Stop
    Notfall --> Standby: Entwarnung
    note right of Notfall: Alarm führt von überall hierher
```

### Das Konzert (SZ-11)

Sechs Minuten mit fester Choreografie: zwei Filme, ein Song, Wind für die Funken und das Saallicht. Der Vorlauf und der Teil von 4:00 bis 4:30 laufen im Kreis, bis Go kommt.

```fuga
(Timeline stueck
  (Track video (Clip intro 0:00 :until 0:30) (Clip wellen 0:28 :fade-in 2.0))
  (Track ton   (Clip song 0:20))
  (Track wind  (Key 0:20 0.0) (Key 2:00 1.0 :ease :out) (Key 5:00 0.2))
  (Track licht (Key 0:00 0.4) (Key 0:20 0.0) (Key 5:30 0.0) (Key 6:00 1.0))
  (Loop 0:00 0:20)
  (Loop 4:00 4:30))

(let [k (playhead stueck :run laeuft :leave go)]
  …
  (output main (texture stueck.video k))
  (output speakers (audio stueck.ton k))
  (send (track stueck.licht k) -> saal.licht))
```

`playhead` ist der Abspielkopf. Er steht auf 0, läuft, solange `laeuft` wahr ist, und gibt in jedem Tick seine Stelle `k`. Alles andere liest an dieser Stelle.

Den Ablauf aus SZ-11 gerechnet, zwei Ticks je Sekunde:

| Show-Zeit | was geschieht | Stelle | Film | Wind | Saallicht |
| --- | --- | --- | --- | --- | --- |
| 0:20 | Ende des Vorlaufs ohne Go | 0:00 | `intro` von vorn | 0.0 | 0.4 |
| 0:33 | Go | 0:13 | `intro` läuft weiter | 0.0 | 0.14 |
| 0:49 | beide Filme übereinander | 0:29 | `intro` bei 29 s, `wellen` bei 1 s, halb da | 0.17 | 0.0 |
| 4:50 | Ende des Kreises ohne Go | 4:00 | `wellen` springt mit | 0.47 | 0.0 |
| 5:05 bis 5:35 | Notfall | steht bei 4:14,5 | steht | steht | 1.0 vom Programm |
| 5:49,5 | Go im letzten Augenblick | 4:29,5 | | 0.34 | 0.0 |
| 5:50 | | 4:30, weiter ohne Sprung | läuft weiter | 0.33 | 0.0 |

Das passt zur Tabelle in SZ-11, auf einen Tick genau, bis auf die letzten zwei Zeilen: Dort zählt ein Go erst, wenn es eine Sekunde vor dem Ende kommt, weil heute drei Islands den Sprung absprechen. Hier liest alles einen Kopf, und die Sekunde entfällt. Wer sie will, schreibt sie dazu: `:leave (and go (< k …))`.

Zustände und Timeline greifen ineinander: `laeuft` kommt aus einem kleinen `states` mit Notfall und Entwarnung.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, gezeigt an einem Programm eines Szenarios oder des Korpus (ADR-0079 Satz 1).

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Eine eigene Form für Zustände? | SZ-07, der Abend | A: 12 Zeilen, ein Pfeil je Zeile. B: 26 Zeilen in drei Operatoren. C: eine Deklaration außerhalb des Programms | Z10 in ADR-0134, „Ein Rat, keine Regel.“ |
| 2 | Zwei Befehle im selben Bild? | SZ-07, 20:15 Uhr | A: Die Show beginnt von vorn. B: Das Intro beginnt mit der alten Glut. C: Die Bühne bleibt im Standby stehen | keiner |
| 3 | Weiter nach der Pause? | SZ-07, Pause im Intro | A: eine Zeile, das Intro dauert zusammen 20 s. B: ein zweiter Automat. C: Das Intro dauert noch einmal 20 s | keiner; Befund H3 |
| 4 | Wer bewegt die Stelle auf der Timeline? | SZ-11 und die Probe aus SZ-05 | A: `playhead` im Programm. B: Die Timeline läuft selbst und nimmt Befehle an | keiner; Befund 11.2 |
| 5 | Wie läuft ein Teil im Kreis, bis Go kommt? | SZ-11, 4:00 bis 4:30 | A: `(Loop 4:00 4:30)`. B: etwa 30 Zeilen im Programm | keiner; Befund 11.4 |
| 6 | Wie schreibt man vier Minuten dreißig? | SZ-11 | A: `4:30`. B: `270.0`. C: `00:04:30:00` | [[READ-20]]; in Pull Request 423 ist `18:30` eine Uhrzeit |
| 7 | Was heißt `:ease :out` an einem Key? | `10-video`, der Titel | Bei 11 s ist der Titel zu 75 % oder zu 50 % da, bei 16 s zu 50 %, 25 % oder 75 % | keiner |
| 8 | Zündet eine Marke, über die man springt? | `29-springen`, Sprung von 0:30 auf 2:10 | A: nein. B: Der Sturm bei 2:00 zündet in der Probe. C: steht an jeder Marke | keiner; Befund N29.4 |

Ohne Karte bleiben die Wurzeln und Konflikte R1 bis R7, die kleinen Fragen P1 bis P19 und die Folgerungen Z1 bis Z9. Der Merge des Pull Requests beantwortet sie, und die Entscheidung nennt jede einzeln (ADR-0047 Satz 4). An zweien zweifle ich, ob man sie nicht doch spürt: P5 (Zustand hinter `:when`) und P15 (ohne Zeitangabe hört ein Clip auf, wo der nächste beginnt). Kein Szenario und kein Programm des Korpus trennt dort die Antworten. Willst du eine Karte, sag es.

## Wurzeln und Konflikte

**R1. `states` wird eine Kernform, die neunzehnte.** `sequence` war die achtzehnte (ADR-0134). Rechnen lässt sich ein Automat auch als Umschreibung; so habe ich gerechnet. Aber mit der Umschreibung ist die Island von SZ-07 fünfmal so lang (601 statt 120 Wörter), und der Graph soll die Pfeile sehen und nicht ihre Umschreibung. Ein Programm darf den Namen dann nicht binden (`E-NAME-04`). `to` und `back-to` bedeuten nur in einem `states` etwas, so wie `wait` nur in einem Ablauf.

**R2. Der Rat Z10 (Karte 1).** Unter A gilt er nicht mehr, und ADR-0145 sagt das. Verletzt wird keine Regel: Z10 war ausdrücklich keine. Ein `match` auf dem eigenen `prev` bleibt erlaubt.

**R3. `sequence` und `states` nebeneinander.** Beide haben als Wert, was gerade gilt. Ein Ablauf ist eine Straße: Es geht der Reihe nach, und man bricht ihn mit `reset-when` ab. Ein Automat ist eine Kreuzung: Wohin es geht, hängt davon ab, was kommt. Wo Alarm und Stop von überall kommen, ist es ein Automat. Eine Regel, wann man was nimmt, schlage ich nicht vor.

**R4. „Alle sind Daten“ im Entwurf.** `blueprint-v4.md` sagt über Zustandsgraph und Zeitachse: „Alle sind Daten, keine Expander: Ihr Inhalt liegt in Werte-Slots, ein Edit ist eine Wertänderung im Journal, kein Strukturdelta.“ Das ist ein Entwurf und nicht entschieden. Hier steht beides im Text des Programms. Einen Key zu verschieben ändert eine Zahl, also ein Wert-Literal, und kein Zustand geht verloren ([[SWAP-02]]). Ein neuer Pfeil ändert den Code, aber keine Zelle. Gerechnet an einer Ampel: Mitten in Rot kommt ein Pfeil dazu, und Rot läuft mit seiner Zeit weiter.

**R5. Ein neuer Zustand im laufenden Programm.** Zieht man im Graph einen neuen Kasten auf, bekommt das Enum einen Fall mehr. Dort hält das Modell heute an (Kasten `shapes` in [[69-swap]]). E17 Regel 7 in `korpus/befunde.md` sagt „neuer Fall folgenlos“, ist aber als vorläufig angenommen. Das Paket braucht diesen Satz und entscheidet ihn nicht; bis er entschieden ist, beginnt ein solcher Automat nach dem Swap erst mit einer Antwort auf E17.

**R6. Die Marken aus N29.4 (Karte 8).** Der Befund verlangt zwei Arten, `:state` und `:trigger`. Unter A gibt es sie auch, aber als zwei Dinge: Was nach einem Sprung gelten muss, ist eine Spur, und was einmal geschieht, ist eine Marke.

**R7. `4:30` hat zwei Bedeutungen (Karte 6).** Pull Request 423 macht `18:30` zu einer Uhrzeit, „ein Wert wie eine Zahl“. In einer `Timeline` hieße `18:30` achtzehn Minuten dreißig. [[READ-20]] lässt es zu, dass eine Deklaration ein solches Blatt selbst liest.

## Karte 1. Bekommen Zustände eine eigene Form?

Der Abend aus SZ-07. Der Automat steht heute in `next-akt`, `on-cmd` und `on-time`.

**A, empfohlen: `states`, jede Zeile ein Pfeil.** Siehe oben, 12 Zeilen, 93 Wörter.

**B: es bleibt beim `match`.** So steht es heute im Korpus, 26 Zeilen, 174 Wörter; ein Ausschnitt:

```fuga
(defop on-cmd [(b Betrieb) (c OpCmd)] -> Betrieb
  (match c
    ((Alarm) (Notfall))
    (_ (match b
         ((Aus)     (match c ((Go) (Standby)) (_ b)))
         ((Standby) (match c ((Go) (Show (Lauf :akt (Intro) :t (seconds 0.0)))) ((Stop) (Aus)) (_ b)))
         ((Show l)  (match c ((Go) (next-akt l)) ((Anhalten) (Pause l)) ((Stop) (Standby)) (_ b)))
         …))))
```

**C: eine Deklaration `StateMachine`** wie in `03-foyer`:

```fuga
(StateMachine Modus :input Lage :initial off
  (State idle :recall ruhe)
  (Transition :from idle :to attract :after 60)
  (Transition :from active :to idle :when (fn [l] (= l.people 0)) :hold 10 :fade 4)
  …)
```

| | A | B | C |
| --- | --- | --- | --- |
| der Abend | 12 Zeilen, eine Form | 26 Zeilen, drei Operatoren | etwa 20 Zeilen, dazu ein `run` und ein Record für die Eingänge |
| im Graph | das Diagramm; ein Pfeil gezogen ist eine Zeile mehr | ein Werkzeug kann das Diagramm raten, aber nicht wissen, wohin ein neuer Pfeil gehört | das Diagramm, neben dem Programm |
| je Strich ein Automat (`15-strich-leben`) | ja, im `for-each` | ja, von Hand | nein (Befund S6) |
| Zeit im Zustand | `:after 20.0` | ein Zähler im Record, von Hand (Befund H3) | `:after 60` |

**Sätze unter A:** S1 bis S10, S12 bis S15, S17 bis S19. Unter B kommt nichts dazu, und die Karten 2 und 3 entfallen. Unter C: „`(StateMachine n …)` ist eine Deklaration; `(run n x)` ist ihr Zustand.“

**Das Foyer** (`03-foyer`) unter A, gerechnet mit kürzeren Zeiten; der Automat wechselt in den Ticks, die man erwartet:

```fuga
(states (Zu)
  (_        (to (Zu) :when (not offen)))
  ((Zu)     (to (Ruhig) :when offen))
  ((Ruhig)  (to (Aktiv) :when (> leute 0)) (to (Locken) :after 60.0))
  ((Locken) (to (Aktiv) :when (> leute 0)) (to (Ruhig) :after 20.0))
  ((Aktiv)  (to (Ruhig) :when (> (time-true (= leute 0)) (seconds 10.0)))))
```

Die Blenden, die dort an jedem Übergang stehen, macht ein `xfade` über den Zustand. Verschiedene Blendzeiten hängen dann am Ziel und nicht am Pfeil.

**Warum A.** Der Text sagt genau das, was das Diagramm zeigt, und das Diagramm ist genau der Text. Die Abfrage „was geschieht bei Stop?“ ist eine Suche nach `(Stop)`. **Gegenposition.** Es ist eine Form mehr, und es gibt danach zwei Wege, dasselbe zu schreiben. Für zwei oder drei Zustände ist ein `match` kaum länger. Mit Z10 haben wir am 22.12. noch dazu geraten. Dagegen steht der Graph, den du jetzt willst: Aus einem `match` lässt sich ein Diagramm lesen, aber nicht zeichnen.

## Karte 2. Was geschieht bei zwei Befehlen im selben Bild?

SZ-07, 20:15 Uhr: Nach dem Notfall kommen Entwarnung und Go in einer Nachricht. Das Szenario erwartet: „Standby und gleich Show: Intro von vorn“. Das Programm fängt das Bild der Show von vorn an, wenn es aus Standby kommt.

| | A, empfohlen: beide, der zweite ein Bild später | B: beide sofort | C: nur der erste |
| --- | --- | --- | --- |
| Tick 57 | Standby | Intro | Standby |
| Tick 58 | Intro | Intro | Standby |
| was man sieht (gerechnet) | Die Show beginnt von vorn | Niemand hat Standby gesehen: Das Intro läuft, aber seine Glut beginnt nicht neu, sie hat noch den Zustand von vor dem Alarm | Die Bühne bleibt schwarz, bis jemand noch einmal Go drückt |

**Sätze unter A:** S11. Unter B: „In einem Tick wechselt der Zustand mit jedem Event, auf das eine Zeile passt.“ Unter C: „Events, die hinter dem stehen, das den Zustand gewechselt hat, sind verbraucht.“

**Warum A.** Jeder Zustand gilt mindestens ein Bild lang, also bekommt ihn jeder mit, der auf ihn wartet. Heute verhält sich SZ-07 wie B, und das steht als offener Fehler im Bericht zum Szenario. **Gegenposition.** Ein Befehl kann unter A ein Bild zu spät wirken. Stehen zehn passende Befehle in einem Bild, wirkt der letzte nach 0,15 s. Und wer mit `(fired? knopf)` hinter `:when` arbeitet statt mit Events, für den wartet nichts.

## Karte 3. Nach der Pause weiter, wo es stand: wie schreibt man das?

Der Abend aus SZ-07 steht im Intro. Nach 9 Sekunden kommt Anhalten, eine halbe Minute später Weiter. Danach fehlen dem Intro noch 11 Sekunden.

**A, empfohlen: eine Zeile, `back-to`.**

```fuga
((Pause) (back-to (Show _) :on (Weiter)) (to (Standby) :on (Stop)))
```

„Zurück zu Show, und zwar zu dem Akt, der zuletzt lief, mit seiner Zeit.“

**B: ein zweiter Automat für die Akte, der in der Pause steht.** Das geht mit dem, was es gibt:

```fuga
(let [betrieb (states (Aus) :events op … ((Pause) (to (Show) :on (Weiter)) (to (Standby) :on (Stop))) …)
      akt     (reset-when (is betrieb Standby)
                (hold-when (is betrieb Show)
                  (states (Intro) :events op
                    ((Intro)  (to (Malen) :after 20.0) (to (Malen) :on (Go)))
                    ((Malen)  (to (Finale) :on (Go)))
                    ((Finale) (to (Durch) :on (Go)) (to (Durch) :when fertig)))
                  :init (Intro)))] …)
```

**C: Die Zeit beginnt neu.** Der Akt steht im Payload, `(Pause (akt Akt))`, und `(to (Show a) :on (Weiter))` geht zu ihm zurück.

| | A | B | C |
| --- | --- | --- | --- |
| Das Intro dauert insgesamt | 20 s | 20 s | 29 s |
| gerechnet, 15 Ticks Intro, Pause nach 7 | Malen in Tick 42 | Malen in Tick 42 | Malen in Tick 49 |
| im Graph | ein Diagramm, ein Pfeil „zurück“ | zwei Diagramme | ein Diagramm |
| was man dazuschreibt | nichts | `reset-when`, `hold-when`, einen Zustand „Durch“, über den der äußere Automat vom Ende erfährt | nichts |

**Sätze unter A:** S16. Unter B und C kommt keiner dazu.

**Warum A.** Pause ist auf der Bühne der häufigste Umweg, und sie soll eine Zeile kosten. Zustandsdiagramme kennen das seit Langem als [History](https://statecharts.dev/glossary/history-state.html). **Gegenposition.** `back-to` ist ein zweites Wort für einen Pfeil, und B zeigt, dass es ohne geht. Beim Schreiben von B habe ich mich zweimal vertan.

## Karte 4. Wer bewegt die Stelle auf der Timeline?

SZ-11 im Konzert, und die Probe aus SZ-05: Der Techniker springt von 2:10 auf 0:30, und von dort läuft das Stück weiter.

**A, empfohlen: das Programm, mit `playhead`.**

```fuga
(let [k (playhead stueck :run laeuft :to sprung)]
  (output main (texture stueck.video k)))
```

**B: die Timeline läuft selbst**, wie ein Gerät, dem man Befehle schickt.

```fuga
(Timeline stueck :play :at-start …)
(when notfall (send (Hold) -> stueck))
(send (Seek 30.0) -> stueck)
(output main (texture stueck.video))
```

| | A | B |
| --- | --- | --- |
| Notfall | `:run` ist falsch, der Kopf steht | `(send (Hold) -> stueck)`, und später wieder `Play` |
| Probe mit dem Fader | `(let [k (if probe (control fader) lauf)] …)` | in jedem Bild ein `Seek` |
| Sprung auf 0:30 | `:to (Some (seconds 30.0))` | `(send (Seek 30.0) -> stueck)` |
| Timecode vom Ton | `(track stueck.wind tc)` mit der Zeit `tc` vom Gerät | die Timeline bekommt `:clock tc` |
| eine Vorschau zehn Sekunden voraus | `(texture stueck.video (+ k (seconds 10.0)))` | geht nicht, es gibt nur eine Stelle |

**Sätze unter A:** T5, T15, T16. Unter B: „Eine `Timeline` hat eine Stelle, die mit der Show läuft; `Play`, `Hold` und `Seek` bewegen sie.“

**Warum A.** Beim Film hast du so gewählt: „Das Programm, mit einer Zeit“. Eine Timeline ist dann dasselbe mit mehreren Spuren, und Bild, Ton und Licht können nicht auseinanderlaufen, weil sie dieselbe Zahl lesen. **Gegenposition.** B kennt man von QLab und aus jedem Schnittprogramm, und in A muss man einmal verstehen, dass eine Timeline eine Stelle braucht. Der Editor braucht unter A ein `playhead`, das er bewegen kann; findet er im Programm keines, kann er die Spuren nur zeigen.

## Karte 5. Wie läuft ein Teil im Kreis, bis Go kommt?

SZ-11: Von 4:00 bis 4:30 läuft das Stück im Kreis. Go wirkt am Ende des Durchgangs, damit die Musik nicht stolpert.

**A, empfohlen: der Kreis steht auf der Timeline.** `(Loop 4:00 4:30)`, und am Kopf `:leave go`.

**B: das Programm springt selbst zurück**, mit `:to` aus Karte 4. So ähnlich ist es heute: In SZ-11 machen `position`, `teil-bei` und die Island `ablauf` zusammen 30 Zeilen, der größere Teil davon für die zwei Kreise.

| | A | B |
| --- | --- | --- |
| im Text | eine Zeile je Kreis | Abschnitt erkennen, Go merken, am Ende vergleichen, um den Rest versetzt springen |
| Go bei 4:13 | Das Stück läuft bis 4:30 und dann weiter | ebenso, wenn man es richtig schreibt |
| Go bei 2:00, außerhalb | bewirkt nichts (gerechnet) | wie man es schreibt |
| im Editor | eine Klammer über der Spur, die man zieht | nichts zu sehen |

**Sätze unter A:** T17, T18, T19. Unter B entfallen `Loop` und `:leave`.

**Warum A.** Ein Kreis bis Go ist im Theater Alltag; QLab nennt das Verlassen am Ende eines Durchgangs „Devamp“ (`research-showcontrol.md` A9). Und weil der Kreis im Text steht, kann der Host den Sprung später im Voraus planen. **Gegenposition.** Wer sofort hinaus will statt am Ende, nimmt auch unter A `:to`. Der Ton springt im ersten Bau im Takt des Bildes, also bis zu ein Bild zu spät und mit kurzer Blende; auf das Sample genau, wie SZ-11 es verlangt, ist er damit noch nicht. Das gilt für A und für B.

## Karte 6. Wie schreibt man vier Minuten dreißig?

An jedem Key, Clip und Loop steht eine Zeit.

| | A, empfohlen: `4:30` | B: `270.0` | C: `00:04:30:00` |
| --- | --- | --- | --- |
| der Kreis aus SZ-11 | `(Loop 4:00 4:30)` | `(Loop 240.0 270.0)` | `(Loop 00:04:00:00 00:04:30:00)` |
| zwölfeinhalb Sekunden | `0:12.5` | `12.5` | `00:00:12:12` bei 25 Bildern |
| woran man denken muss | In einer `Timeline` heißt `18:30` achtzehn Minuten dreißig, überall sonst halb sieben | umrechnen | wie viele Bilder je Sekunde gemeint sind |

**Sätze unter A:** T2; sie nimmt auch Zahlen in Sekunden an, wie B. Unter B: „Eine Zeit in einer `Timeline` ist eine Zahl in Sekunden.“ Unter C: „… ein Timecode `hh:mm:ss:ff` mit den Bildern aus `:fps`.“

**Warum A.** So steht es auf dem Ablaufzettel. **Gegenposition.** Dasselbe Blatt heißt an zwei Orten Verschiedenes. Ich halte das für erträglich, weil an einem Key niemand eine Uhrzeit erwartet, und eine Uhrzeit wie `8:30` mit einer Ziffer gibt es außerhalb nicht. Eine Schreibweise wie `4m30` wäre überall eindeutig, beträfe aber alle Dauern und gehört nicht in dieses Paket. Der Korpus schreibt C, weil Timecode von einem Tonband kommt; ein Gerät dafür bleibt möglich und liefert dann eine Zeit.

## Karte 7. Was heißt `:ease :out` an einem Key?

Der Titel aus `10-video`: Er blendet von 10 s bis 12 s ein und bis 20 s wieder aus.

```fuga
(Track titel (Key 0:10 0.0) (Key 0:12 1.0 :ease :out) (Key 0:20 0.0))
```

`:out` heißt: erst schnell, am Ende sanft. Die Frage ist, welcher Weg gemeint ist.

| gerechnet | A, empfohlen: der Weg zu diesem Key | B: der Weg von diesem Key weg | C: beide Seiten sanft |
| --- | --- | --- | --- |
| bei 11 s, mitten im Einblenden | 0.75, kommt sanft an | 0.5, gerade Linie | 0.75, kommt sanft an |
| bei 16 s, mitten im Ausblenden | 0.5, gerade Linie | 0.25, fällt schnell und läuft sanft aus | 0.75, löst sich langsam |

**Sätze unter A:** T8. Unter B: „… geht der Wert mit der Kurve von ihm zum nächsten.“ Unter C steht statt der Kurve nur `:ease true`, und die Kurven von beiden Seiten folgen daraus.

**Warum A.** Man liest eine Zeile als „bei 0:12 ist der Titel ganz da, und er kommt sanft an“. **Gegenposition.** In CSS gilt B: „a keyframe's easing function is applied … from the keyframe on which it is specified until the next keyframe“ ([MDN](https://developer.mozilla.org/en/CSS/animation-timing-function)). Wer von dort kommt, liest es falsch herum. After Effects kennt beide Seiten einzeln; das ginge unter A später mit einer zweiten Angabe.

## Karte 8. Zündet eine Marke, über die man springt?

`29-springen`: Bei 2:00 steht die Marke „Sturm“. In der Probe springt jemand von 0:30 auf 2:10.

```fuga
(Marker sturm 2:00)
…
(when (passed? stueck.sturm k) (send (Blitz) -> strobo))
```

| | A, empfohlen: nur, wenn man darüber spielt | B: auch beim Sprung nach vorn | C: das sagt jede Marke selbst |
| --- | --- | --- | --- |
| Sprung von 0:30 auf 2:10 (A gerechnet) | kein Blitz | Blitz im Augenblick des Sprungs, mit allen anderen Marken dazwischen | je nach `:on-jump` |
| Sprung zurück auf 1:55 und weiter | Blitz bei 2:00 | Blitz bei 2:00 | Blitz bei 2:00 |
| Sturmlicht, das ab 2:00 gelten soll | eine Spur, `(Track lage (Key 0:00 (Ruhe)) (Key 2:00 (Sturm)))`; sie stimmt nach jedem Sprung | die Marke schaltet es, und nach dem Sprung zurück bleibt es an | eine Marke mit `:on-jump true` oder eine Spur |

**Sätze unter A:** T20, T21. Unter B entfällt T21 für Sprünge nach vorn. Unter C: „Mit `:on-jump true` zündet eine Marke auch, wenn `k` über sie springt.“

**Warum A.** Blitz, Pyro und Knall sollen in der Probe nicht losgehen, weil jemand am Regler zieht. Was gelten soll, steht in einer Spur und stimmt dann immer, auch rückwärts. **Gegenposition.** Man muss den Unterschied zwischen Marke und Spur kennen. Unity lässt es wie C an jeder Marke wählen („[emit the signal if playback starts after the SignalEmitter time](https://docs.unity3d.com/Packages/com.unity.timeline@1.8/api/UnityEngine.Timeline.SignalEmitter.html)“).

## Kleine Fragen ohne Karte

**Zustände**

- **P1 Von oben nach unten (S10).** Passen zwei Zeilen, gilt die erste im Text. Darum steht `(_ (to (Notfall) :on (Alarm)))` ganz oben: Alarm geht vor. Events zählen vor Zeit und Bedingungen. Zählte die Zeit zuerst und käme Go im selben Bild, in dem die 20 Sekunden um sind, spränge der Abend über Malen hinweg ins Finale.
- **P2 Höchstens ein Wechsel je Bild (S9).** Sonst könnte ein Automat mit `:when` in einem Bild im Kreis laufen.
- **P3 Der erste Tick gehört dem Startwert (S4).** Go öffnet die Show; der innere Automat in Karte 3 B beginnt im selben Bild und darf dieses Go nicht noch einmal nehmen.
- **P4 Zeiten wie im Ablauf (S8, S13).** `:after` rundet und zählt den Rest mit wie `wait` ([[STEP-09]], [[STEP-10]]). Zwei Zustände mit je 0.125 s wechseln gerechnet in den Ticks 7, 15, 22, 30, 37.
- **P5 Zustand hinter `:when` beginnt mit dem Zustand neu (S15).** `(to (Ruhig) :when (> (time-true (= leute 0)) (seconds 10.0)))`: Kommt der Automat nach einer Stunde wieder zu `(Aktiv)`, zählen die zehn Sekunden von vorn. In der Umschreibung ohne diesen Satz fror die Zeit ein, und beim zweiten Mal wechselte er gerechnet schon nach einem Bild.
- **P6 Ein Pfeil auf sich selbst (S14).** `((Aktiv) (to (Aktiv) :on (Tipp)) (to (Ruhig) :after 60.0))` heißt: Jeder Tipp lässt die Minute von vorn beginnen. Eine Bedingung wie `(_ (to (Zu) :when (not offen)))` täte das in jedem Bild; darum trifft sie in `(Zu)` nicht zu.
- **P7 Die Zeit im Zustand lesen (S17).** Das Bild braucht dieselbe Zeit wie der Automat, etwa für die Glut im Intro. `(state-time betrieb)` gibt sie; mit `back-to` läuft sie nach der Pause weiter. `(since-enter)` in einem Zweig des `match` begänne dort bei null.
- **P8 Ein Kasten ohne Pfeil (S18).** Führt zu einem Zustand kein Weg, ist das im Text leicht zu übersehen. `check` gibt einen Hinweis und keinen Fehler, denn halb fertige Programme sind erlaubt.
- **P9 Etwas einmal tun beim Wechsel.** Dafür gibt es schon `(when (became? betrieb (Notfall)) (send …))`; mit Karte 2 A sieht `became?` jeden Zustand. Eine Angabe an der Zeile, die etwas sendet, schlage ich nicht vor: Dann stünde an zwei Stellen, was geschieht.
- **P10 Die Namen.** `states`, weil es Zustände aufzählt und nicht nach Informatik klingt; `to` liest sich als Pfeil. Großgeschriebene Köpfe wie `StateMachine` sind Deklarationen (`kern.md` 1.4), und das hier ist ein Ausdruck.

**Timeline**

- **P11 Zwischen zwei Keys gerade, bei anderen Werten in Stufen (T7).** Zahlen, Vektoren und Farben gehen gerade, wie bei einer Animation ([[ANIM-10]], [[ANIM-11]]). Ein Enum springt am Key: `(Track teil (Key 0:00 (Vorlauf)) (Key 0:20 (Haupt)))` ersetzt `teil-bei` aus SZ-11.
- **P12 Vor dem ersten und nach dem letzten Key gilt dessen Wert (T6).** Wie bei [[ANIM-12]].
- **P13 Eine Timeline hat keine Länge.** `:length` aus dem Korpus entfällt: Nach dem letzten Key bleibt alles stehen, und der Kopf läuft weiter. Wer am Ende schwarz will, schreibt es als Spur oder mit `xfade` wie in SZ-11.
- **P14 Wer später im Text steht, liegt oben (T12).** So wie `(over a b)` b über a legt.
- **P15 Ein Clip ohne `:until` läuft bis zum nächsten seiner Spur (T10),** der letzte für immer; ein kürzerer Film steht dann auf seinem letzten Bild (FILE-04, Pull Request 423). Zum Überblenden gibt man dem ersten ein `:until`, wie in SZ-11.
- **P16 Ohne Stelle gilt die Zeit seit dem Start (T5).** `(texture stueck.video)` läuft mit der Show, wie `(texture film)`.
- **P17 Was als Sprung zählt (T21).** Mehr als vier Ticks auf einmal, oder rückwärts. Zieht jemand den Fader langsam über eine Marke, zündet sie also. Wer das in der Probe nicht will, schreibt `(and (not probe) (passed? stueck.sturm k))`.
- **P18 Eine Marke am Anfang eines Kreises zündet bei jedem Durchgang (T21),** gerechnet. Eine Marke weniger als ein Bild vor dem Ende eines Kreises kann er überspringen; sie gehört dann an den Anfang.
- **P19 Die Namen.** `Timeline`, `Track`, `Key`, `Clip` und `Marker` stehen so im Korpus. `Loop` ist ein Teil der Deklaration und keine Form; `kern.md` K3 hat `loop` als Form gestrichen, und dabei bleibt es. `playhead`, weil `play` nach „jetzt abspielen“ klingt und `time-of` nicht sagt, dass sich etwas bewegt. Spuren liest man mit Punkt, `stueck.wind`, so wie Pull Request 403 `saal.licht` schreibt.

## Folgerungen ohne eigenen Satz

- **Z1 Ein Automat in einem Zweig macht Pause.** Gerechnet: Nach drei von sechs Ticks läuft der Zweig fünf Ticks nicht; danach fehlen noch drei.
- **Z2 Je Element ein Automat.** Im `for-each` hat jedes Element seinen eigenen (gerechnet). `15-strich-leben` kommt damit ohne Umweg aus.
- **Z3 Von vorn beginnt er mit `reset-when`,** wie jeder Zustand ([[RESET-02]]).
- **Z4 In einem `every-when`** darf ein `states` keine Events lesen; das ist `E-TAKT-01` wie überall dort.
- **Z5 Neustart.** Mit `:resume true` steht der Automat im selben Zustand mit derselben Zeit und der Kopf an derselben Stelle ([[STORE-23]]).
- **Z6 Einen Key im laufenden Stück verschieben** ändert nur eine Zahl. Der Kopf steht, wo er stand, und die Spur gilt sofort.
- **Z7 Eine Simulation weiß nichts vom Sprung.** Die Funken aus SZ-11 beginnen neu, wenn das Programm es sagt: `(reset-when (< k (prev k k)) …)`. Mehr dazu steht unter „Nicht in diesem Paket“.
- **Z8 Mehrere Timelines und mehrere Köpfe** sind erlaubt, auch zwei Köpfe auf einer Timeline.
- **Z9 Zwei Islands mit demselben Stück** führen zwei Köpfe und können ein Bild auseinanderliegen. Eine Island führt den Kopf und schickt `k` über einen Port.

## Beispiele zu den Sätzen

`n` zählt die Ticks ab 0, 60 je Sekunde; Zustände `(A)`, `(B)`, `(C)`. „3: B“ heißt: Ab Tick 3 gilt B.

| Satz | Programm | Ergebnis | |
| --- | --- | --- | --- |
| S1 | `(states (A))` | `E-FORM-03` | Hand |
| S1 | `(let [states 1] states)` | `E-NAME-04` | Hand |
| S2 | `(to (A))` außerhalb | `to` ist ein Name wie jeder andere, hier `E-NAME-01` | Hand |
| S3 | `(states (A) ((A) (to 3 :when true)))` | `E-TYP-09` | Hand |
| S4 | `(states (A) ((A) (to (B) :when true)))` | 0: A; 1: B | gerechnet |
| S5, S6 | `(states (A) ((A) (to (B) :after 0.1 :when (>= n 10))))` | 10: B | gerechnet |
| S6 | `(to (B))` ohne Angabe, `(to (B) :on (Go) :after 1.0)` | `E-FORM-03` | Hand |
| S7 | `(states (A) :events e (_ (to x :on (Zeige x))))`, in Tick 4 `(Zeige (C))`, in Tick 7 `(Zeige (B))` | 4: C; 7: B | gerechnet |
| S8 | `(states (A) ((A) (to (B) :after 0.2)) ((B) (to (A) :after 0.2)))` | 12: B; 24: A; 36: B | gerechnet |
| S9 | `(states (A) ((A) (to (B) :when (>= n 3))) ((B) (to (C) :when (>= n 3))))` | 3: B; 4: C | gerechnet |
| S10 | `(states (A) ((A) (to (B) :when (= n 3)) (to (C) :when (= n 3))))` | 3: B | gerechnet |
| S11 | Karte 2 A; und drei `(Tipp)` in Tick 4 bei A → B → C → A | 4: B; 5: C; 6: A | gerechnet |
| S12 | `(Weiter)` in SZ-07, während die Show läuft | nichts | Hand |
| S13 | wie S8 mit 0.125 | 7, 15, 22, 30, 37 | gerechnet |
| S14 | `((B) (to (B) :on (Tipp)) (to (A) :after 0.1))`, B ab Tick 4, Tipp in Tick 8 | 14: A, nicht 10 | gerechnet |
| S15 | das Foyer auf Karte 1, `(Aktiv)` zum zweiten Mal | die zehn Sekunden zählen von vorn | Hand |
| S16 | Karte 3 A | Malen in Tick 42 | gerechnet |
| S16 | `(states (C) :events e ((C) (back-to (B) :on (Tipp)) (to (A) :after 0.1)))`, Tipp in Tick 4 | bleibt C; 6: A | gerechnet |
| S17 | `(state-time betrieb)` auf Karte 3 A, im letzten Tick vor und im ersten nach der Pause | 6 Ticks und 7 Ticks | gerechnet |
| S17 | `(state-time (+ 1 2))` | `E-AUTOMAT-01` | Hand |
| S18 | `(defenum Z (A) (B) (C))` und `(states (A) ((A) (to (B) :when c)))` | `W-HINWEIS-29` an `(C)` | Hand |
| S19 | `states` im Delegate von `generate` | `E-AUTOMAT-02` | Hand |
| T1 | zwei Spuren `wind` in einer Timeline | `E-NAME-02` | Hand |
| T2 | `(Key 1:02:00 0.0)`, `(Key 0:12.5 0.0)`, `(Key 12.5 0.0)` | bei 3720 s, 12,5 s und 12,5 s | Hand |
| T2 | `(Key 1:75 0.0)` | `E-TIMELINE-01` | Hand |
| T3 | `(Track w (Key 2:00 1.0) (Key 0:20 0.0))` | `E-TIMELINE-01` | Hand |
| T4 | `(Track w (Key 0:00 1.0) (Key 0:10 (A)))` | `E-TYP-09` | Hand |
| T5, T6 | `titel` von Karte 7 bei 5 s und bei 22 s | 0.0 und 0.0 | gerechnet |
| T7 | `(Track w (Key 0:02 0.0) (Key 0:04 1.0) …)` bei 2,5 s, 3 s, 3,5 s | 0.25, 0.5, 0.75 | gerechnet |
| T8 | Karte 7 A | 0.4375 bei 10,5 s, 0.75 bei 11 s, 0.9375 bei 11,5 s | gerechnet |
| T9 | `(Key 0:04 1.0) (Key 0:04 5.0)` bei 3,5 s und 4 s | 0.75 und 5.0 | gerechnet |
| T10, T11 | `(Track v (Clip a 0:01) (Clip b 0:04 :until 0:06) (Clip c 0:08))` | a von 1 s bis vor 4 s, b bis vor 6 s, dann nichts, c ab 8 s; bei 3 s steht a bei seiner Sekunde 2 | gerechnet |
| T12, T14 | SZ-11 bei 0:29 | `intro` ganz, darüber `wellen` zu 0.5 | gerechnet |
| T13 | `(audio stueck.ton k)` bei 0:10 in SZ-11 | still | Hand |
| T15 | `:run` in den Ticks 6 bis 8 falsch | der Kopf steht drei Ticks | gerechnet |
| T16 | `:to (Some (seconds 20.0))` in dem Tick nach 16,0 s | 20,0 s, danach weiter | gerechnet |
| T17 | SZ-11 bei Show-Zeit 0:20 und 4:50 | 0:00 und 4:00 | gerechnet |
| T18 | Go bei 0:33 | bei 0:40 geht es über 0:20 weiter | gerechnet |
| T19 | `(Loop 0:00 0:20) (Loop 0:10 0:30)` | `E-TIMELINE-01` | Hand |
| T20 | `(Marker blitz 0:12)`, der Kopf spielt darüber | einmal wahr, im Tick bei 12,0 s | gerechnet |
| T21 | Sprung von 0:59 auf 3:03 über eine Marke bei 2:00 | falsch | gerechnet |
| T21 | Marke am Anfang eines Kreises | wahr bei jedem Durchgang | gerechnet |
| T22 | `(track stueck.wnd k)` | `E-TIMELINE-02` | Hand |

## Zusagen

- [[ZS-10]] und [[ZS-29]] halten: Ein `states` hält seinen Zustand, dessen Zeit, die wartenden Events und je `back-to` einen Zustand mit seiner Zeit; ein `playhead` hält eine Stelle und ob Go in diesem Durchgang kam. Beide rechnen nur mit `tick-dt` und dem, was der Tick liest. Eine Spur hält nichts.
- [[ZS-20]] bis [[ZS-24]]: Unter `(every-when true p)`, `(reset-when false p)`, `(let [w p] w)`, `(if true p p)` und als `v` in `(let [v p] (prev v s))` läuft beides in denselben Ticks mit demselben `tick-dt`. Ein `states` mit `:events` steht nicht in einem `every-when`; diese Programme nimmt ZS-20 aus.
- [[ZS-26]] bis [[ZS-28]] halten: Der Zustand ist eine Zelle, die der Swap wie jede andere über ihre Bindung findet ([[SWAP-18]]).
- [[ZS-30]] hält: Beide sind Zustand und laufen mit ihrem Kontext.
- [[ZS-19]] und [[ZS-25]]: Ein Event liest nach wie vor genau ein Tick; was wartet, wartet in der Zelle des Automaten und nicht im Port.

Eine neue Zusage schlage ich nicht vor. Der Bau vergleicht stattdessen kleine Automaten mit ihrer Umschreibung, wie bei den Abläufen.

## Wie es im Graph aussieht

Ein `states` ist ein Knoten, den man aufklappt. Innen steht ein Kasten je Zustand und ein Pfeil je Zeile, beschriftet mit dem, was hinter dem Ziel steht. Der geltende Kasten ist hell und zeigt seine Zeit; ein Pfeil leuchtet kurz auf, wenn er genommen wird. Zeilen unter `_` und `(Show _)` zeichnet er als einen Pfeil vom Rand, nicht als sieben. Gesten: Einen Pfeil ziehen schreibt `(to (Ziel) :when _)` mit einem Loch, bis man sagt, wodurch. Eine `Timeline` klappt zu ihren Spuren auf, mit einem Strich je `playhead`. Das ist eine Vorgabe für das Werkzeug, keine Regel über Fuga; der Editor dafür kommt nach der ersten Version, und bis dahin genügt der Text.

## Nicht in diesem Paket

- Was eine Simulation nach einem Sprung tut (`on-seek`, `:preroll`, `:replay`; N29.1, N29.2). In SZ-05 sollen die Funken nach dem Sprung aussehen, als liefen sie schon länger. Das betrifft auch Neustart und Nachzügler und bleibt bei NI.
- Cue-Listen, Presets, Öffnungszeiten (`Schedule`) und wer gewinnt, wenn Timeline und Mensch denselben Regler bewegen (NK). Eine Spur ist hier ein Wert, den das Programm liest; einen Regler bewegt sie nicht.
- Einen Regler oder Strich in eine Spur aufnehmen.
- Griffe an den Kurven. Eine Spur aus Zahlen lässt sich ohne Bruch zu einer Animation mit Griffen erweitern ([[ANIM-06]]).
- Takte und Schläge an einer Timeline, und ein Gerät für Timecode.
- Ton, der auf das Sample genau springt, auch über mehrere Islands (SZ-11). Das bleibt vorerst bei der Schreibweise, die SZ-11 heute hat.
- Einen Zustand von Hand erzwingen oder den Kopf im Werkzeug ziehen: Das braucht ein Werkzeug, das in Zellen schreibt.

## Wortlaut der neuen Sätze

Unter der jeweiligen Empfehlung. In Klammern die Karte oder der Punkt. Sätze, die zwei Dinge sagen, werden beim Bau zwei Regeln.

**Zustände**

- **S1** (R1) „`states` ist eine Kernform, `(states start :events e gruppe …)`, mit mindestens einer Gruppe; `:events e` darf fehlen.“
- **S2** (R1) „Eine Gruppe ist ein Muster und dahinter mindestens eine Zeile, `(to ziel …)` oder `(back-to muster …)`; `to` und `back-to` haben ihre Bedeutung nur dort.“
- **S3** (Karte 1) „Der Wert eines `states` ist der Zustand, der gerade gilt; `start` und jedes Ziel haben denselben Typ, ein Enum, sonst ist es der Fehler zweier Zweige eines `if`.“
- **S4** (P3) „Ein `states` ist Zustand seines Kontexts; in dem Tick, in dem dieser Zustand beginnt, gilt `start`, keine Zeile trifft zu, und die Events dieses Ticks sind verbraucht.“
- **S5** (Karte 1) „Eine Zeile trifft zu, wenn das Muster ihrer Gruppe auf den Zustand passt und alles zutrifft, was hinter ihrem Ziel steht.“
- **S6** (Karte 1) „Hinter dem Ziel steht mindestens eines von `:on m`, `:after t` und `:when c`, jedes höchstens einmal und `:on` nicht neben `:after`; sonst ist es `E-FORM-03`.“
- **S7** (Karte 1) „`:on m` trifft zu, wenn ein Event aus `e` auf das Muster `m` passt; was `m` und das Muster der Gruppe binden, gilt im Ziel und hinter `:when` und `:after` dieser Zeile.“
- **S8** (P4) „`:after t` trifft ab dem ersten Tick zu, in dem ein `(wait t)` geendet hätte, das mit dem Zustand begann.“
- **S9** (P2) „Trifft eine Zeile zu, gilt in demselben Tick ihr Ziel; in einem Tick wechselt der Zustand höchstens einmal.“
- **S10** (P1) „Zuerst zählen die Events in ihrer Folge, dann die Zeilen ohne `:on`; von mehreren Zeilen, die zutreffen, gilt die erste im Text.“
- **S11** (Karte 2) „Events, die hinter dem stehen, das den Zustand gewechselt hat, warten auf den nächsten Tick und stehen dort vor den neuen.“
- **S12** (Karte 2) „Ein Event, auf das keine Zeile passt, ist verbraucht.“
- **S13** (P4) „Mit einem Wechsel beginnt die Zeit des neuen Zustands; war es eine Zeile mit `:after`, an dem Zeitpunkt, an dem ihre Zeit ablief, höchstens ein `tick-dt` vor dem Tick.“
- **S14** (P6) „Eine Zeile mit `:on` oder `:after`, deren Ziel der Zustand ist, der schon gilt, lässt nur seine Zeit von vorn beginnen; eine, hinter der nur `:when` steht, trifft dann nicht zu.“
- **S15** (P5) „Was hinter `:when` und `:after` steht, rechnet in jedem Tick, in dem das Muster der Gruppe passt; Zustand darin beginnt neu, wenn es wieder passt.“
- **S16** (Karte 3) „`(back-to m …)` führt zu dem letzten Zustand, auf den `m` passte, und dessen Zeit geht dort weiter, wo sie stand; gab es keinen, trifft die Zeile nicht zu.“
- **S17** (P7) „`(state-time x)` ist die Zeit seit dem Beginn des Zustands von `x`, eine `Duration`; `x` ist ein Name, den ein `let` an ein `states` bindet, sonst ist es `E-AUTOMAT-01`.“
- **S18** (P8) „Führt zu einem Fall des Enums weder `start` noch eine Zeile, gibt `check` den Hinweis `W-HINWEIS-29`.“
- **S19** (R1) „Ein `states` in einem GPU-Körper ist `E-AUTOMAT-02`.“

**Timeline**

- **T1** (Karte 4) „`(Timeline name teil …)` ist eine Deklaration; ein Teil ist ein `Track`, ein `Loop` oder ein `Marker`, und `Track` und `Marker` haben in ihr verschiedene Namen.“
- **T2** (Karte 6) „In einer `Timeline` ist `m:ss` oder `h:mm:ss`, auch mit Bruchteilen der Sekunde, eine Zeit ab ihrem Anfang, und eine Zahl ist eine in Sekunden.“
- **T3** (P11) „Ein `Track` besteht aus mindestens einem `(Key zeit wert)` oder aus mindestens einem `(Clip quelle zeit)`, und ihre Zeiten nehmen im Text nicht ab; sonst ist es `E-TIMELINE-01`.“
- **T4** (P11) „Alle Werte der `Key` eines `Track` haben einen Typ und sind umgebungsfrei.“
- **T5** (Karte 4, P16) „`(track t.s k)` ist der Wert der Spur `s` an der Stelle `k`, einer `Duration`; ohne `k` gilt die Zeit, die `now` seit dem Beginn der Show zählt.“
- **T6** (P12) „Vor dem ersten `Key` gilt sein Wert, nach dem letzten der des letzten.“
- **T7** (P11) „Zwischen zwei `Key` geht ein Wert aus `Float`, Vektoren und `Color` in einer geraden Linie vom ersten zum zweiten; jeder andere bleibt bis zum zweiten der des ersten.“
- **T8** (Karte 7) „Mit `:ease :in`, `:out` oder `:in-out` an einem `Key` geht der Wert statt in einer geraden Linie mit der Kurve `ease-in`, `ease-out` oder `ease-in-out` auf ihn zu.“
- **T9** (P11) „Haben zwei `Key` dieselbe Zeit, gilt dort der spätere im Text.“
- **T10** (P15) „Ein `Clip` gilt ab seiner Zeit bis vor `:until`, ohne `:until` bis zum nächsten `Clip` seiner Spur, der letzte ohne Ende.“
- **T11** (Karte 4) „Die Zeit seiner Quelle ist `k` minus die Zeit des `Clip`, plus `:from`, wo es steht.“
- **T12** (P14) „`(texture t.s k)` legt die Bilder der `Clip`, die an `k` gelten, übereinander, den späteren im Text nach oben; gilt keiner, ist es durchsichtig.“
- **T13** (P14) „`(audio t.s k)` ist die Summe ihrer Töne; gilt keiner, ist es still.“
- **T14** (P14) „`:fade-in n` und `:fade-out n` blenden einen `Clip` in seinen ersten oder letzten n Sekunden ein oder aus, ein Bild in seiner Deckkraft, einen Ton in seiner Lautstärke.“
- **T15** (Karte 4) „`(playhead t :run c)` ist eine Stelle auf der Timeline `t`: im ersten Tick 0, danach die des vorigen Ticks und, wenn `c` wahr ist, `tick-dt` dazu; ohne `:run` läuft sie immer.“
- **T16** (Karte 4) „Ist der Wert hinter `:to` ein `(Some x)`, ist die Stelle in diesem Tick `x`.“
- **T17** (Karte 5) „Erreicht der Kopf das Ende eines `Loop`, in dem er stand, steht er um so viel hinter dessen Anfang, wie er über das Ende hinaus wäre.“
- **T18** (Karte 5) „War der Wert hinter `:leave` in einem Tick dieses Durchgangs wahr, geht der Kopf am Ende des `Loop` weiter.“
- **T19** (Karte 5) „Jeder `Loop` endet nach seinem Anfang, und zwei `Loop` einer Timeline überlappen nicht; sonst ist es `E-TIMELINE-01`.“
- **T20** (Karte 8) „`(passed? t.m k)` ist in einem Tick wahr, in dem die Marke `m` hinter der Stelle des vorigen Ticks und nicht hinter `k` liegt.“
- **T21** (Karte 8, P17) „Ist `k` kleiner als im vorigen Tick oder um mehr als vier `tick-dt` größer, und im ersten Tick, zählt statt der Stelle des vorigen Ticks die, die ein `tick-dt` vor `k` liegt.“
- **T22** (Karte 4) „Nennt `track`, `playhead` oder `passed?` keinen Teil einer `Timeline`, den es lesen kann, meldet der Prüfer `E-TIMELINE-02`.“

## Was der Bau ändert

Auf Johannes' Wort. Ein Kapitel `94-states` mit den Regeln `STATES-01` ff. aus S1 bis S19, ein Kapitel `95-timeline` mit `LINE-01` ff. aus T1 bis T22, beide Formen im Prüfer und im Modell, die Umschreibung von `states` als zweite Rechnung in einem Treiber, und ADR-0145. Vorher auf `main` sein müssen Pull Request 537 (darin `time-true`, `became?`, `ease-out`, Filme und Töne an einer Zeit). Im Korpus ändern sich `03-foyer`, `10-video`, `29-springen`, SZ-05, SZ-07 und SZ-11; [[FN-25]] zeigt an einer `StateMachine`, wo ein `fn` liest, und bekommt ein anderes Beispiel, wenn du Karte 1 A wählst. In der Engine kommt beides nach der Sprache, der Editor nach der ersten Version.

## Karten

Die acht Karten kommen eine nach der anderen, in der Reihenfolge von oben. Unter Karte 1 B entfallen 2 und 3. Die Antworten stehen dann als Nachtrag unten und im Text des Pull Requests.
