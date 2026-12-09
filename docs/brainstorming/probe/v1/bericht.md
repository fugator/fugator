---
status: draft
date: 2026-12-02
---
# Machbarkeitsprobe: Regeln von Fuga als ausführbare Prüfung

Gebaut außerhalb des Repos, an einer Momentaufnahme des Korpus vom 02.12.2026 (nur gelesen). Dateien: `fuga_check.py` (die Probe), `gegenprobe.py` (Prüfung der Probe), dieser Bericht.

## 1 Ergebnis

Es geht, und es lohnt sich. Die statischen Regeln aus `kern.md` lassen sich als kleine Funktionen mit Regelkennung schreiben und am Korpus prüfen. Der Nutzen lag weniger im Bestehen der Fälle als in dem, was beim Hinschreiben nicht aufging: vier Fehler im Fehlerkorpus selbst, sechs Stellen, an denen `kern.md` eine Antwort schuldig bleibt oder sich widerspricht, und eine Vorbedingung, die bisher nirgends steht (Signaturen der Bibliothek, Abschnitt 5).

Die Probe deckt nur die einfachste der fünf Sorten von Regeln ab (statisch, also `check`). Auswertung, Hot-Swap und Abläufe sind nicht gezeigt.

## 2 Was gebaut wurde

| Schritt | Inhalt | Umfang |
| --- | --- | --- |
| Lesen | S-Ausdrücke mit Zeilennummern; `\|>` als Umschreibung nach K2 | rund 90 Zeilen |
| Fakten | Ein Durchgang über den Baum: Bindungen und ihre Abhängigkeiten, Zellen, Aufrufe, `for-each`, Delegates, Islands, Ports, und die Art jedes Werts (Raster mit Größe, GpuValue, Pool mit Domäne, Liste, Events, Seq) | rund 600 Zeilen |
| Regeln | 42 Funktionen über den Fakten, jede mit Code und Quelle. 26 tragen einen Code aus `fehler/README.md` (alle dortigen Codes), 16 stehen in `kern.md` 9.1, 9.2, 1.5 und anderswo, haben aber noch keinen Fehlerfall | 340 Zeilen |

Eine Regel sieht so aus:

```python
@regel('E-ZUSTAND-01', 'kern 4.5 Nr. 4 (E3)')
def zustand_ueber_events(F):
    for fe in F.foreachs:
        if fe['body'].state and any(k[0] == 'events' for k in fe['kinds']):
            yield fe['line'], 'Zustand im Koerper eines for-each ueber Events'
```

"Hat Zustand" (`kern.md` 3 Nr. 1) ist als kleinster Fixpunkt über die Aufrufe abgeleitet, Kausalität (4.1 Nr. 5) als Kreis im Graph der Bindungen ohne die Kanten durch `prev`.

## 3 Zahlen

**Fehlerkorpus (26 Fälle):** 24 liefern genau den erwarteten Code, 2 liefern ihn mit einem zweiten Fund (F16, F18; beide Funde sind echt, siehe 4.1). Im ersten Lauf waren es 22; F15 und F17 fehlten, weil ihre Typen nicht in der Datei stehen.

**Programme (56 Dateien: 41 Programme, 15 Projektdateien):** gelesen ohne Lesefehler; 245 `let`-Bindungen, 45 `prev` auf 44 Zellen (`swap-durchspiel.md` nennt 45), 45 `for-each`, 96 Delegates, 45 `defop`, davon 11 mit abgeleitetem Zustand. 17 Funde in 9 Dateien, alle von Hand nachgesehen (4.3).

**Gegenprobe 1, Reparatur:** Jeder Fehlerfall wurde so geändert, wie seine Meldung es vorschlägt. In 26 von 26 verschwindet der erwartete Code. Die Regeln schlagen also nicht bloß zufällig an.

**Gegenprobe 2, Eigenschaft statt Einzelfall:** "Eine `let`-Bindung umzubenennen ändert kein Urteil." Geprüft an allen 82 Dateien mit 278 umbenannten Bindungen: keine Abweichung. Das ist die Art Prüfung, die später für den Planer zählt (N1, Invarianten 1 und 7).

**Zwei Fehler der Probe,** die der Korpus aufgedeckt hat und die behoben sind: ein übergebener Operator vom Typ `Op` zählte nicht als Zustand (`24`, N24.1), und der Name in `(control x)` wurde als Ausdruck gelesen.

## 4 Befunde

### 4.1 Im Fehlerkorpus

