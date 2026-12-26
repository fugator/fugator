# Zustände und Timeline: Fragen zum Entscheiden

Paket Zustände und Timeline, [Issue #546](https://github.com/fugator/fugator/issues/546). Stand vor der ersten Karte: 23.12.2026, geprüft an `main` bei f62532b5. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Eine Show hat Zustände: Aus, Standby, Show, Pause, Notfall. Heute stecken die Wege zwischen ihnen in geschachtelten `match`, verteilt auf drei Operatoren. Ich empfehle eine Form, `(states …)`, in der jede Zeile ein Pfeil ist. Dann zeigt der Graph das Diagramm, und wer einen Pfeil zieht, schreibt eine Zeile.
2. Ein Stück hat eine Timeline: Spuren aus Werten, Filmen und Tönen über der Zeit. Ich empfehle eine Deklaration `(Timeline …)`, deren Spuren das Programm an einer Stelle liest, die es selbst bestimmt, so wie es einem Film seine Zeit gibt.
3. Den Automaten von SZ-07 und die Timeline von SZ-11 habe ich in der neuen Schreibweise gerechnet. Der Automat braucht 95 statt 174 Wörter, das ganze Programm 356 statt 425. SZ-11 braucht 294 statt 540; dafür springt der Ton in der kurzen Fassung nur auf ein Bild genau und nicht auf das Sample.
4. Neun Karten: drei zu den Zuständen, sechs zur Timeline. Gebaut wird erst auf dein Wort.

## Worum es geht

**Auftrag.** Johannes hat am 23.12.2026 um 22:17:22 UTC geschrieben: „Graphs und Fragen für Timeline und State Machine vorbereiten“. Dieses Dokument sind die Fragen. Den Graph zeichnet ein anderes Issue ([#544](https://github.com/fugator/fugator/issues/544)).

**Woher die Lücke kommt.** `03-foyer` schreibt eine `StateMachine`, `15-strich-leben` und `16-abend` wünschen sich eine im Kommentar, und vier Programme schreiben eine `Timeline` (`10-video`, `29-springen`, SZ-05, SZ-11), ohne dass jemand gesagt hat, was sie bedeuten. `korpus/befunde.md` gibt die Timeline an die offene Gruppe NI (N29.1 bis N29.6) und die `StateMachine` an NK (S6, H9). Der Entwurf `blueprint-v4.md` sah für beides Editoren vor, den für die Timeline nach der ersten Version.

**Was entschieden ist** und hier nicht zur Wahl steht:

- Ein Zustand ist ein Wert eines Enums, und wer ihn liest, schreibt `match` oder, mit Blende, `xfade` ([[MATCH-11]]).
- Ein Ablauf „tu das, warte, tu das“ ist `(sequence …)` ([[STEP-01]]). Dazu sagt ADR-0134 unter Z10: „Ein Zustandsautomat bleibt ein `match` auf einem Enum. Ein Rat, keine Regel.“ Karte 1 fragt, ob dieser Rat bleibt.
- `kern.md` 7 Nr. 4: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island und hängt nie an der Zeit einer Timeline.“ Eine Simulation läuft also gleich schnell weiter, wenn jemand die Timeline zieht.
- In einem Zweig, der nicht läuft, steht der Zustand still ([[PREV-03]]). Für das, was hinter `:when` steht, schlage ich eine Ausnahme vor (R8).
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
        ((Show (Finale)) (to (Standby) :on (Go)) (to (Standby) :when (ended? musik (state-time))))
        ((Show _)        (to (Pause) :on (Anhalten)) (to (Standby) :on (Stop)))
        ((Pause)         (back-to (Show _) :on (Weiter)) (to (Standby) :on (Stop)))
        ((Notfall)       (to (Standby) :on (Entwarnung))))
      licht (match betrieb ((Show _) 0.0) ((Pause) 0.3) ((Notfall) 1.0) (_ 0.8))]
  …)
```

Jede Zeile sagt: In welchem Zustand, wohin, und wodurch. `_` heißt „von überall“, `(Show _)` „aus jedem Akt“. `(state-time)` ist die Zeit, die der geltende Zustand schon dauert; sie sagt hier, ob die Musik des Finales zu Ende ist (`ended?`, Pull Request 423). Was in einem Zustand zu sehen ist, steht wie heute in einem `match` daneben.

In SZ-07 läuft der Automat in der Island `ablauf`, und `main` malt. Heute reist die Zeit des Akts im Payload mit, `(Show (l Lauf))`. In der neuen Fassung bekommt `ablauf` dafür einen Port, `(send (state-time betrieb) -> zeit)`, und einen zweiten für „die Show beginnt von vorn“ (Karte 2). Beide sind in den 356 Wörtern mitgezählt.

Im Graph ist das ein Kasten je Zustand und ein Pfeil je Zeile:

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

Das passt auf einen Tick genau zur Tabelle in SZ-11, bis auf drei Zeilen:

- **4:50.** SZ-11 verlangt „der Ton auf das Sample genau und ohne Lücke“. Hier folgt der Ton der Stelle, die im Takt des Bildes springt; er kann bis zu ein Bild lang falsch liegen und blendet kurz. Wer es auf das Sample braucht, bleibt bei den drei Islands, die SZ-11 heute hat.
- **5:49,5 und 5:50.** In SZ-11 zählt ein Go erst, wenn es eine Sekunde vor dem Ende kommt, weil sich drei Islands auf den Sprung einigen müssen. Hier liest alles einen Kopf, und die Sekunde entfällt. Wer sie will, schreibt `:leave (and go (< (prev k (seconds 0.0)) (seconds 269.0)))`.

Zustände und Timeline greifen ineinander: `laeuft` kommt aus einem kleinen `states` mit Notfall und Entwarnung.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, gezeigt an einem Programm eines Szenarios oder des Korpus (ADR-0079 Satz 1).

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Eine eigene Form für Zustände? | SZ-07, der Abend | A: 12 Zeilen, ein Pfeil je Zeile. B: 26 Zeilen in drei Operatoren. C: eine Deklaration neben dem Programm | Z10 in ADR-0134, „Ein Rat, keine Regel.“; `kern.md` 1.4; B2 in `befunde.md` (R2, R9) |
| 2 | Zwei Befehle in derselben Nachricht? | SZ-07, 20:15 Uhr | A: Die Show beginnt von vorn. B: Das Intro beginnt mit der alten Glut. C: Die Bühne bleibt im Standby stehen | `kern.md` 5.1, [[PREV-13]], [[STEP-46]]: Events leben einen Tick (R7) |
| 3 | Weiter nach der Pause? | SZ-07, Pause im Intro | A: eine Zeile, das Intro dauert zusammen 20 s. B: ein zweiter Automat. C: Das Intro dauert noch einmal 20 s | keiner; Befund H3 |
| 4 | Wer bewegt die Stelle auf der Timeline? | SZ-11 und die Probe aus SZ-05 | A: `playhead` im Programm. B: Die Timeline läuft selbst und nimmt Befehle an | B2 in `befunde.md` (R9) |
| 5 | Wie läuft ein Teil im Kreis, bis Go kommt? | SZ-11, 4:00 bis 4:30 | A: `(Loop 4:00 4:30)` auf der Timeline. B: ein Operator von acht Zeilen und ein Aufruf je Kreis | keiner; Befund 11.4 |
| 6 | Wie lange läuft ein Clip, an dem kein Ende steht? | `10-video`, bei 0:45 | A: Der zweite Film blendet über den ersten. B: Er blendet aus dem Schwarz auf. C: Bei 3:00 kommt der erste wieder | keiner |
| 7 | Wie schreibt man vier Minuten dreißig? | SZ-11 | A: `4:30`, aber nur in der Timeline. B: `270.0`. C: `00:04:30:00` | [[READ-20]]; `TIME-27` in Pull Request 423 (R6) |
| 8 | Was heißt `:ease :out` an einem Key? | `10-video`, der Titel | Bei 11 s ist der Titel zu 75 % oder zu 50 % da, bei 16 s zu 50 %, 25 % oder 75 % | keiner |
| 9 | Zündet eine Marke, über die man springt? | `29-springen`, Sprung von 0:30 auf 2:10 | A: nein. B: Der Sturm bei 2:00 zündet in der Probe. C: steht an jeder Marke | keiner; Befund N29.4 |

Ohne Karte bleiben die Wurzeln und Konflikte R1 bis R9, die kleinen Fragen P1 bis P18 und die Folgerungen Z1 bis Z9. Der Merge des Pull Requests beantwortet sie, und die Entscheidung nennt jede einzeln (ADR-0047 Satz 4).

An einer zweifle ich, ob man sie nicht doch spürt: P5, was hinter `:when` steht, wenn ein Zustand wiederkommt. Das Foyer aus `03-foyer` läuft gerechnet unter beiden Antworten gleich, und ein anderes Programm mit so einer Bedingung gibt es nicht. Ein kleiner Umbau am Foyer trennt sie aber deutlich; er steht bei P5. Willst du eine Karte, sag es.

## Wurzeln und Konflikte

**R1. `states` wird eine Kernform, die neunzehnte.** [[LET-10]] zählt siebzehn auf, `sequence` war die achtzehnte (ADR-0134, [[STEP-01]]). Rechnen lässt sich ein Automat auch als Umschreibung; so habe ich gerechnet. Aber mit der Umschreibung ist die Island von SZ-07 fünfmal so lang (601 statt 120 Wörter), und der Graph soll die Pfeile sehen und nicht ihre Umschreibung. Ein Programm darf den Namen dann nicht binden (`E-NAME-04`). `to` und `back-to` bedeuten nur in einem `states` etwas, so wie `wait` nur in einem Ablauf.

**R2. Der Rat Z10 (Karte 1).** Unter A gilt er nicht mehr, und ADR-0145 sagt das. Verletzt wird keine Regel: Z10 war ausdrücklich keine. Ein `match` auf dem eigenen `prev` bleibt erlaubt.

**R3. `sequence` und `states` nebeneinander.** Beide haben als Wert, was gerade gilt. Ein Ablauf ist eine Straße: Es geht der Reihe nach, und man bricht ihn mit `reset-when` ab. Ein Automat ist eine Kreuzung: Wohin es geht, hängt davon ab, was kommt. Wo Alarm und Stop von überall kommen, ist es ein Automat. Eine Regel, wann man was nimmt, schlage ich nicht vor.

**R4. „Alle sind Daten“ im Entwurf.** `blueprint-v4.md` sagt über Zustandsgraph und Zeitachse: „Alle sind Daten, keine Expander: Ihr Inhalt liegt in Werte-Slots, ein Edit ist eine Wertänderung im Journal, kein Strukturdelta.“ Das ist ein Entwurf und nicht entschieden. Hier steht beides im Text des Programms. Einen Key zu verschieben ändert eine Zahl, also ein Wert-Literal, und kein Zustand geht verloren ([[SWAP-02]]). Ein neuer Pfeil ändert den Code, aber keine Zelle. Gerechnet an einer Ampel: Mitten in Rot kommt ein Pfeil dazu, und Rot läuft mit seiner Zeit weiter.

**R5. Ein neuer Zustand im laufenden Programm.** Zieht man im Graph einen neuen Kasten auf, bekommt das Enum einen Fall mehr. Dort hält das Modell heute an (Kasten `shapes` in [[69-swap]]). E17 Regel 7 in `korpus/befunde.md` sagt „neuer Fall folgenlos“, ist aber als vorläufig angenommen. Das Paket braucht diesen Satz und entscheidet ihn nicht; bis er entschieden ist, beginnt ein solcher Automat nach dem Swap erst mit einer Antwort auf E17.

**R6. `4:30` neben `18:30` (Karte 7).** In Pull Request 423 sagt `TIME-27`: „Ein Blatt `hh:mm` oder `hh:mm:ss` ist eine `TimeOfDay`, wenn es diese Uhrzeit gibt.“ Eine Ausnahme für Deklarationen kennt der Satz nicht, und [[READ-20]] nimmt Uhrzeiten seitdem aus. Unter A wird T2 diese Ausnahme: In einer `Timeline` heißt `18:30` achtzehn Minuten dreißig. READ-20 zeigt außerdem `(Timeline stueck (Track title-opacity (Key 00:00:10:00 0.0)))` als Programm ohne Befund; unter A und B wird das `E-TIMELINE-01`, und das Beispiel bekommt eine andere Zeit.

**R7. Events, die einen Tick warten (Karte 2).** `kern.md` 5.1 sagt, Events leben einen Tick. Darum sind ein `prev` über Events ([[PREV-13]]) und ein Name, der sie in einem Ablauf hält ([[STEP-46]]), `E-ZUSTAND-01`. S11 ist eine Ausnahme: Ein `states` hebt die Events auf, die hinter dem stehen, das den Zustand gewechselt hat. Sehen kann das Programm sie nicht; sie sind Teil des Automaten.

**R8. Was hinter `:when` steht, friert nicht ein (P5).** [[PREV-03]] sagt von Zustand in einem Kontext, der nicht läuft: „sonst friert er ein“. S15 lässt ihn stattdessen neu beginnen, wenn das Muster wieder passt. Bei den Abläufen hast du dieselbe Ausnahme gewählt, „Ja, jeder Schritt beginnt neu (A)“ (ADR-0134 Karte 6, [[STEP-18]]).

**R9. Zustand im Programm statt im Host (Karten 1 und 4).** B2 in `befunde.md` (angenommen, von `nd-abschluss.md` übernommen) zählt den „Zustand einer State Machine“ und den „Transport einer Timeline (Start, Pause, Rate)“ zum Zustand der Show-Engine, und der ist immer exakt. `kern.md` 1.4 nennt Deklarationen wie `StateMachine` Sache des Hosts, und [[FN-25]] zeigt `(run Modus …)`. Unter A sind beide gewöhnliche Zellen einer Island: Ein Swap findet sie über ihre Bindung und fragt, wenn er sie verlöre, und wer sie über einen Neustart retten will, schreibt `:resume true` an die Island, wie SZ-07. ADR-0145 nimmt die zwei Stellen aus B2 heraus. Dafür kann ein Automat je Element laufen und alles lesen, was in seiner Island steht.

Die Marken aus N29.4 sind kein Konflikt mehr: Der Befund verlangt zwei Arten, `:state` und `:trigger`. Unter Karte 9 A gibt es sie als zwei Dinge. Was nach einem Sprung gelten muss, ist eine Spur, und was einmal geschieht, ist eine Marke.

## Karte 1. Bekommen Zustände eine eigene Form?

Der Abend aus SZ-07. Der Automat steht heute in `next-akt`, `on-cmd` und `on-time`.

**A, empfohlen: `states`, jede Zeile ein Pfeil.** Siehe oben, 12 Zeilen, 95 Wörter.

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
| je Element ein Automat | ja, im `for-each` | ja, von Hand | ja, mit `(run …)` im `for-each` (die Idee aus Befund S6) |
| zwei Befehle in einem Tick | der Reihe nach (Karte 2) | der Reihe nach, mit `fold` | geht schlecht: Eingang ist ein Record, der je Tick einen Wert hat (Befund H9) |
| Zeit im Zustand | `:after 20.0` | ein Zähler im Record, von Hand (Befund H3) | `:after 60` |

**Sätze unter A:** S1 bis S10, S12 bis S15, S17 bis S20. Unter B kommt nichts dazu, und die Karten 2 und 3 entfallen. Unter C: „`(StateMachine n …)` ist eine Deklaration; `(run n x)` ist ihr Zustand.“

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

**Warum A.** Der Text sagt genau das, was das Diagramm zeigt, und das Diagramm ist genau der Text. Die Abfrage „was geschieht bei Stop?“ ist eine Suche nach `(Stop)`. **Gegenposition.** Es ist eine Form mehr, und es gibt danach zwei Wege, dasselbe zu schreiben. Für zwei oder drei Zustände ist ein `match` kaum länger. Mit Z10 haben wir am 22.12. noch dazu geraten. Dagegen steht der Graph, den du jetzt willst: Aus einem `match` lässt sich ein Diagramm lesen, aber nicht zeichnen. Und malt eine andere Island als die, in der der Automat steht, kostet A einen Port für die Zeit im Zustand, die heute im Payload mitreist.

## Karte 2. Was geschieht bei zwei Befehlen in derselben Nachricht?

SZ-07, 20:15 Uhr: Nach dem Notfall kommen Entwarnung und Go in einer Nachricht. Das Szenario erwartet: „Standby und gleich Show: Intro von vorn“. Ob die Show von vorn beginnt, erkennt das Programm daran, dass sie aus Standby kommt.

| gerechnet | A, empfohlen: beide, der zweite einen Tick später | B: beide sofort | C: nur der erste |
| --- | --- | --- | --- |
| Tick 57 | Standby | Intro | Standby |
| Tick 58 | Intro | Intro | Standby |
| was man sieht | Die Show beginnt von vorn | Niemand hat Standby gesehen: Das Intro läuft, aber seine Glut beginnt nicht neu, sie hat noch den Zustand von vor dem Alarm | Die Bühne bleibt schwarz, bis jemand noch einmal Go drückt |

**Sätze unter A:** S11. Unter B: „In einem Tick wechselt der Zustand mit jedem Event, auf das eine Zeile passt.“ Unter C: „Events, die hinter dem stehen, das den Zustand gewechselt hat, sind verbraucht.“

**Warum A.** Jeder Zustand gilt mindestens einen Tick seiner Island. Wer dort auf einen Zustand wartet, verpasst also keinen. Heute verhält sich SZ-07 wie B; das kleine Modell auf der Seite des Szenarios zeigt es an 104 statt 101 Bildern in Tick 17.

**Gegenposition.** Eine zweite Island kann einen Zustand, der nur einen Tick gilt, auch unter A verpassen. Gerechnet: Läuft `ablauf` mit 120 Ticks und `main` mit 60, sieht `main` den Standby nicht. Sicher ist es, den Neubeginn in `ablauf` zu erkennen und als Event zu schicken: `(when (and (is betrieb Show) (is (prev betrieb (Aus)) Standby)) (send true -> neu))`. Damit beginnt die Show gerechnet bei 60 und bei 120 Ticks von vorn, und unter B ginge selbst das nicht. Außerdem kann ein Befehl unter A später wirken: Stehen zehn passende in einer Nachricht, wirkt der letzte nach 0,15 s, und ein Alarm hinter einem Go einen Tick nach ihm.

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
                    ((Finale) (to (Durch) :on (Go)) (to (Durch) :when (ended? musik (state-time)))))
                  :init (Intro)))] …)
```