| Nr | Fall | Befund |
| --- | --- | --- |
| P1 | F18 | Zweiter Fehler im Fall: Die Zelle `bs` hat nach ihrem Startwert den Typ Pool von `Boid`, der neue Wert ist ein Pool von `Boid2` (`kern.md` 3 Nr. 7). Der Fall prüft damit nicht allein E-GPU-04. |
| P2 | F16 | Zweiter Fehler im Fall: Die Schrittzahl `n` ist kein Literal, und `:max` fehlt (`kern.md` 6.3 Nr. 2). Die Meldung rät zu `readback` oder einer festen Zahl; beides braucht dazu `:max`, sonst bleibt ein Fehler. Auch `n 4` als Bindung ist dem Wortlaut nach "kein Literal". |
| P3 | W06 | Meldung und Programm passen nicht zusammen. Die Meldung sagt, die Zelle hänge an `(prev strokes …)` und gesendet werde `drawn`. Im Programm hängt sie an `drawn`, gesendet wird `strokes`. |
| P4 | F01 | Der Vorschlag "an einer Stelle `(prev …)` einsetzen" stimmt nur für die Vorwärtskante. Setzt man es in `b` ein (`(prev a 0.0)`), bleibt `a (+ b 1.0)` ein Vorwärtsverweis außerhalb von `prev`, also E-NAME-01. |
| P5 | F15, F17, W02, W03, W05 | Nicht selbsttragend: Der Typ von `(port kinect bodies)` und von `(port world strokes)` steht nicht in der Datei. Die Probe hilft sich mit zwei Annahmen (`.x` ist Float; Feldname in den Records des übrigen Korpus gesucht). |
| P6 | F04 | Benutzt `do`, über das nichts entschieden ist (`abgleich.md`: Schritte in Abläufen, NI). Nach `kern.md` 2 Nr. 12 ginge der Körper des `fn` auch als Folge. |
| P7 | F20 | Benutzt `:to` am Ausgangsport, das in `kern.md` 2 Nr. 8 nicht vorkommt (`18` benutzt es auch). Was "derselbe Wert-Port" in zwei Islands heißt, musste die Probe festlegen: gleicher Name und gleiches `:to`. |

### 4.2 In den Regeln (`kern.md`)

Jede Zeile ist eine Stelle, an der die Funktion eine Entscheidung brauchte, die der Text nicht trifft.

| Nr | Stelle | Frage |
| --- | --- | --- |
| R1 | 5.2 Nr. 4 gegen 9.2, erste Zeile | 5.2 Nr. 4 und E11 sagen für jeden Pool "kein `:key`". 9.2 nennt als Ausweg für `:key` am GPU-Pool `:domain :cpu`. Ist `:key` an einem CPU-Pool erlaubt? |
| R2 | 5.3 Nr. 3 | "`:else` ist Pflicht bei `mean`, `min-of`, `max-of`" trifft dem Wortlaut nach auch `mean` über ein Raster, das nie leer ist. Drei Stellen im Korpus schreiben es ohne: `32` Zeile 16, `projekt/tests/szenen` Zeile 18, F16. |
| R3 | 6.2 Nr. 4 (E9 Regel 5) | Gleich ist "derselbe Ausdruck", sonst prüft die Laufzeit. F06 erwartet aber einen Fehler beim Übersetzen. Es fehlt der dritte Fall: Wann stehen zwei verschiedene Ausdrücke statisch als ungleich fest? Die Probe nimmt: beide sind Literale. |
| R4 | 4.1 Nr. 5 | Wo liegt die Grenze zwischen E-KAUSAL-01 und E-KAUSAL-02? Auch `+` in F01 ist ein Operator. Die Probe nimmt: 02, wenn auf dem Kreis ein Operator mit Zustand liegt. |
| R5 | 4.1 Nr. 4 und 5 | Jeder Kreis ohne `prev` enthält einen Vorwärtsverweis. Welcher Code gilt, sagt keine Regel. Die Probe meldet den Kreis und unterdrückt E-NAME-01 für seine Namen. |
| R6 | 2 Nr. 1 | In `(control x)` und `(port insel x)` ist der Name kein Ausdruck. Darf eine Bindung heißen wie das Control oder der Port? Der Korpus tut es bei Ports (`strokes (port world strokes)` in `01`). Liest man den Namen als Ausdruck, wäre `wobble (control wobble)` ein Kreis. |

Bestätigt, nicht neu: Welche Slots von `draw` auf der GPU laufen, sagt nur die Signatur des Operators (E12, "Delegates mit Ebene"). Die Probe hält alle für GPU-Slots und trifft damit genau N36.6.

### 4.3 In den Programmen