**C: Die Zeit beginnt neu.** Der Akt steht im Payload, `(Pause (akt Akt))`, und `(to (Show a) :on (Weiter))` geht zu ihm zurück.

| | A | B | C |
| --- | --- | --- | --- |
| Das Intro dauert insgesamt | 20 s | 20 s | 29 s |
| gerechnet, 15 Ticks Intro, Pause nach 7 | Malen in Tick 42 | Malen in Tick 42 | Malen in Tick 49 |
| im Graph | ein Diagramm, ein Pfeil „zurück“ | zwei Diagramme | ein Diagramm |
| was man dazuschreibt | nichts | `reset-when`, `hold-when`, einen Zustand „Durch“, über den der äußere Automat vom Ende erfährt | den Akt im Payload der Pause |
| die Musik im Finale | geht nach der Pause weiter, wo sie stand | ebenso | beginnt von vorn |

**Sätze unter A:** S16. Unter B und C kommt keiner dazu.

**Warum A.** Pause ist auf der Bühne der häufigste Umweg, und sie soll eine Zeile kosten. Zustandsdiagramme kennen das seit Langem als [History](https://stately.ai/docs/history-states). **Gegenposition.** `back-to` ist ein zweites Wort für einen Pfeil, und B zeigt, dass es ohne geht. Beim Schreiben von B habe ich mich zweimal vertan.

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
| eine Vorschau zehn Sekunden voraus | `(texture stueck.video (+ k (seconds 10.0)))` | nur, wenn man neben der laufenden Stelle auch eine eigene angeben darf |

**Sätze unter A:** T5, T15, T16. Unter B: „Eine `Timeline` hat eine Stelle, die mit der Show läuft; `Play`, `Hold` und `Seek` bewegen sie.“

**Warum A.** Beim Film hast du so gewählt: „Das Programm, mit einer Zeit“. Eine Timeline ist dann dasselbe mit mehreren Spuren, und Bild, Ton und Licht können nicht auseinanderlaufen, weil sie dieselbe Zahl lesen. **Gegenposition.** B kennt man von QLab und aus jedem Schnittprogramm, und in A muss man einmal verstehen, dass eine Timeline eine Stelle braucht. Wer `k` an einer Stelle vergisst, bekommt unter A einen Fehler (P15), denn eine Spur, die einfach mit der Show liefe, ginge am Notfall vorbei. Der Editor braucht unter A ein `playhead`, das er bewegen kann; findet er im Programm keines, kann er die Spuren nur zeigen.

## Karte 5. Wie läuft ein Teil im Kreis, bis Go kommt?

SZ-11: Von 4:00 bis 4:30 läuft das Stück im Kreis. Go wirkt am Ende des Durchgangs, damit die Musik nicht stolpert.

**A, empfohlen: der Kreis steht auf der Timeline.** `(Loop 4:00 4:30)`, und am Kopf `:leave go`.

**B: das Programm springt selbst zurück**, mit `:to` aus Karte 4. Ein Operator genügt, und jeder Kreis ist ein Aufruf:

```fuga
(defop kreis [(k Duration) (a Float) (b Float) (go Bool)] -> (Option Duration)
  (let [drin (and (>= k (seconds a)) (< k (seconds b)))
        raus (and drin (or go (prev raus false)))
        w    (+ k tick-dt)]
    (if (and drin (and (not raus) (>= w (seconds b))))
        (Some (- w (seconds (- b a))))
        (None))))

(let [vorher  (prev k (seconds 0.0))
      vorlauf (kreis vorher 0.0 20.0 go)
      sturm   (kreis vorher 240.0 270.0 go)
      k       (playhead stueck :run laeuft :to (match vorlauf ((Some x) vorlauf) (_ sturm)))] …)
```

Gerechnet steht der Kopf damit im ganzen Ablauf von SZ-11 in jedem der 960 Ticks da, wo er unter A steht. Der Operator könnte auch in der Bibliothek liegen.

| | A | B |
| --- | --- | --- |
| im Text | eine Zeile je Kreis, auf der Timeline | ein Aufruf je Kreis, im Programm, und eine Zeile, die sie verbindet |
| Go bei 4:13 | Das Stück läuft bis 4:30 und dann weiter | ebenso |
| Go bei 2:00, außerhalb | bewirkt nichts | ebenso |
| im Editor | eine Klammer über der Spur, die man zieht | nichts zu sehen, die Zeiten stehen im Programm |
| was die Sprache dazubekommt | `Loop`, `:leave` und vier Sätze | nichts |

**Sätze unter A:** T17, T18, T19. Unter B entfallen `Loop` und `:leave`.

**Warum A.** Wo das Stück kreist, gehört zum Stück und steht dann bei seinen Spuren. Man sieht es im Editor und kann daran ziehen. Ein Kreis bis Go ist im Theater Alltag; QLab nennt das Verlassen am Ende eines Durchgangs „Devamp“ (`research-showcontrol.md` A9). Und weil der Kreis im Text steht, kann der Host den Sprung später im Voraus planen, auch für den Ton. **Gegenposition.** B kann heute schon alles, was A kann, und verlangt nichts Neues. A lohnt sich vor allem für den Editor, und der kommt nach der ersten Version. Der Ton springt im ersten Bau unter A und B nur im Takt des Bildes.

## Karte 6. Wie lange läuft ein Clip, an dem kein Ende steht?

Das Stück aus `10-video`. Der erste Film hat kein Ende, der zweite blendet zwei Sekunden lang ein und hört bei 3:00 auf:

```fuga
(Track bild (Clip intro 0:00) (Clip loop 0:45 :until 3:00 :fade-in 2.0))
```

| gerechnet | A, empfohlen: bis der nächste ganz da ist | B: bis der nächste beginnt | C: bis zu seinem eigenen Ende, unter dem nächsten weiter |
| --- | --- | --- | --- |
| 0:44 | `intro` | `intro` | `intro` |
| 0:46, mitten in der Blende | `loop` halb über `intro` | `loop` halb über Schwarz | `loop` halb über `intro` |
| 0:47 bis 3:00 | `loop` | `loop` | `loop`, darunter unsichtbar `intro` |
| nach 3:00 | Schwarz | Schwarz | das letzte Bild von `intro` kommt wieder |

**Sätze unter A:** T10. Unter B: „… ohne `:until` bis zum nächsten `Clip` seiner Spur …“ Unter C: „… ohne `:until` ohne Ende.“

**Warum A.** Wer `:fade-in` an den zweiten Clip schreibt, will fast immer überblenden, und dafür genügt das eine Wort. **Gegenposition.** Bei Tönen reißt der erste unter A ab, sobald der zweite ganz da ist; wer beide blenden will, schreibt ihm `:fade-out` dazu. Und wer aus dem Schwarz aufblenden will, muss dem ersten ein `:until` geben.

## Karte 7. Wie schreibt man vier Minuten dreißig?

An jedem Key, Clip und Loop steht eine Zeit.

| | A, empfohlen: `4:30` | B: `270.0` | C: `00:04:30:00` |
| --- | --- | --- | --- |
| der Kreis aus SZ-11 | `(Loop 4:00 4:30)` | `(Loop 240.0 270.0)` | `(Loop 00:04:00:00 00:04:30:00)` |
| zwölfeinhalb Sekunden | `0:12.5` | `12.5` | `00:00:12:12` bei 25 Bildern |
| im Programm daneben, etwa ein Sprung dorthin | `:to (Some (seconds 270.0))`; `4:30` ist dort ein Fehler und `12:30` eine Uhrzeit | `:to (Some (seconds 270.0))` | ebenso `(seconds 270.0)` |
| woran man denken muss | In einer `Timeline` heißt `18:30` achtzehn Minuten dreißig, überall sonst halb sieben | umrechnen | wie viele Bilder je Sekunde gemeint sind |

**Sätze unter A:** T2; sie nimmt auch Zahlen in Sekunden an, wie B. Unter B: „Eine Zeit in einer `Timeline` ist eine Zahl in Sekunden.“ Unter C: „… ein Timecode `hh:mm:ss:ff` mit den Bildern aus `:fps`.“

**Warum A.** So steht es auf dem Ablaufzettel. **Gegenposition.** Dasselbe Blatt heißt an zwei Orten Verschiedenes, und im Programm neben der Timeline muss man doch in Sekunden umrechnen. Unter B rechnet man überall um, aber es gibt nur eine Schreibweise. Ich halte A für erträglich, weil an einem Key niemand eine Uhrzeit erwartet. Eine Schreibweise wie `4m30` wäre überall eindeutig, beträfe aber alle Dauern und gehört nicht in dieses Paket. Der Korpus schreibt C, weil Timecode von einem Tonband kommt; ein Gerät dafür bleibt möglich und liefert dann eine Zeit.

## Karte 8. Was heißt `:ease :out` an einem Key?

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

## Karte 9. Zündet eine Marke, über die man springt?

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
| Fader langsam über 2:00 gezogen, dreimal so schnell wie das Stück (A gerechnet) | Blitz | Blitz | Blitz |
| Sturmlicht, das ab 2:00 gelten soll | eine Spur, `(Track lage (Key 0:00 (Ruhe)) (Key 2:00 (Sturm)))`; sie stimmt nach jedem Sprung | die Marke schaltet es, und nach dem Sprung zurück bleibt es an | eine Marke mit `:on-jump true` oder eine Spur |

**Sätze unter A:** T20, T21. Unter B entfällt T21 für Sprünge nach vorn. Unter C: „Mit `:on-jump true` zündet eine Marke auch, wenn `k` über sie springt.“

**Warum A.** Wer in der Probe auf eine Stelle springt, will nicht alles auslösen, was dazwischen liegt. Was gelten soll, steht in einer Spur und stimmt dann immer, auch rückwärts. **Gegenposition.** Vor einem Regler, den man langsam zieht, schützt A nicht: Für das Programm sieht das aus wie Abspielen. Wo Blitz oder Pyro daran hängen, gehört die Probe in die Bedingung, `(when (and (not probe) (passed? stueck.sturm k)) …)`. Außerdem muss man den Unterschied zwischen Marke und Spur kennen. Unity lässt es wie C an jeder Marke wählen („[emit the signal if playback starts after the SignalEmitter time](https://docs.unity3d.com/Packages/com.unity.timeline@1.8/api/UnityEngine.Timeline.SignalEmitter.html)“).

## Kleine Fragen ohne Karte

**Zustände**

- **P1 Von oben nach unten (S10).** Passen zwei Zeilen, gilt die erste im Text. Im Foyer auf Karte 1 steht `(_ (to (Zu) :when (not offen)))` ganz oben: Kommt in dem Tick, in dem geschlossen wird, noch ein Besucher, bleibt es zu. Events zählen untereinander in ihrer Folge, gleich wo ihre Zeilen stehen, und vor Zeit und Bedingungen. Zählte die Zeit zuerst und käme Go in dem Tick, in dem die 20 Sekunden um sind, ginge der Abend über Malen hinweg ins Finale.
- **P2 Höchstens ein Wechsel je Tick (S9).** Sonst könnte ein Automat mit `:when` in einem Tick im Kreis laufen.
- **P3 Der erste Tick gehört dem Startwert (S4).** Go öffnet die Show; der innere Automat in Karte 3 B beginnt im selben Tick und darf dieses Go nicht noch einmal nehmen.
- **P4 Zeiten wie im Ablauf (S8, S13).** `:after` rundet und zählt den Rest mit wie `wait` ([[STEP-09]], [[STEP-10]]). Zwei Zustände mit je 0.125 s wechseln gerechnet in den Ticks 7, 15, 22, 30, 37.
- **P5 Was hinter `:when` steht, beginnt mit dem Zustand neu (S15, R8).** Das Foyer auf Karte 1 merkt davon nichts: In `(Aktiv)` kommt es nur, wenn jemand da ist, und dann zählen die zehn Sekunden ohnehin von vorn. Anders, wenn auch das Locken an den Besuchern hinge: `((Ruhig) (to (Locken) :when (> (time-true (= leute 0)) (seconds 60.0))))`. Beginnt die Zählung neu, ist es nach jedem Locken wieder eine Minute ruhig. Fröre sie ein wie in einem Zweig, lockte das Foyer nach einem einzigen Tick Ruhe schon wieder. Beides ist gerechnet, mit einer halben Sekunde statt der Minute: Locken ab den Ticks 31, 82, 133 gegen 32, 53, 74, 95. Nach einem `back-to` zählt die Bedingung weiter, wie die Zeit des Zustands.
- **P6 Ein Pfeil auf sich selbst (S14).** `((Aktiv) (to (Aktiv) :on (Tipp)) (to (Ruhig) :after 60.0))` heißt: Jeder Tipp lässt die Minute von vorn beginnen. Eine Bedingung wie `(_ (to (Zu) :when (not offen)))` täte das in jedem Tick; darum trifft sie in `(Zu)` nicht zu.
- **P7 Die Zeit im Zustand lesen (S17).** Das Bild braucht dieselbe Zeit wie der Automat, etwa für die Glut im Intro und die Musik im Finale. In einer Zeile des Automaten heißt sie `(state-time)`, außerhalb `(state-time betrieb)`; mit `back-to` läuft sie nach der Pause weiter. Eine andere Island bekommt sie über einen Port, denn dort gibt es nur den Wert und nicht den Automaten. `(since-enter)` in einem Zweig des `match` begänne nach der Pause bei null.
- **P8 Ein Kasten ohne Pfeil (S18).** Führt zu einem Zustand kein Weg, ist das im Text leicht zu übersehen. `check` gibt einen Hinweis und keinen Fehler, denn halb fertige Programme sind erlaubt. Steht ein Ziel erst beim Rechnen fest, wie in `(to x :on (Zeige x))`, zählt es als Weg zu jedem Zustand.
- **P9 Etwas einmal tun beim Wechsel.** Dafür gibt es schon `(when (became? betrieb (Notfall)) (send …))`; mit Karte 2 A sieht `became?` in der Island des Automaten jeden Zustand. Eine Angabe an der Zeile, die etwas sendet, schlage ich nicht vor: Dann stünde an zwei Stellen, was geschieht.
- **P10 Die Namen.** `states`, weil es Zustände aufzählt und nicht nach Informatik klingt; `to` liest sich als Pfeil. Großgeschriebene Köpfe wie `StateMachine` sind Deklarationen (`kern.md` 1.4), und das hier ist ein Ausdruck.

**Timeline**

- **P11 Zwischen zwei Keys gerade, bei anderen Werten in Stufen (T7).** Zahlen, Vektoren und Farben gehen gerade, wie bei einer Animation ([[ANIM-10]], [[ANIM-11]]). Ein Enum springt am Key: `(Track teil (Key 0:00 (Vorlauf)) (Key 0:20 (Haupt)))` ersetzt `teil-bei` aus SZ-11. Auch ein `Int` springt: Wer `0` und `1` statt `0.0` und `1.0` schreibt, bekommt eine Stufe statt einer Blende.
- **P12 Vor dem ersten und nach dem letzten Key gilt dessen Wert (T6).** Wie bei [[ANIM-12]].
- **P13 Eine Timeline hat keine Länge.** `:length` aus dem Korpus entfällt: Nach dem letzten Key bleibt alles stehen, und der Kopf läuft weiter. Wer am Ende schwarz will, schreibt es als Spur oder mit `xfade` wie in SZ-11.
- **P14 Wer später im Text steht, liegt oben (T12).** So wie `(over a b)` b über a legt.
- **P15 Die Stelle muss dastehen (T5).** `(texture stueck.video)` ohne `k` ist ein Fehler. Beim Film darf die Zeit fehlen (FILE-02, Pull Request 423); dann läuft er mit der Show. Eine Timeline ohne Stelle liefe ebenso an Notfall, Kreisen und Sprüngen vorbei, und das fiele erst auf der Bühne auf. Im einfachsten Fall schreibt man `(texture stueck.video (playhead stueck))`.
- **P16 Was als Sprung zählt (T21).** Mehr als vier Ticks auf einmal, oder rückwärts. Weniger wäre zu knapp: Ein Timecode mit 25 Bildern rückt bei 60 Ticks je Sekunde um 2,4 Ticks auf einmal vor.
- **P17 Eine Marke am Anfang eines Kreises zündet bei jedem Durchgang (T21),** gerechnet. Eine Marke weniger als einen Tick vor dem Ende eines Kreises kann er überspringen; sie gehört dann an den Anfang.
- **P18 Die Namen.** `Timeline`, `Track`, `Key`, `Clip` und `Marker` stehen so im Korpus. `Loop` ist ein Teil der Deklaration und keine Form; `kern.md` K3 hat `loop` als Form gestrichen, und dabei bleibt es. `playhead`, weil `play` nach „jetzt abspielen“ klingt und `time-of` nicht sagt, dass sich etwas bewegt. Spuren liest man mit Punkt, `stueck.wind`, so wie Pull Request 403 `saal.licht` schreibt.

## Folgerungen ohne eigenen Satz

- **Z1 Ein Automat in einem Zweig macht Pause.** Gerechnet: Nach drei von sechs Ticks läuft der Zweig fünf Ticks nicht; danach fehlen noch drei. Auch Events, die nach S11 warten, warten so lange mit.
- **Z2 Je Element ein Automat.** Im `for-each` hat jedes Element seinen eigenen (gerechnet). `15-strich-leben` wird dadurch nicht einfacher: Dort bestimmt die Phase, wann ein Strich aus der Liste fällt, und die Liste liegt außerhalb des Körpers. Seine Phasen bleiben besser in der Liste.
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
| S15 | der Umbau des Foyers bei P5 | Locken ab den Ticks 31, 82, 133; eingefroren 32, 53, 74, 95 | gerechnet |
| S20 | `(states (A) :events e ((A) (to (B) :on (Go) :when (prev c false))))` | `E-REIN-01` | Hand |
| S16 | Karte 3 A | Malen in Tick 42 | gerechnet |
| S16 | `(states (C) :events e ((C) (back-to (B) :on (Tipp)) (to (A) :after 0.1)))`, Tipp in Tick 4 | bleibt C; 6: A | gerechnet |
| S16 | `(states (A) :events e (_ (back-to (A) :on (Tipp))) ((A) (to (B) :after 0.2)))`, Tipp in Tick 7 | 12: B, die Zeit läuft weiter | gerechnet |
| S17 | `(state-time betrieb)` auf Karte 3 A, im letzten Tick vor und im ersten nach der Pause | 6 Ticks und 7 Ticks | gerechnet |
| S17 | `((Show) (to (Pause) :on (Anhalten)) (to (Standby) :when (>= (seconds (state-time)) 0.3)))`, Show ab Tick 4, Pause in den Ticks 8 bis 16 | 31: Standby | gerechnet |
| S17 | `(state-time (+ 1 2))`, `(state-time (port ablauf betrieb))` | `E-AUTOMAT-01` | Hand |
| S18 | `(defenum Z (A) (B) (C))` und `(states (A) ((A) (to (B) :when c)))` | `W-HINWEIS-29` an `(C)` | Hand |
| S18 | der Automat aus der Zeile zu S7 | kein Hinweis | Hand |
| S19 | `states` im Delegate von `generate` | `E-AUTOMAT-02` | Hand |
| T1 | zwei Spuren `wind` in einer Timeline | `E-NAME-02` | Hand |
| T2 | `(Key 1:02:00 0.0)`, `(Key 0:12.5 0.0)`, `(Key 12.5 0.0)` | bei 3720 s, 12,5 s und 12,5 s | Hand |
| T2 | `(Key 1:75 0.0)`, `(Key 00:00:10:00 0.0)` | `E-TIMELINE-01` | Hand |
| T3 | `(Track w (Key 2:00 1.0) (Key 0:20 0.0))` | `E-TIMELINE-01` | Hand |
| T4 | `(Track w (Key 0:00 1.0) (Key 0:10 (A)))` | `E-TYP-09` | Hand |
| T5 | `(texture stueck.video)` | `E-FORM-03` | Hand |
| T6 | `titel` von Karte 8 bei 5 s und bei 22 s | 0.0 und 0.0 | gerechnet |
| T7 | `(Track w (Key 0:02 0.0) (Key 0:04 1.0) …)` bei 2,5 s, 3 s, 3,5 s | 0.25, 0.5, 0.75 | gerechnet |
| T8 | Karte 8 A | 0.4375 bei 10,5 s, 0.75 bei 11 s, 0.9375 bei 11,5 s | gerechnet |
| T9 | `(Key 0:04 1.0) (Key 0:04 5.0)` bei 3,5 s und 4 s | 0.75 und 5.0 | gerechnet |
| T10, T11 | `(Track v (Clip a 0:01) (Clip b 0:04 :until 0:06) (Clip c 0:08))` | a von 1 s bis vor 4 s, b bis vor 6 s, dann nichts, c ab 8 s; bei 3 s steht a bei seiner Sekunde 2 | gerechnet |
| T10 | Karte 6 A | `intro` gilt bis vor 0:47 | gerechnet |
| T12, T14 | SZ-11 bei 0:29 | `intro` ganz, darüber `wellen` zu 0.5 | gerechnet |
| T13 | `(audio stueck.ton k)` bei 0:10 in SZ-11 | still | Hand |
| T14 | `(Track v (Clip a 0:01 :fade-out 1.0))` | `E-TIMELINE-01` | Hand |
| T15 | `:run` in den Ticks 6 bis 8 falsch | der Kopf steht drei Ticks | gerechnet |
| T16 | `:to (Some (seconds 20.0))` in dem Tick nach 16,0 s | 20,0 s, danach weiter | gerechnet |
| T16 | `(Loop 0:02 0:04)`, bei 2,5 s `:to (Some (seconds 4.0))` | 4,0 s, danach weiter, kein Rücksprung | gerechnet |
| T16 | `:to (Some (seconds 30.0))` im ersten Tick | 30,0 s | gerechnet |
| T17 | SZ-11 bei Show-Zeit 0:20 und 4:50 | 0:00 und 4:00 | gerechnet |
| T18 | SZ-11, Go bei 0:33 | bei 0:40 geht es über 0:20 weiter | gerechnet |
| T18 | `(Loop 0:02 0:04)`, Go in dem Tick, in dem der Kopf auf 2,0 s kommt; oder in dem, in dem er 4,0 s erreicht | er geht über 4,0 s weiter | gerechnet |
| T18 | dasselbe mit Go einen Tick vor 2,0 s; oder Go im Kreis und danach `:to` auf 3,0 s | er springt auf 2,0 s zurück | gerechnet |
| T19 | `(Loop 0:00 0:20) (Loop 0:10 0:30)` | `E-TIMELINE-01` | Hand |
| T20 | `(Marker blitz 0:12)`, der Kopf spielt darüber | einmal wahr, im Tick bei 12,0 s | gerechnet |
| T21 | Sprung von 0:59 auf 3:03 über eine Marke bei 2:00 | falsch | gerechnet |
| T21 | Marke am Anfang eines Kreises | wahr bei jedem Durchgang | gerechnet |
| T21 | ein Fader mit 0,05 s je Tick über eine Marke | wahr | gerechnet |
| T22 | `(track stueck.wnd k)`, `(texture stueck.wind k)` | `E-TIMELINE-02` | Hand |

## Zusagen

- [[ZS-10]] und [[ZS-29]] halten: Ein `states` hält seinen Zustand, dessen Zeit, die wartenden Events und je `back-to` einen Zustand mit seiner Zeit; ein `playhead` hält eine Stelle und ob Go in diesem Durchgang kam, ein `passed?` die vorige Stelle. Beide rechnen nur mit `tick-dt` und dem, was der Tick liest. Eine Spur hält nichts.
- [[ZS-20]] bis [[ZS-24]]: Unter `(every-when true p)`, `(reset-when false p)`, `(let [w p] w)`, `(if true p p)` und als `v` in `(let [v p] (prev v s))` läuft beides in denselben Ticks mit demselben `tick-dt`. Ein `states` mit `:events` steht nicht in einem `every-when`; diese Programme nimmt ZS-20 aus.
- [[ZS-26]] bis [[ZS-28]] halten: Der Zustand ist eine Zelle, die der Swap wie jede andere über ihre Bindung findet ([[SWAP-18]]).
- [[ZS-30]] hält: Beide sind Zustand und laufen mit ihrem Kontext.
- [[ZS-19]] und [[ZS-25]]: Ein Event liest nach wie vor genau ein Tick; was wartet, wartet in der Zelle des Automaten und nicht im Port (R7).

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
- **S7** (Karte 1) „`:on m` trifft zu, wenn ein Event aus `e` auf das Muster `m` passt; was `m` bindet, gilt im Ziel und hinter `:when` dieser Zeile, was das Muster der Gruppe bindet, in allen ihren Zeilen.“
- **S8** (P4) „`:after t` trifft ab dem ersten Tick zu, in dem ein `(wait t)` geendet hätte, das mit dem Zustand begann.“
- **S9** (P2) „Trifft eine Zeile zu, gilt in demselben Tick ihr Ziel; in einem Tick wechselt der Zustand höchstens einmal.“
- **S10** (P1) „Zuerst zählen die Events in ihrer Folge, dann die Zeilen ohne `:on`; von mehreren Zeilen, die zutreffen, gilt die erste im Text.“
- **S11** (Karte 2) „Events, die hinter dem stehen, das den Zustand gewechselt hat, warten auf den nächsten Tick und stehen dort vor den neuen.“
- **S12** (Karte 2) „Ein Event, auf das keine Zeile passt, ist verbraucht.“
- **S13** (P4) „Mit einem Wechsel beginnt die Zeit des neuen Zustands; war es eine Zeile mit `:after`, an dem Zeitpunkt, an dem ihre Zeit ablief, höchstens ein `tick-dt` vor dem Tick.“
- **S14** (P6) „Eine Zeile `(to ziel …)` mit `:on` oder `:after`, deren Ziel der Zustand ist, der schon gilt, lässt nur seine Zeit von vorn beginnen und zählt als Wechsel; eine, hinter der nur `:when` steht, trifft dann nicht zu.“
- **S15** (P5, R8) „Was hinter `:when` und `:after` einer Zeile ohne `:on` steht, rechnet in jedem Tick, in dem das Muster der Gruppe passt; Zustand darin beginnt neu, wenn es wieder passt, und geht nach einem `back-to` weiter, wo er stand.“
- **S16** (Karte 3) „`(back-to m …)` führt zu dem letzten Zustand, auf den `m` passte, und dessen Zeit geht dort weiter, wo sie stand; gab es keinen oder gilt er schon, trifft die Zeile nicht zu.“
- **S17** (P7) „`(state-time)` hinter `:when` einer Zeile ist die Zeit des Zustands, der gilt, und `(state-time x)` die des Zustands von `x`, einem Namen, den ein `let` an ein `states` bindet; beide sind eine `Duration`, und an jeder anderen Stelle ist es `E-AUTOMAT-01`.“
- **S18** (P8) „Führt zu einem Fall des Enums weder `start` noch eine Zeile, gibt `check` den Hinweis `W-HINWEIS-29`; ein Ziel, das erst beim Rechnen feststeht, führt zu jedem Fall.“
- **S19** (R1) „Ein `states` in einem GPU-Körper ist `E-AUTOMAT-02`.“
- **S20** (P5) „Zustand hinter `:when` neben `:on` ist `E-REIN-01`, wie in einem `fn`.“

**Timeline**

- **T1** (Karte 4) „`(Timeline name teil …)` ist eine Deklaration; ein Teil ist ein `Track`, ein `Loop` oder ein `Marker`, und `Track` und `Marker` haben in ihr verschiedene Namen.“
- **T2** (Karte 7) „In einer `Timeline` ist `m:ss` oder `h:mm:ss`, auch mit Bruchteilen der Sekunde, eine Zeit ab ihrem Anfang, und eine Zahl ist eine in Sekunden; jedes andere Blatt an der Stelle einer Zeit ist `E-TIMELINE-01`.“
- **T3** (P11) „Ein `Track` besteht aus mindestens einem `(Key zeit wert)` oder aus mindestens einem `(Clip quelle zeit)`, und ihre Zeiten nehmen im Text nicht ab; sonst ist es `E-TIMELINE-01`.“
- **T4** (P11) „Alle Werte der `Key` eines `Track` haben einen Typ und sind umgebungsfrei.“
- **T5** (Karte 4, P15) „`(track t.s k)` ist der Wert der Spur `s` an der Stelle `k`, einer `Duration`; fehlt `k` hier, an `(texture t.s k)` oder an `(audio t.s k)`, ist es `E-FORM-03`.“
- **T6** (P12) „Vor dem ersten `Key` gilt sein Wert, nach dem letzten der des letzten.“
- **T7** (P11) „Zwischen zwei `Key` geht ein Wert aus `Float`, Vektoren und `Color` in einer geraden Linie vom ersten zum zweiten; jeder andere bleibt bis zum zweiten der des ersten.“
- **T8** (Karte 8) „Mit `:ease :in`, `:out` oder `:in-out` an einem `Key` geht der Wert statt in einer geraden Linie mit der Kurve `ease-in`, `ease-out` oder `ease-in-out` auf ihn zu.“
- **T9** (P11) „Haben zwei `Key` dieselbe Zeit, gilt dort der spätere im Text.“
- **T10** (Karte 6) „Ein `Clip` gilt ab seiner Zeit bis vor `:until`; ohne `:until` gilt er, bis der nächste `Clip` seiner Spur begonnen hat und dessen `:fade-in` vorbei ist, der letzte ohne Ende.“
- **T11** (Karte 4) „Die Zeit seiner Quelle ist `k` minus die Zeit des `Clip`, plus `:from`, wo es steht.“
- **T12** (P14) „`(texture t.s k)` legt die Bilder der `Clip`, die an `k` gelten, übereinander, den späteren im Text nach oben; gilt keiner, ist es durchsichtig.“
- **T13** (P14) „`(audio t.s k)` ist die Summe ihrer Töne; gilt keiner, ist es still.“
- **T14** (P14) „`:fade-in n` und `:fade-out n` blenden einen `Clip` in seinen ersten oder letzten n Sekunden ein oder aus, ein Bild in seiner Deckkraft, einen Ton in seiner Lautstärke; `:fade-out` an einem `Clip` ohne Ende ist `E-TIMELINE-01`.“
- **T15** (Karte 4) „`(playhead t :run c)` ist eine Stelle auf der Timeline `t`: im ersten Tick 0, danach die des vorigen Ticks und, wenn `c` wahr ist, `tick-dt` dazu; ohne `:run` läuft sie immer.“
- **T16** (Karte 4) „Ist der Wert hinter `:to` ein `(Some x)`, ist die Stelle in diesem Tick `x`, gleich was die anderen Sätze über den Kopf sagen.“
- **T17** (Karte 5) „Käme der Kopf aus einem `Loop` über dessen Ende, steht er stattdessen um so viel hinter dessen Anfang, wie er über das Ende hinaus wäre.“
- **T18** (Karte 5) „War der Wert hinter `:leave` in einem Tick wahr, seit der Kopf in den `Loop` kam, an dessen Anfang zurücksprang oder durch `:to` dort steht, der Tick des Eintritts und der des Endes eingeschlossen, geht er am Ende weiter.“
- **T19** (Karte 5) „Jeder `Loop` endet nach seinem Anfang, und zwei `Loop` einer Timeline überlappen nicht; sonst ist es `E-TIMELINE-01`.“
- **T20** (Karte 9) „`(passed? t.m k)` ist in einem Tick wahr, in dem die Marke `m` hinter der Stelle des vorigen Ticks und nicht hinter `k` liegt.“
- **T21** (Karte 9, P16) „Ist `k` kleiner als im vorigen Tick oder um mehr als vier `tick-dt` größer, und im ersten Tick, zählt statt der Stelle des vorigen Ticks die, die ein `tick-dt` vor `k` liegt.“
- **T22** (Karte 4) „Nennt `track`, `texture`, `audio`, `playhead` oder `passed?` keinen Teil einer `Timeline`, den es lesen kann, meldet der Prüfer `E-TIMELINE-02`.“

## Was der Bau ändert

Auf Johannes' Wort. Ein Kapitel `94-states` mit den Regeln `STATES-01` ff. aus S1 bis S20, ein Kapitel `95-timeline` mit `LINE-01` ff. aus T1 bis T22, beide Formen im Prüfer und im Modell, die Umschreibung von `states` als zweite Rechnung in einem Treiber, und ADR-0145. Vorher auf `main` sein müssen Pull Request 537 (darin `time-true`, `became?`, `ease-out`, Filme und Töne an einer Zeit). Im Korpus ändern sich `03-foyer`, `10-video`, `29-springen`, SZ-05 und SZ-07. SZ-11 behält seine drei Islands, solange der Ton auf das Sample genau springen soll, und bekommt nur die neue Schreibweise der Timeline. [[READ-20]] bekommt ein anderes Beispiel, [[FN-25]] auch, wenn du Karte 1 A wählst; beide sind entschieden, der Pull Request wird darum Klasse C. In der Engine kommt beides nach der Sprache, der Editor nach der ersten Version.

## Karten

Die neun Karten kommen eine nach der anderen, in der Reihenfolge von oben. Unter Karte 1 B entfallen 2 und 3. Die Antworten stehen dann als Nachtrag unten und im Text des Pull Requests.

## Nachtrag 1, 24.12.2026, 13:15 Uhr UTC: die Antworten

Johannes hat die neun Karten am 24.12.2026 beantwortet, alle mit A, wie empfohlen. Kein Nachtrag stand im Dokument, als er wählte. Am Dokument ändern die Antworten nichts: Es gelten die Sätze S1 bis S20 und T1 bis T22 in der Fassung unter A.

| Karte | seine Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 1. Bekommen die Zustände einer Show eine eigene Form? | „A: Ja, eine eigene Form“ | 10:53:03 |
| 2. Was geschieht bei zwei Befehlen in derselben Nachricht? | „A: Beide, der zweite einen Tick später“ | 10:53:34 |
| 3. Wie geht es nach der Pause weiter, wo es stand? | „A: Ein eigener Pfeil 'zurück'“ | 10:54:25 |
| 4. Wer bewegt die Stelle auf der Timeline? | „A: Das Programm“ | 12:09:46 |
| 5. Wie läuft ein Teil im Kreis, bis Go kommt? | „A: Der Kreis steht auf der Timeline“ | 12:59:18 |
| 6. Wie lange läuft ein Clip, an dem kein Ende steht? | „A: Bis der nächste ganz da ist“ | 13:05:50 |
| 7. Wie schreibt man in der Timeline vier Minuten dreißig? | „A: Minuten und Sekunden, 4:30“ | 13:06:33 |
| 8. Für welchen Weg gilt die Kurve an einem Punkt? | „A: Für den Weg zu diesem Punkt“ | 13:10:33 |
| 9. Zündet eine Marke, über die man springt? | „A: Nein“ | 13:11:13 |

Die Fragen standen auf den Karten kürzer als oben und ohne Code in den Antworten; vor jeder Karte stand ihr Beispiel. Die Punkte ohne Karte entscheidet erst sein Merge.

## Nachtrag 2, 24.12.2026, 14:04 Uhr UTC: was der Bau ergab

Gebaut sind beide Formen im Entwurf zu Pull Request 547. Aus S1 bis S20 wurden `STATES-01` bis `STATES-25`, aus T1 bis T22 `LINE-01` bis `LINE-28`; dreizehn Sätze kamen dazu. Alles, was hier steht, entscheidet erst der Merge.

**Sätze, die zwei Dinge sagten, sind zwei Regeln.** S3 (`STATES-03`, `-04`), S7 (`-08`, `-09`), S15 (`-17`, `-18`), S17 (`-20`, `-21`, `-22`); T1 (`LINE-01`, `-02`), T2 (`-03`, `-04`), T3 (`-05`, `-06`), T4 (`-07`, `-08`), T5 (`-09`, `-10`), T14 (`-19`, `-20`). Beim Teilen bekam ein Satz das Wort, auf das er sich bezog:

- `STATES-18` nennt, was „darin“ hieß: „Zustand hinter `:when` und `:after` beginnt neu, wenn das Muster der Gruppe wieder passt, …“.
- `STATES-20` bis `STATES-22` sagen S17 in drei Sätzen, mit derselben Bedeutung.
- `LINE-02`: „in einer `Timeline`“ statt „in ihr“. `LINE-06`: „Die Zeiten der `Key` und der `Clip` eines `Track`“ statt „ihre Zeiten“.
- `LINE-09` nennt die Timeline: „der Spur `s` der `Timeline` `t`“. `LINE-10` nennt `(track t.s k)` statt „hier“.
- `LINE-16`: „Die Zeit der Quelle eines `Clip`“ statt „seiner Quelle“. `LINE-18`: „die Summe der Töne der `Clip`, die an `k` gelten“ statt „ihrer Töne“. `LINE-25`: `Timeline` als Wort der Sprache.

**Neue Sätze zu den Zuständen**

- `STATES-26`: „`start` und jedes Ziel sind rein wie der Körper eines `fn`.“
- `STATES-27`: „Eine Zeile mit `:on` steht nur in einem `states` mit `:events`; sonst ist es `E-FORM-03`.“
- `STATES-28`: „Für den Swap heißt eine Gruppe nach ihrem Muster wie der Zweig eines `match` nach seinem Fall.“
- `STATES-29`: „`(state-time)` und `(state-time x)` sind nie kleiner als null; beginnt die Zeit des Zustands erst nach dem Tick, sind sie in ihm null.“

`STATES-26` braucht es, weil `start` und die Ziele nicht in jedem Tick rechnen: Ein Zähler darin zählte falsch. `STATES-27` füllt eine Lücke von S7. `STATES-28` macht R4 wahr: Ein neuer Pfeil lässt die Zellen der anderen Zeilen in Ruhe. `STATES-29` folgt aus S8 und S13: Eine Zeit hinter `:after` endet in dem Tick, der ihr am nächsten liegt, also bis zu einem halben Tick zu früh, und die Zeit des neuen Zustands begänne sonst unter null.

**Neue Sätze zur Timeline**

- `LINE-29`: „Was in einer `Timeline` anders geschrieben ist, als diese Sätze es sagen, ist `E-TIMELINE-01`.“
- `LINE-30`: „Die Quelle eines `Clip` ist der Name eines `Image`, eines `Video` oder eines `Sound`; sonst meldet der Prüfer `E-DATEI-03`.“
- `LINE-31`: „Das Raster aus `(texture t.s k)` hat die Bezugsgröße der Island; das `:size` einer Quelle zählt dort nicht.“
- `LINE-32`: „`Timeline`, `track`, `playhead` und `passed?` liegen in `media`.“
- `LINE-33`: „Der Anteil u zwischen zwei `Key` ist (k − a)/(b − a) mit ihren Zeiten a und b, aus dem genauen Bruch einmal gerundet zur nächsten `Float`, bei Gleichstand zu der mit gerader letzter Stelle; der Wert dort ist `(lerp x y u)`, mit einer Kurve `(lerp x y (ease-in u))`, ebenso mit `ease-out` und `ease-in-out`.“
- `LINE-34`: „In einer Blende zählt ein Bild oder ein Ton mal den Anteil ihrer Zeit, der beim Einblenden um ist und beim Ausblenden noch fehlt, einmal gerundet wie zwischen zwei `Key`; wo beide laufen, mal beide.“
- `LINE-35`: „Eine Zeit in einer `Timeline` gilt genau, wie sie dasteht; sie wird vorher keine `Float`.“
- `LINE-36`: „Jeder `Clip` einer Spur gibt eine eigene Stimme.“
- `LINE-37`: „Der Wert eines `Key` liest keine `Timeline`; sonst ist es `E-FREI-01`.“

`LINE-29` und `LINE-30` sagen, was mit einem Tippfehler geschieht; still stehen bleiben soll er nicht. `LINE-31` legt fest, wie groß das Bild einer Spur ist, wenn ihre Clips verschieden groß sind. `LINE-33` bis `LINE-35` machen T2, T7, T8 und T14 auf das Bit genau. `LINE-36` ergänzt [[FILE-12]], das von einer Stimme je `audio` spricht. `LINE-37` schließt aus, dass sich eine Spur selbst liest.

**Was in der Tabelle „Beispiele zu den Sätzen“ anders ausgeht**

- S2: `(to (A))` außerhalb eines `states` ist im Modell kein `E-NAME-01`. Es hält am Kasten `library` an wie bei jedem Kopf, den es nicht kennt.
- S19: Neben `E-AUTOMAT-02` stehen `E-LIFT-02` und `E-REIN-01`, die für jeden Zustand im Delegate von `generate` schon gelten.
- S20 stimmt, der Zusatz „wie in einem `fn`“ gilt aber auch umgekehrt: Ein `(prev c false)` auf einen Namen von außen ist in einem `fn` erlaubt ([[FN-02]]) und darum auch hier. Das Beispiel der Tabelle, `(to (B) :on (Go) :when (prev c false))`, ist also kein Fehler; `(rising c)` an derselben Stelle ist `E-REIN-01`.

**Was sonst dazukam**

- `state-time` gehört wie `became?` keinem Modul und steht in keinem `use`.
- Rechnet `(entered?)` hinter `:when` zum ersten Mal erst in einem späteren Tick, etwa in einem Zweig, fragt es den Kontext um das `states` und nicht den Zustand; `STATES-18` hat ein Beispiel dafür. Gefunden haben das die kleinen Programme.
- Der Korpus: `03-foyer`, `10-video` und `29-springen` stehen in der neuen Schreibweise als neue Dateien unter `korpus/neu/`; die alten bleiben als Geschichte stehen, und `10-video` und `29-springen` geben jetzt Fehler, die ADR-0145 aufzählt. Geändert sind dort SZ-05, SZ-07 und SZ-11.
- Zweite Rechnung: `model/drivers/states.py` rechnet jeden Automaten aus bis zu zwei Zeilen, 1332 an der Zahl, ein zweites Mal als Programm aus `let`, `if`, `prev` und `fold`. Alle geben in neun Ticks dasselbe.

## Nachtrag 3, 24.12.2026, 14:31 Uhr UTC: Karte 10 und was das Gegenlesen ergab

**Karte 10.** „Zündet eine Marke, wenn man langsam rückwärts über sie zieht?“ Johannes, 24.12.2026, 14:29:07 Uhr UTC: „A: Nein, nur vorwärts“. Die Frage kam erst beim Gegenlesen auf. T21 ließ jeden Schritt zurück wie einen Sprung gelten, und dann zählte die Stelle ein `tick-dt` davor: Zog jemand den Regler langsam zurück, zündete die Marke kurz hinter dem Überqueren, je nach Tempo einmal, mehrmals oder gar nicht.

Eine Durchsicht mit frischem Kontext hat den Bau einmal gegen den entschiedenen Text gehalten: 14 Einwände, 7 davon zwingend. Alle sind eingearbeitet.

**Drei Sätze mehr**

- `STATES-30`: „In dem Tick, in dem der Zustand wechselt, rechnet, was hinter `:when` und `:after` steht, erst in den Gruppen, die auf den alten Zustand passen, mit diesem und seiner Zeit, dann in denen, die nur auf den neuen passen, mit dem neuen.“
- `LINE-38`: „`texture` und `audio` lesen eine `Timeline`, wo hinter ihnen ein Name mit Punkt oder der Name einer `Timeline` steht und keine Bindung seinen Anfang verdeckt; sonst lesen sie eine Quelle.“
- `LINE-39`: „Eine Blende von weniger als null Sekunden ist `E-TIMELINE-01`.“

`STATES-30` sagt, was im Tick eines Wechsels hinter `:when` gilt; vorher hing es daran, ob ein Event oder eine Bedingung gewechselt hatte. `LINE-38` zieht die Grenze zu [[FILE-76]]: Bei `(texture stuck.wind k)` fehlt eine Spur und keine Datei. `LINE-39` schließt eine Blende unter null aus.

**Sechs Sätze sind genauer als im Dokument und in Nachtrag 2**

- `STATES-09`: „Was das Muster hinter `:on` bindet, gilt im Ziel und hinter `:when` dieser Zeile, was das Muster der Gruppe bindet, in allen ihren Zeilen, und was ein Muster hinter `back-to` bindet, nirgends.“ S7 schrieb nur „`m`“, und so hieß es auch hinter `back-to`.
- `STATES-15`: „Mit einem Wechsel durch `(to …)` beginnt die Zeit des neuen Zustands; war es eine Zeile mit `:after`, an dem Zeitpunkt, an dem ihre Zeit ablief, höchstens ein `tick-dt` vor dem Tick.“ Nach einem `back-to` geht die Zeit weiter ([[STATES-19]]).
- `STATES-22`: „`(state-time)`, das nicht hinter `:when` einer Zeile steht, und `(state-time x)`, dessen `x` kein Name ist, den ein `let` an ein `states` bindet, sind `E-AUTOMAT-01`.“ S17 sagte „an jeder anderen Stelle“.
- `STATES-23`: „Führt zu einem Fall des Enums weder `start` noch eine Zeile `(to …)`, gibt `check` den Hinweis `W-HINWEIS-29`; ein Ziel, das erst beim Rechnen feststeht, führt zu jedem Fall.“ Ein `back-to` führt nur, wohin schon ein Weg führte.
- `LINE-04`: „Ein Blatt an der Stelle einer Zeit in einer `Timeline`, das weder `m:ss` noch `h:mm:ss` noch eine Zahl ist, ist `E-TIMELINE-01`.“ T2 sagte „jedes andere Blatt“ und meinte Minuten, Stunden und Zahlen.
- `LINE-27`: „Ist `k` um mehr als vier `tick-dt` kleiner oder größer als im vorigen Tick, und im ersten Tick, zählt statt der Stelle des vorigen Ticks die, die ein `tick-dt` vor `k` liegt.“ So steht Karte 10 in der Regel: Ein kleiner Schritt zurück ist kein Sprung, und hinter der vorigen Stelle liegt die Marke dann nicht.

**Was sich sonst ändert**

- Ein `states` hält für jeden Fall, der schon galt, den letzten Zustand mit seiner Zeit, und nicht einen je `back-to`, wie es unter „Zusagen“ steht. So findet auch ein Pfeil zurück, der im laufenden Programm dazukommt, den Weg.
- R9 sagt zu `kern.md` 1.4 das Falsche: `StateMachine` steht dort nicht. Dort steht, dass man eine Deklaration im Code beim Namen nennt, „(`(run Modus …)`)“, und dass sie in einer Island ausgewertet wird. Mit `states` hat der Korpus dafür kein Beispiel mehr; ob eine andere Deklaration es braucht, sagen NK und NI.
- Vier entschiedene Sätze über Dateien bekommen eine Ausnahme: [[FILE-02]] durch `LINE-10` (eine Spur braucht ihre Stelle), [[FILE-12]] durch `LINE-36` (jeder `Clip` eine Stimme), [[FILE-27]] durch `LINE-31` (`:size` zählt in einer Spur nicht) und [[FILE-76]] durch `LINE-38`. An ihrem Wortlaut ändert sich nichts.
- P16 und P17 gelten mit Karte 10 so: Mehr als vier Ticks auf einmal sind ein Sprung, vorwärts wie rückwärts, und eine Marke am Anfang eines Kreises zündet bei jedem Durchgang, wenn der Kreis länger ist als fünf Ticks.

## Nachtrag 4, 25.12.2026, 00:25 Uhr UTC: Wenn ein Wert fehlt

Zwei Pakete kamen vor diesem auf `main`: Löcher und Fehler ([[ADR-0125]]) und die offenen Fragen der zweiten Runde ([[ADR-0150]]). Seitdem kann ein Ausdruck in einem Tick ohne Wert bleiben, weil etwas scheitert oder weil an seiner Stelle noch ein Loch steht. Was ein `states` dann tut, sagte bisher niemand: Es ist eine Kernform, und die Sätze darüber zählen nur die auf, die es schon gab ([[FAIL-05]]). Ohne eigenen Satz bliebe das ganze `states` ohne Wert, sobald eine Bedingung fehlt; ein Pfeil, an dem jemand gerade schreibt, hielte die Show an.

**Drei Sätze mehr**

- `STATES-31`: „Fehlt in einem Tick der Wert hinter `:after` oder `:when` einer Zeile oder der ihres Ziels, trifft sie in diesem Tick nicht zu.“
- `STATES-32`: „Fehlt in einem Tick der Wert hinter `:events`, kommt in ihm kein Event an.“
- `STATES-33`: „Ein `states` beginnt in dem ersten Tick, in dem `start` einen Wert hat; bis dahin hat es keinen.“

Sie folgen dem, was für einen Ablauf schon gilt: Ein Warteschritt endet nicht in einem Tick, in dem seiner Bedingung der Wert fehlt ([[STEP-57]]), und ein `prev` ohne Startwert hat noch keinen ([[FAIL-09]]). Der Zustand gilt also weiter, und die anderen Pfeile gehen.

Dagegen spricht: Ein Pfeil, dessen Bedingung jedes Mal scheitert, geht still nie. `check` weist darum auf jede Stelle hin, an der etwas scheitern kann, und nennt den Zustand, der dann bleibt, wo er ist ([[FAIL-37]]).

**Was ohne neuen Satz gilt**

- `playhead` und `passed?` sind Operatoren mit Zustand: Fehlt ihnen ein Wert, stehen sie in diesem Tick ([[FAIL-03]]). In einem GPU-Körper sind sie jetzt `E-TYP-09`, weil sie eine Zeit halten ([[STATE-40]]); vorher hielt das Modell dort an.
- Ein Wert an einem `Key`, der scheitert, fehlt nur an den Stellen der Spur, die ihn brauchen ([[FAIL-02]]), und der Hinweis nennt, was von der Spur abhängt ([[FAIL-37]]).
- Ein Loch in einer `Timeline` ist kein Fehler ([[HOLE-02]]). Rechnen kann das Modell ein Programm mit einem Loch in einer Deklaration noch nicht; das gilt für jede Deklaration.
- Ein Zuordnungshinweis nennt eine Gruppe wie den Zweig eines `match` ([[SWAP-41]], [[STATES-28]]).