| Datei | Fund | Stand |
| --- | --- | --- |
| `21` | `defsignal`, `defprocess`, `repeat`, `switch`, `lifecycle` | bekannt (`kern.md` 1.5, 10.4, K3) |
| `27` | `scan` | bekannt (10.4) |
| `39` | `defprocess` | bekannt (NI) |
| `02` Zeile 42 | `readback` ohne Startwert | bekannt (10.4) |
| `26` Zeilen 36, 37 | `mean` mit Delegate | bekannt (10.4) |
| `26` Zeilen 36, 37 | `:empty` statt `:else` | folgt aus N11, steht nicht in 10.4 |
| `32` Zeile 16, `projekt/tests/szenen` Zeile 18 | `mean` ohne `:else` | siehe R2 |
| `projekt/tests/szenen` Zeile 18 | `:run` ist ein `fn` und enthält Zustand | bekannt (P.21) |
| `08` Zeile 28 | dasselbe im `Test` von `smooth` | dort nicht vermerkt |
| `36` Zeile 58 | `String` im Slot von `draw-cards` | bekannt (N36.6) |

Die Probe hat die Liste in `kern.md` 10.4 unabhängig wiedergefunden, soweit sie Formen betrifft. Nicht geprüft sind dort die Punkte zur Zahl und Reihenfolge der Argumente (K1); dafür fehlen Signaturen.

Keinen Fund gab es bei Kausalität, Vorwärtsverweisen, Reinheit von Delegates außerhalb von `Test`, `:exact` mit GPU-Zustand, Zustand über Events und `:key` am GPU-Pool. Der Korpus hält diese Regeln ein.

## 5 Vorbedingung: Signaturen der Bibliothek

Viele Regeln hängen an Eigenschaften von Operatoren, die der Korpus nur benutzt und nirgends erklärt:

| Eigenschaft | gebraucht von |
| --- | --- |
| hat Zustand | E-ZUSTAND-01, E-REIN-01, E-LIFT-02, E-KAUSAL-02, W-ZUSTAND-01, W-ZUSTAND-02, W-HINWEIS-01 |
| ist Texel-Operator; Typen der Parameter | E-LIFT-01, E-LIFT-02, E-GROESSE-01 |
| Art des Ergebnisses (Raster, GpuValue, Pool, Seq) | alle GPU-Regeln, E-EXAKT-01, W-KOSTEN-01 |
| Ebene jedes Slots | E-GPU-03 |
| Zahl und Namen der Parameter | K1, "Sammlung statt Element" (W4) |

Die Probe trägt dafür eine Tabelle von Annahmen: 62 Operatoren der Bibliothek und 42 Rechenzeichen. Weitere 193 Köpfe im Korpus kennt sie gar nicht. Zwei Beispiele: `shimmer` (W01) ist nirgends definiert, und `smooth` (F08, F14, W02) steht nur in `08`, nicht in den Fällen; prüfbar sind diese Fälle nur, weil die Probe beide als Operatoren mit Zustand führt. Für `check` heißt das: Die Bibliothek (NM) braucht früh eine maschinenlesbare Liste von Signaturen, auch wenn die Operatoren selbst noch fehlen.

## 6 Was die Probe nicht zeigt

- Kein Typsystem. Sie kennt die Art eines Werts, keine Typen. Regeln, die Typen brauchen, fehlen: Sammlung statt Element (W4), `xfade` ohne `Lerp` (W9), Typ der Zweige eines `if`, Argumente nach K1.
- W-ZUSTAND-04 (W06) ist ein Muster, keine Regel: `fold` über Events auf eine Zelle, deren `prev` am Wert davor hängt.
- 26 von 26 ist an den Fällen entwickelt. Dagegen stehen nur die beiden Gegenproben und die 56 Programme als Kontrolle.
- Nichts zur Bedeutung: `prev`, Aktivierung, `entered?`, fehlende Werte (NE 5.2b), Umschreibungen, Zuordnung beim Swap. Dafür braucht es den Interpreter und den Planer.

## 7 Vorschlag für den Fugator-Chat

1. Die Probe als Entwurfswerkzeug neben `formen.py` legen und bei jeder neuen oder geänderten statischen Regel drei Dinge verlangen: eine Funktion mit Kennung, einen Fehlerfall, eine Reparatur.
2. Die Annahmen aus Abschnitt 5 in eine eigene Datei mit Signaturen ziehen (Vorarbeit für NM).
3. Fehlerfälle selbsttragend machen (Typen in der Datei) und auf einen Fehler pro Fall bringen (P1, P2, P5); P3 und P4 berichtigen.
4. R1 bis R6 entscheiden.
5. Danach die zweite Stufe: Referenz-Interpreter für den Kern auf der CPU mit `step(zustand, eingänge) -> (zustand', wirkungen)` nach N1, geprüft an den Umschreibungen aus `kern.md` 1.2 und an NE 5.2b; dann der Planer mit den Invarianten 1, 2 und 7.

Aufruf:

```
python3 fuga_check.py <korpus-ordner> [--json datei]
python3 gegenprobe.py <korpus-ordner>
```
