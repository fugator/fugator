# Croquet / Multisynq und verwandte Ansätze: Vergleich mit unserem Island-/Tick-Log-Modell

Stand: 24.11.2026. Grundlage sind Primärquellen: der Croquet-Quellcode (GitHub, Commit `0cc03eeb`, 12.11.2026), die offizielle Croquet-Doku, die WGSL-Spezifikation (Quelltext `gpuweb/gpuweb`, Commit `ca61f22c`, 21.11.2026), der wgpu/naga-Quellcode (Commit `1edb79d1`, 23.11.2026), die Doku von Photon, GGRS, Replicache und Apple sowie Blogposts der Entwickler.

**Legende zur Belastbarkeit**

- **[V-Code]**: im Quellcode selbst nachgelesen (Permalink mit Zeilennummer).
- **[V-Doku]**: in offizieller Doku oder Spezifikation nachgelesen.
- **[V-Sek]**: Sekundärquelle (Blog, Forum, Presse) oder Entwickleraussage ohne Code-Beleg.
- **[U]**: unsicher. Das ist eigene Inferenz, Gedächtniswissen oder etwas, das in dieser Sitzung nicht prüfbar war.

Hinweis: `multisynq.io` und `croquet.io/docs` waren aus der Rechercheumgebung nicht abrufbar (Proxy bzw. Client-Fehler). Aussagen zu Multisynq stützen sich deshalb auf den Croquet-Code, das npm-README und Multisynq-Posts auf mirror.xyz.

---

## 1. Kurzfazit

1. **Croquet ist im Kern genau unser Modell**, nur mit nur einer Island pro Session. Ein „Reflector“ (seit 2.0 im Code „Synchronizer“) stempelt eingehende Events mit seiner Wanduhrzeit und einer Sequenznummer und verteilt sie. Heartbeat-Ticks schieben die Zeit vor, wenn keine Inputs kommen. Jeder Client rechnet deterministisch nach. Der Reflector rechnet nicht und kennt den Anwendungszustand nicht. Er kennt aber Snapshot-URL, Message-Log seit dem Snapshot, Sequenznummer, Zeit und eine „timeline“-ID. **[V-Code]**
2. **Was Croquet hat und wir noch nicht explizit haben:**
   - Divergenzerkennung per Hash-Abstimmung aller Clients vor jedem Snapshot, mit Mehrheitsentscheid und Diff-Tool.
   - Code-Hash als Teil der Session-Identität.
   - Eine eigene deterministische Math-Bibliothek für Transzendente.
   - Lokal erzeugte Zwischenticks („tps multiplier“) mit serverseitiger Nachrichtenverzögerung.
   - Dateiablage großer Daten nur als Handle im Log (Data API).

   **[V-Code]/[V-Doku]**
3. **Wo wir bewusst abweichen und das gut begründen können:**
   - Fester Tick statt Wanduhr-Millisekunden.
   - Getypte Ports und Kurvensegmente statt untypisierter Events mit Rate-Limit.
   - Mehrere Islands mit eigenen Join-Modi.
   - Lokale Snapshots statt Cloud-Snapshots.
   - Echtes Failover mit Zeugen. Croquet setzt nur auf persistierten Session-Zustand und „seamless rejoin“ oder Neustart.
4. **Was Croquet gar nicht löst, wir aber brauchen:**
   - Bildsynchrone Darstellung über mehrere Viewer. Croquet hat keine Presentation Delay und keine Uhrsynchronisation zwischen Clients; `extrapolatedNow()` ist laut Doku ausdrücklich „ohne Smoothing“.
   - GPU-Determinismus.
5. **GPU-Bitgenauigkeit ist über verschiedene GPUs per Spezifikation nicht garantiert.** WGSL erlaubt beliebige Rundungsrichtung (auch bei +, −, ×), Reassoziation, Fusion (FMA) und Flush-to-Zero. `sin`/`cos` haben nur einen absoluten Fehler von 2⁻¹¹. naga gibt keine Contraction-Sperren aus, und wgpu kompiliert auf Metal mit den Apple-Defaults (Fast Math an). Bitgenau über GPU-Modelle geht realistisch nur mit Integer-/Fixed-Point-Arithmetik. **[V-Doku]/[V-Code]**

---

## 2. Croquet / Multisynq: Stand 2026

| Punkt | Befund | Status |
|---|---|---|
| Ursprung | Croquet Project ab Ende 2001 (Smith, Kay, Reed, Raab), erster Code Januar 2002, SDK 1.0 beta am 18.04.2006, Open Cobalt bis 2009. Danach die kommerzielle Linie Qwaq → Teleplace → Immersive Terf. | [V-Sek] Wikipedia |
| Paper 2003 | D. A. Smith, A. C. Kay, A. Raab, D. P. Reed: „Croquet – A Collaboration System Architecture“, C5 2003, Kyoto, IEEE CS, ISBN 0-7695-1975-X | [V-Doku] Bibtex researchr. Den Volltext konnte ich nicht abrufen [U]. |
| TeaTime | Reeds Zeit-/Objektmodell: „active objects that have the capability of temporal reflection“, Replikation von Berechnung (OOPSLA 2005). Geht auf Reeds Dissertation von 1978 zurück („Naming and Synchronization in a Decentralized Computer System“). Laut Wikipedia nutzte das ursprüngliche TeaTime eine verteilte Two-Phase-Commit-Koordination und deadline-basiertes Scheduling. | [V-Doku] OOPSLA-Seite; Rest [V-Sek] |
| Heutiges SDK | `croquet/croquet` auf GitHub, **Apache-2.0**. Enthält den Client (`packages/croquet`, intern weiterhin „teatime“) **und den Reflector als Node.js-Server** (`packages/reflector`) sowie „Croquet-in-a-Box“ (Docker: Reflector, Webserver, Dateiserver). Letzter Commit 12.11.2026, also aktiv. Version 2.0.0 erschien am 08.04.2025, 2.0.4 am 09.06.2025, `@dev` steht bei 2.0.5-1. Die Apache-Lizenz kam mit 2.0.0-43. | [V-Code] Repo, CHANGELOG |
| Multisynq | Laut README eine auf Croquet basierende Client-Bibliothek (`@multisynq/client`, Apache-2.0), die über das „Multisynq DePIN network“ synchronisiert. Server sollen nahe dem ersten Nutzer der Session gewählt werden und verarbeiten keine Anwendungsdaten. Die Ende-zu-Ende-Verschlüsselung läuft über das Session-Passwort. | [V-Doku] npm-README |
| Betreiber | „Multisynq Foundation“, mit Croquet Labs als „technical partner“, der die Kerntechnik entwickelt. Synchronizer betreiben „Synqers“ gegen Token-Anreize (DePIN). Die Eigenangaben nennen 15–30 ms Latenz als Ziel und 25 $/TB. | [V-Sek] mirror.xyz-Posts ohne Datum; Zahlen sind Marketing |
| DePIN im Code | Code-Pfade für DePIN sind vorhanden: Snapshots alle 5 min Teatime, WebRTC/ICE zum Synchronizer, Session-Zustand in einem „session DO“ (vermutlich ein Cloudflare Durable Object), Audits. | [V-Code] `controller.js` L192, `reflector.js` L106, L818ff. Dass „DO“ Durable Object heißt, ist [U]. |
| Status Ende 2026 | Das Repo ist aktiv. Den Betriebszustand des DePIN-Netzes und das Preismodell 2026 konnte ich nicht verifizieren, weil multisynq.io nicht erreichbar war. Für uns ist das aber unerheblich, denn der Reflector ist selbst hostbar. | [U] |

**Folgerung für uns:** Den Reflector-Code (rund 4200 Zeilen JS) kann man als Referenzimplementierung lesen und auch zum Testen nutzen. Wir brauchen ihn aber nicht als Abhängigkeit.

---

## 3. Croquet im Detail

### 3.1 Reflector: Zeit, Reihenfolge, Heartbeat, Zustand

- **Stempeln bei Ankunft:** `SEND()` ruft `advanceTime()` auf und überschreibt dann `message[0] = time` und `message[1] = ++seq` (uint32, mit Wraparound). Danach geht die Nachricht an alle Clients und wird zusätzlich in `island.messages` gepuffert. Die Zeit ist `Math.floor((performance.now() − start) · scale)`, also ganzzahlige Millisekunden der **Server-Wanduhr**. [V-Code] [`reflector.js` L2169–2213, L2962–3040](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/reflector/reflector.js#L2962)
- **Reihenfolge:** Es gibt genau eine Sequenz pro Session, Ankunftsreihenfolge, keine Fairness und keine Quell-Zeitstempel. Der Client verlangt lückenlose Sequenz (`externalSeq + 1`), sonst bricht er ab. [V-Code] `vm.js` L734–737
- **Heartbeat:** `TICK()` per `setInterval`. Ticks gehen nur an Clients, die verbunden sind und **keinen Sendepuffer-Rückstau** haben (`!client.bufferedAmount`). Hört niemand zu, rückt die Zeit nicht vor. Der Server-Default ist 200 ms, der Client fordert im Normalfall 20 tps an (Maximum 60, Minimum 1 Tick pro 30 s). [V-Code] [`reflector.js` L3280–3310](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/reflector/reflector.js#L3280), `session.js` L98, `controller.js` L2131–2145
- **Lokale Zwischenticks (`tps: "20x3"`):** Der Client erzeugt selbst `multiplier` Ticks pro Server-Tick. Damit dabei keine Server-Nachricht in die Vergangenheit eines lokal schon erzeugten Ticks fällt, setzt der Reflector `island.delay`. Nachrichten werden dann bis `lastTick + delay` zurückgehalten (`DELAY_SEND`). Das entspricht konzeptionell unserem Problem „Heartbeats mit 120 Hz sind teuer“. [V-Code] `controller.js` L2131–2145, `reflector.js` L2998–3001, L3326–3339
- **Zeitskalierung:** Der Reflector kann die Inselzeit mit `scale ∈ [1/64, 64]` gegenüber der Wanduhr skalieren. Laut Kommentar senden aktuelle Clients aber kein `scale` mehr. [V-Code] `reflector.js` L187f., L3326ff.
- **Kennt der Reflector Zustand?** Den Anwendungszustand nicht, denn alles ist Ende-zu-Ende-verschlüsselt (Freudenberg 2021: „Our servers cannot peek into the snapshots“). Er kennt aber Metadaten: die Snapshot-URL, Zeit und Sequenz des Snapshots, alle Nachrichten seit dem letzten Snapshot (`MAX_MESSAGES = 100000`, ab 60000 fordert er Snapshots an), die persistente URL und die `timeline`-ID. Außerdem führt er die „TUTTI“-Abstimmungen (Tallies) durch. „Stateless“ in der Doku heißt also „ohne Anwendungslogik“, nicht „ohne Zustand“. [V-Code] `reflector.js` L185f., L2362–2392, L3049–3105; [V-Doku] Tutorial 2.1

### 3.2 Model/View, „Islands“, future messages, Zeitquantisierung

- **Model/View:** „The view can read from the model, but can't write to it.“ View→Model-Events laufen über den Reflector, alle anderen Events (Model→View, Model→Model, View→View) bleiben lokal. [V-Doku] Tutorial 2.1
- **„Island“:** Historisch (Squeak-Croquet) war eine Island die replizierte Objektmenge. Im heutigen Code heißt die Session-Datenstruktur im Reflector noch `island`. **Pro Session gibt es genau eine VM bzw. Island.** Mehrere Islands mit unterschiedlichen Raten oder Join-Modi gibt es in Croquet nicht. [V-Code] `reflector.js` L2363ff.
- **Simulationszeit:** „Simulation time only advances when a heartbeat tick is received.“ `this.now()` ist zwischen zwei Ticks konstant. Echtzeit ist im Model gesperrt, denn `Date.now` wird im Model-Kontext durch VM-Zeit ersetzt. [V-Doku] Tutorial 2.5; [V-Code] `vm.js` L59ff.
- **future messages:** `this.future(ms).method()` legt eine Nachricht in die VM-interne Priority-Queue, die nicht übers Netz geht. Das Intervall darf gebrochen sein (z. B. `1000/60`) und ist unabhängig von der Tick-Rate. Sortiert wird nach Zeit, interne Nachrichten vor externen, dann nach Sequenz (intern `2·n`, extern `2·n+1`). [V-Doku] Tutorial 2.5; [V-Code] [`vm.js` L750–758, L1493–1507](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/vm.js#L1493)
- **Quantisierung:** Externe Events liegen auf ganzzahligen Millisekunden der Reflector-Uhr, interne future-Zeiten sind beliebige Floats. Einen festen Simulationstakt gibt es nicht. Der wird per Konvention durch `future(…)`-Tick-Schleifen gebaut. [V-Code]/[V-Doku]
- **Code als Daten:** Seit 2.0 gibt es **QFuncs**, serialisierbare Funktionen mit Quelltext und eingefrorener Umgebung, die beim Laden eines Snapshots neu kompiliert werden. Das ist die Basis für Live-Programmierung (Microverse, LIVE 2022). [V-Code] `vm.js` L107–125; [V-Doku] SPLASH-LIVE-2022-Abstract

### 3.3 Snapshots und Late Join

- **Wer erzeugt Snapshots?** Ein Client stößt einen „poll for snapshot“ an, sobald er rund 5 s CPU-Zeit simuliert hat (`SNAPSHOT_AFTER_CPU`, im DePIN-Modus zusätzlich alle 5 min Teatime) oder sobald der Reflector per `REQU` dazu auffordert. Der Reflector reflektiert den Poll höchstens alle 5 s. Wenn der Reflector einen Snapshot erzwingt, starten nur die drei lexikographisch kleinsten viewIds den Poll. [V-Code] `controller.js` L190–194, L725–741
- **Abstimmung vor dem Upload:** Der Poll wird **innerhalb der Simulation** an derselben Simulationszeit auf allen Clients ausgeführt. Jeder Client berechnet `vm.getSummaryHash()`, im Code „the expensive snapshot-related part“, und sendet ein TUTTI-Vote `{hash, cpuTime, viewId}`. Der Reflector sammelt die Votes höchstens 1 s lang (`TALLY_INTERVAL`) und verteilt die Tally. Danach gilt:
  - Bilden die Hashes mehr als eine Gruppe, loggt jeder Client „Session diverged!“.
  - Die Mehrheit ist Konsens; bei Gleichstand gewinnt der lexikographisch kleinere Hash.
  - In jeder Hash-Gruppe lädt nur das Mitglied mit der kleinsten cpuTime hoch. Minderheiten laden mit `dissidentFlag` hoch, damit der Reflector diesen Snapshot nicht an Neue ausliefert.

  [V-Code] [`controller.js` L744–855](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/controller.js#L744), `reflector.js` L189
- **Format und Verteilung:** Snapshots sind JSON der gesamten VM, inklusive Future-Queue und Random-State. Sie werden gzip-komprimiert, mit dem Session-Schlüssel verschlüsselt, auf einen **Dateiserver** hochgeladen (Pfad enthält appId, codeHash, Zeit, Sequenz und Hash) und dem Reflector als URL gemeldet (`SNAP`). [V-Code] `controller.js` L857–953
- **Late Join:** Der Reflector schickt `SYNC` mit der Snapshot-URL und **allen Nachrichten seit dem Snapshot**. Der Client lädt, spult schnell vor und baut dann die View auf. Die Rechenzeit pro Frame ist auf `MAX_SIMULATION_MS = 200` begrenzt; danach wird über mehrere Frames verteilt. [V-Code] `reflector.js` README, L2585–2640; `controller.js` L208, L2328ff.
- **Verifikation beim Join:** Der Hash steckt im Pfad und in `meta.hash`. Eine explizite Prüfung nach dem Download habe ich im Join-Pfad nicht gesehen. Die eigentliche Absicherung ist die Mehrheitsabstimmung vor dem Upload. [V-Code] für die Abstimmung, [U] für das Fehlen einer Download-Prüfung
- **Größenprobleme:**
  - Die Doku räumt ein: „The snapshot code is currently unoptimized, so you may experience a performance hitch when the snapshot is taken… if your model is very large.“ [V-Doku] Tutorial 2.7
  - Gilad Bracha (Newspeak auf Croquet, 2025): Croquet „snapshots rather frequently and offers no way to control this frequency“. Außerdem stößt man an Event-Größenlimits, sodass große Daten über einen Handle laufen müssen. [V-Sek] Paper „Online Collaboration for Free“
- **Persistenz über Code-Versionen:** Die Session-ID ist ein Hash aus persistentId, developerId, Parametern, **Code-Hash** und Croquet-Version. Neuer Code ergibt eine neue Session. Was eine Codeänderung überleben soll, muss über `persistSession()` explizit gesichert werden (stableStringify, Hash, Upload). [V-Code] `controller.js` L483, `vm.js` L1337ff.; [V-Doku] Tutorial 1.4 „Global Constants … contribute to the hash“

### 3.4 Determinismus in JavaScript

- **Eigene Math-Bibliothek `@croquet/math`** („Deterministic float math functions based on stdlib-js“):
  - Im Model-Kontext werden `acos … tanh`, `exp`, `log`, `cbrt` usw. **durch stdlib-js-Implementierungen ersetzt**. `Math.*` wird so gepatcht, dass es im Model die stdlib-Variante und in der View die native Variante nimmt.
  - `pow` hat einen eigenen Workaround: Ganzzahlexponenten 1–4 werden ausmultipliziert, sonst gilt `exp(log(x)·y)`. Der Code-Kommentar begründet das so: „even on integer cases, the base Math.pow can be inconsistent across browsers (e.g., 5,-4 giving 0.0016 or 0.0015999999999999999)“; außerdem gibt es einen iOS-Safari-Bug mit stdlib-`pow`.

  [V-Code] [`math/math.js`](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/math/math.js), `vm.js` L40–57
- **Zufall:** `Math.random()` im Model ist ein geseedeter `seedrandom`-Strom, dessen Zustand im Snapshot liegt. [V-Code] `vm.js` L2, L486
- **Basisarithmetik:** Hier verlässt man sich auf ECMAScript (IEEE-754 binary64, roundTiesToEven). Freudenberg 2021: „The ECMAScript standard provides the semantic guarantees we need to achieve bit-identical execution across all platforms.“ Auch die WGSL-Spec hält fest, dass ECMAScript roundTiesToEven nutzt. [V-Sek]/[V-Doku]
- **Weitere Leckstellen:** Es dürfen keine Funktionen im Model gespeichert werden (außer QFuncs). `charset="utf-8"` ist nötig für identisches Code-Hashing. Laut Bracha brechen Browser-Zustände wie localStorage den Lockstep. [V-Doku]/[V-Sek]
- **Divergenzerkennung:** Sie läuft nur über die Snapshot-Abstimmung (höchstens alle 5 s). Es gibt **keine automatische Reparatur**: Die Session loggt „diverged“ und bietet `CROQUETVM.debugDiverged()` an, um zwei divergierte Snapshots als JSON zu diffen. Die Minderheit läuft weiter. [V-Code] `controller.js` L794–800, L955–990; `vm.js` L1272–1280

### 3.5 Latenz, Vorhersage, schlechte Verbindungen

- **Basislatenz:** Ein Input wirkt erst nach dem Roundtrip über den Reflector. Der Reflector wird **nahe dem ersten Nutzer** gewählt. Für das DePIN-Netz nennt Multisynq 15–30 ms als Ziel (Eigenangabe). [V-Doku] npm-README; [V-Sek] mirror.xyz
- **Kern ohne Vorhersage:** Im Croquet-Kern gibt es keine Prediction und keinen Rollback. Die View-Glättung ist Sache der App: Tutorial 1.4 interpoliert in der View bei nur 2 Model-Updates pro Sekunde. Dazu gibt es `extrapolatedNow()` = `externalNow` + lokale Zeit seit dem letzten Stempel, „no smoothing to reconcile local time with reflector time“. [V-Doku] Tutorial 1.4, [V-Code] `view.js` L353–369
- **Worldcore (Framework auf Croquet):** Avatar-Pawns führen Bewegungsbefehle **spekulativ lokal** aus und blenden danach weich zur echten Actor-Position. Empfohlen wird, Geschwindigkeit bzw. Spin statt Positionen zu senden, damit der Actor in seinem eigenen Tick integriert. Dazu kommen gedrosselte Varianten von `moveTo`. Das entspricht unserem `:local-predicted`-Overlay und unseren Kurvensegmenten. [V-Doku] Worldcore `PM_Avatar`
- **Rate-Limit:** `eventRateLimit` liegt bei 20/s (1–60). Darüber werden Events gebündelt; zu viele Bündel führen zur Trennung. [V-Code] `session.js` L101, `controller.js` L493–496, L1879ff.
- **Schlechte Verbindung:**
  - Steigt der Backlog (`externalNow − now`) über eine Schwelle (mindestens 200 ms bzw. 0,1·msPerTick bis 2 s bzw. 0,2·msPerTick), wird `synced=false` publiziert und die Standard-UI legt ein Overlay über die Szene.
  - Bei Verbindungsabbruch greift `rejoinLimit` (Default 1000 ms): Ausgehende Sends werden gepuffert, und der Client versucht einen „seamless rejoin“.

  [V-Code] `controller.js` L200–205, L307–313, L1337–1430; [V-Doku] `session.js` L100

### 3.6 Reflector-Ausfall und Failover

- **Kein Standby, kein Konsens:**
  - Der Reflector schreibt periodisch `latest.json` in einen GCP-Bucket: Snapshot-URL plus nachgelagerte Nachrichten plus speicherbare Insel-Eigenschaften, darunter `timeline`. Im DePIN-Modus streamt er Updates an das Session-DO.
  - Ein neuer Reflector, auch ein anderer Knoten, nimmt die Session aus diesem Zustand wieder auf. Wichtig: `island.scaledStart = now − island.time/scale`, das heißt **die Simulationszeit läuft vom gespeicherten Wert weiter. Die Ausfallzeit wird übersprungen, nicht nachgeholt.**

  [V-Code] [`reflector.js` L2441–2513, L3490–3510](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/reflector/reflector.js#L2476)
- **Client-Seite:** Ein „seamless rejoin“ ohne Neuaufbau der View ist nur möglich, wenn vier Bedingungen gelten:
  - gleiche `timeline`,
  - keine Lücke zwischen der eigenen letzten Sequenz und dem SYNC,
  - der Reflector ist nicht älter als die eigene VM (der Code-Kommentar nennt ausdrücklich „presumably due to reflector crash and restart“),
  - die Reflector-Zeit ist nicht kleiner als die zuletzt gesehene.

  Andernfalls folgt ein **Reboot von Model und View aus dem Snapshot**. Nachrichten, die der abgestürzte Reflector schon verteilt, aber noch nicht persistiert hatte, sind damit verloren. Clients, die sie gesehen haben, müssen neu starten. [V-Code] [`controller.js` L1337–1400](https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/controller.js#L1337)

### 3.7 Grenzen und Erfahrungsberichte

- Snapshot-Hänger bei großen Models, keine Kontrolle über die Snapshot-Frequenz, Event-Größenlimits. [V-Doku] Tutorial 2.7; [V-Sek] Bracha 2025
- Bracha 2025: „a collaborative application that relies on web browser/JS state directly cannot function reliably“. Offline-Arbeit ist nicht möglich, Clients „are then frozen until they come back online“. [V-Sek]
- Der Langsamste bremst nicht die anderen, fällt aber selbst zurück und zeigt dann das Overlay. Tick-Rückstau führt dazu, dass er keine Ticks mehr bekommt. [V-Code]
- Die Divergenzerkennung ist grob (Intervall mindestens 5 s) und rein diagnostisch. [V-Code]

---

## 4. Vergleichstabelle Croquet ↔ unser Modell

| Aspekt | Croquet (2.x) | Unser Modell | Bewertung |
|---|---|---|---|
| Ordnungsinstanz | Reflector stempelt Zeit und Sequenz bei Ankunft, eine Sequenz pro Session | Server ordnet nach Ankunft und vergibt Ticks, ein Log pro Island | **übernehmen**. Ergänzen: Quell-ID und Quell-Sequenz pro Input (Deduplizierung bei Failover, siehe §7.5) |
| Zeitbasis | ganzzahlige ms der Server-Wanduhr; Model-Zeit als Float-ms | fester Tick (z. B. 120 Hz), Zeit und dt aus dem Log | **abweichen begründet**: Fester Tick ist für GPU-Integratoren, Kurvenauswertung und Reproduzierbarkeit nötig. Croquet baut Takte per `future()` nach |
| Zeitfortschritt ohne Input | Heartbeat-Ticks (Default 20 tps, max. 60); optional lokale Zwischenticks mit Reflector-Delay | leere Ticks | **übernehmen, aber komprimieren**: Leere Ticks nicht einzeln senden, sondern als „Ticks bis n sind frei“ auf einem Heartbeat mit 30–60 Hz. Das entspricht dem Croquet-Prinzip „tps multiplier + delay“ (§3.1) |
| Replikationseinheit | eine VM pro Session | mehrere Islands mit eigenem Modus | **abweichen begründet**. **Offen:** Ordnung und Kausalität von Nachrichten *zwischen* Islands mit verschiedenen Ticks |
| Scheduling in der Zukunft | `future(ms)` lokal, deterministische Queue (Zeit → intern vor extern → Sequenz) | nicht explizit beschrieben | **übernehmen** als Sprachprimitive in Tick-Einheiten, mit dokumentierter Tie-Break-Regel |
| Model/View | View liest, schreibt nur über Events; Model→View lokal | Render-Islands lesen die Welt interpoliert | **übernehmen** (identisch) |
| Input-Repräsentation | untypisierte Events; Rate-Limit 20/s plus Bündelung | getypte `:in`-Ports, Log-Schema; Kurvensegmente mit Tail | **abweichen begründet** (kompakter, schemafähig). Worldcore bestätigt die Richtung: Raten statt Positionen senden |
| Snapshot-Erzeugung | periodisch, Hash-Abstimmung, ein Mitglied der Mehrheit lädt verschlüsseltes JSON auf einen Dateiserver | lokal pro Viewer, Übertragung nur bei Late Join | **teilweise übernehmen**: lokal ist gut für GPU-Größen. Die **Hash-Abstimmung zum Snapshot-Tick** sollten wir übernehmen |
| Late Join | Snapshot plus alle Nachrichten seit dem Snapshot, schnell vorspulen, Rechenbudget pro Frame | `:continue` / `:reset` / `:resimulate` plus Crossfade | **abweichen begründet** (feiner). Croquet kennt nur Resimulate |
| Snapshot-Verifikation | Mehrheitsvote vor Upload; Dissidenten-Snapshots werden nicht ausgeliefert | offen | **übernehmen**: Snapshot nur von einem Viewer, dessen Hash zum Tick der Mehrheit entspricht |
| Divergenzerkennung | Summary-Hash beim Snapshot-Poll (mindestens 5 s), Mehrheit, Diff-Tool; keine Reparatur | offen | **übernehmen und erweitern**: häufigere billige Hashes (§7.2) und automatische Reparatur der Minderheit |
| Deterministische Mathematik | stdlib-js-Transzendente, eigenes `pow`, geseedeter RNG, `Date` gepatcht | offen | **übernehmen** (Rust: eigene bzw. `libm`-Funktionen, kein Fast Math, keine Contraction; GPU siehe §6) |
| Code-Identität | Code-Hash ist Teil der Session-ID; Persistenz über `persistSession` | nicht erwähnt | **übernehmen, aber für Live-Coding anpassen**: Codeänderungen als Log-Einträge (§8.1) |
| Lokale Vorhersage | Kern: keine. Worldcore: spekulative Pawns plus Blend | `:local-predicted`-Overlay, kein Rollback | **übernehmen** (identische Idee) |
| Render-Interpolation | App-seitig; `extrapolatedNow()` ohne Smoothing | Render-Islands im Display-Takt, Funktionen der Zeit direkt | **übernehmen**. Bei uns zusätzlich: synchroner Zeitbezug über Viewer (§7.1) |
| Ausgaben nach außen | Model kann kein I/O; jede View würde senden, die App muss selbst wählen | ein Emitter, deterministische Message-IDs | **unser Modell ist expliziter**, beibehalten |
| Große Medien | Data API: Upload auf Dateiserver, nur Handle im Model (E2E-verschlüsselt) | nur Verweis im Log | **übernehmen**, inhaltsadressiert (§7.4) |
| Failover | Zustand in `latest.json`/DO; neuer Reflector macht weiter, Zeit läuft ab gespeichertem Wert (Ausfall übersprungen); Clients rejoinen seamless oder starten neu; nicht persistierte Nachrichten gehen verloren | Standby mit Log- und Actor-Replikation, Viewer als Zeugen, Welt hält an, dann Aufholen mit leeren Ticks | **abweichen begründet** (Live-Show verträgt keinen Reboot). **Offen:** Aufholen oder Überspringen (§7.6) |
| Presentation Delay | keine; jeder rendert, sobald er hat | offen | **abweichen nötig**, weil wir bildsynchrone Projektion brauchen (§7.1) |
| Langsame Clients | Backlog führt zu `synced=false` und Overlay; Budget 200 ms pro Frame | nicht beschrieben | **offen**. Budget- und Degradationsstrategie pro Viewer nötig |
| Transport | WebSocket; im DePIN-Modus WebRTC | LAN, mehrere Rechner | **offen**. Auf LAN bietet sich UDP/QUIC mit redundanten Inputs an (Fiedler, §5) |

---

## 5. Verwandte Ansätze (kurz)

| System | Ordnung / Zeit | Input-/Presentation Delay | Desync-Erkennung | Mathematik | Quelle |
|---|---|---|---|---|---|
| **Age of Empires** (1997/2001) | Peer-Lockstep, „communications turns“ von ca. 200 ms; Befehle aus Turn n laufen in n+2 | **adaptiv**: Der Host setzt Turn-Länge und Framerate jeden Turn aus Ping und Framerate aller; schnell steigen, langsam sinken. Lehre: „consistent 500 ms“ ist besser als schwankende Latenz | Checksummen über Welt, Objekte, Pathfinding und Targeting; bei Abweichung „out of sync“ und Spielstopp | Disziplin: kein lokaler Zustand, getrennte RNG-Ströme für Sim und Nicht-Sim | [V-Sek] Bettner/Terrano, Gamasutra 2001 |
| **Factorio** | deterministischer Lockstep, nur Inputs; 2015 noch P2P | fester „latency“-Puffer, um den alle lokalen Aktionen verzögert werden; der Langsamste bremst alle | Debug-Modus mit CRC über die ganze Map pro Tick; im Betrieb: Desync führt zu Trennung, Download des Server-Saves, Desync-Report und Reconnect | (keine Primärquelle zu Float gefunden) | [V-Sek] FFF #47 (2014), #76 (2015), Wiki „Desynchronization“ |
| **Photon Quantum 3** | game-agnostischer Server: Timing, Clock-Sync, ersetzt zu spät kommende Inputs (`HardTolerance`), signiert den Input-Strom; Server-Simulation optional | **ping-abhängig**: `Offset Min` und `Offset Ping Start` (ab welchem Ping Delay einsetzt), dazu Zeitkorrektur (`Offset Correction Limit`, `Correction Send Rate`); Predict/Rollback (`Rollback Window`) | `Checksum Interval` (nur in Entwicklung), „Checksum Cross Platform Determinism“ teuer, nur zum Debuggen | **Fixed-Point Q48.16 (`FP`)** statt float | [V-Doku] Quantum-Intro, Config Files, Server-Client-Role |
| **Quantum Late Join** | Snapshot = plattformunabhängiger Blob nach verifiziertem Tick: lokaler Snapshot (höchstens 10 s alt), **Buddy-Snapshot** von einem anderen Client (Server verteilt die Last, fragmentiert, Timeouts 10/20 s) oder Server-Plugin; Input-Replay von Anfang an nur als Notlösung (Server-History rund 10 min) | | | | [V-Doku] Quantum 3 Reconnecting |
| **GGRS** (Rust, GGPO-artig) | P2P-Rollback | `with_input_delay` (fest, Default 0), `with_max_prediction_window` (Default 8; 0 = Lockstep) | `with_desync_detection_mode`: Checksummen-Vergleich unter Peers im Intervall; `SyncTestSession` mit `check_distance` | Sache der App | [V-Doku] docs.rs ggrs 0.13 |
| **Unreal Engine 5** Networked Physics | serverautoritativ: Default, Predictive Interpolation oder **Resimulation** (Client voll vorausgesagt, History-Cache, bei Abweichung Rewind und Resim, Render interpoliert) | | Zustandsvergleich mit dem Server-State | kein Determinismus vorausgesetzt | [V-Doku] Epic „Networked Physics Overview“ |
| **Unity** (DOTS/Burst) | Netcode for Entities: serverautoritativ mit Prediction | | | Cross-Platform-Determinismus von Burst laut Community „on hold“; Community-Tests: nur Trigonometrie inkonsistent | [V-Sek] Unity-Forum 2022/23 [U] |
| **Replicache** | Server autoritativ; Client-Mutationen mit sequentieller ID, Server respektiert die Reihenfolge pro Client; bei Pull Rewind auf Server-Stand und Replay der Pending-Mutationen (Rebase) | Latenz durch spekulative Mutators verborgen | entfällt (Server-State ist Wahrheit) | | [V-Doku] Replicache „How it works“ |
| **Box2D v3** (CPU) | | | CI-Test „Falling Hinges“ pro PR | **eigene `sin`/`cos`/`atan2`-Approximationen**, `-ffp-contract=off`, nie Fast Math; Float statt Fixed-Point; M2 und Ryzen identisch | [V-Sek/Entwickler] Catto, Aug. 2024 |
| **Rapier** | | | | `enhanced-determinism` (nicht mit `simd8`), IEEE-754-2008-konforme Ziele inkl. WASM, Transzendente aus nalgebra-Traits statt std | [V-Doku] rapier.rs |
| **Gaffer on Games** | Lockstep über UDP mit **redundanten Inputs** bis zum Ack | fester Playout-Delay-Buffer von 100 ms; adaptiv wäre besser, ist aber „reasonably complicated“ | | Float-Determinismus nur „yes, if…“: gleiche Binary und Architektur, keine automatische FMA, Vorsicht bei Transzendenten | [V-Sek/Entwickler] Fiedler 2010, 2014 |

**Muster:**

- Presentation/Input Delay ist in Produktionssystemen **ping-adaptiv mit Hysterese** (AoE, Quantum) oder bewusst fest (GGRS, Factorio, Fiedler).
- Desync-Checksummen laufen in Produktion **sparsam**, in Entwicklung **pro Tick**.
- Für plattformübergreifenden Determinismus gibt es zwei Wege: entweder **Fixed-Point** (Quantum) oder **Float mit eigenen Transzendenten und ohne Contraction** (Box2D, Croquet, Rapier).

---

## 6. GPU-Determinismus über GPUs und Treiber

### 6.1 Was die Spezifikationen erlauben

**WGSL** (W3C CRD vom 6.11.2026, Quelltext-Commit `ca61f22c`) [V-Doku]:

- „No rounding mode is specified. An implementation may round an intermediate result up or down.“ Auch „correctly rounded“ heißt in WGSL nur „nächster Nachbar oben **oder** unten“. Damit sind selbst `x+y`, `x−y` und `x*y` nicht bitgenau über Implementierungen garantiert. (§15.7.2/15.7.4, `index.bs` L14351ff., L14434ff.)
- **Flush-to-Zero:** Ein- und Ausgaben aller Operationen der Accuracy-Tabelle dürfen geflusht werden.
- **Finite Math Assumption:** Inf/NaN zur Laufzeit ergeben einen „indeterminate value“; `min` und `max` können sich bei NaN überraschend verhalten.
- **Vorzeichen von Null** darf ignoriert werden.
- **Reassoziation und Fusion:** „An implementation may reassociate operations. An implementation may fuse operations if the transformed expression is at least as accurate as the original formulation.“ Der Builtin `fma()` darf umgekehrt *unfusioniert* ausgeführt werden. (§15.7.5, L14721ff.)
- **Genauigkeit (f32):**

  | Operation | Genauigkeit |
  |---|---|
  | `x/y` | 2,5 ULP |
  | `sin`/`cos` | absoluter Fehler 2⁻¹¹ auf [−π, π], außerhalb undefiniert |
  | `exp`/`exp2` | 3 + 2·\|x\| ULP |
  | `log`/`log2` | absolut 2⁻²¹ auf [0,5; 2], sonst 3 ULP |
  | `pow` | geerbt von `exp2(y*log2(x))` |
  | `sqrt` | geerbt von `1/inverseSqrt` (2 ULP) |
  | `atan` | 4096 ULP |
  | `dot` | geerbt (Summationsreihenfolge offen) |
  | `determinant` | „Infinite ULP“ |

- **Integer:** Überlauf ist exakt definiert („modulo 2^bitwidth“, L2932). **Atomics gibt es nur für `i32`/`u32`** (plus `vec2<u32>` min/max per Extension), keine Float-Atomics (L3155ff.).

**Vulkan/SPIR-V:**

- Die Rundung ist implementierungsspezifisch, außer man deklariert `RoundingModeRTE`/`RTZ` (float_controls). Denormals dürfen standardmäßig geflusht werden.
- Operationen dürfen umgeordnet werden, „can be prevented … by using the NoContraction decoration“.
- Bitidentität über Implementierungen wird nicht zugesagt. `VK_KHR_shader_float_controls2` bringt feinere, instruktionsweise Kontrollen.

[V-Doku] Vulkan Spec Appendix A, Khronos-Proposal

**Metal:**

- MSL §8.2 erlaubt RTNE **oder** RTZ für f32-Arithmetik, §8.1 erlaubt Flush-to-Zero unabhängig vom Math-Mode.
- Laut Apple DTS (September 2026) gibt es **keine API**, um Rundung oder Denormals abzufragen oder zu steuern. Contraction lässt sich nur per `-ffp-contract=off` bzw. `#pragma METAL fp contract(off)` abschalten. „Selecting safe math is not sufficient on its own“, denn auch Safe Mode setzt Contract auf „on“. [V-Sek, Apple-Staff-Antwort im Developer Forum]
- `fastMathEnabled` hat den Default `true`. Seit macOS 15/iOS 18 ersetzt `mathMode` dieses Flag. [V-Doku] Apple-Doku

**CUDA/NVIDIA als Referenz:**

- Selbst NVIDIA bietet bitgleiche Reduktionen über GPU-Modelle nur als teuren Modus an. CUB `gpu_to_gpu` mit Reproducible Floating-point Accumulator kostet 20–30 % Laufzeit; der Default `run_to_run` ist nur auf derselben GPU gleich. [V-Doku] NVIDIA-Blog, März 2026
- Ein arXiv-Paper vom September 2026 nennt die Reduktionsreihenfolge als Hauptursache, gefolgt von FMA, Rundungsstellen und Kachelgrößen. [V-Doku] arXiv 2609.11356

### 6.2 Was wgpu/naga konkret tut [V-Code]

- **naga** gibt in keinem Backend `NoContraction` (SPIR-V), `precise` (HLSL) oder `fp contract(off)` (MSL) für Rechenausdrücke aus. `precise` bzw. `invariant` kommen nur bei `@invariant`-Positionsausgaben vor. (`grep` über `naga/src/back`)
- **wgpu-hal Metal** setzt in `MTLCompileOptions` nur Sprachversion, `preserveInvariance` und Logging, also **weder `fastMathEnabled` noch `mathMode`**. Damit gelten die Apple-Defaults, also Fast Math (`wgpu-hal/src/metal/device.rs` L170ff.). Dass Fast Math dann wirklich aktiv ist, schließe ich aus der Apple-Doku: [U, aber naheliegend].
- **wgpu-hal DX12** ruft DXC mit `-E -T -HV 2018 -no-warnings` und `DXC_ARG_ENABLE_STRICTNESS` auf, aber ohne IEEE-Strictness-Flag (`shader_compilation.rs` L389–398). [U] `ENABLE_STRICTNESS` (`-Ges`) betrifft meines Wissens die Syntax und nicht IEEE; das habe ich nicht gegen die DXC-Doku geprüft.

**Folgerung:** Mit WGSL und wgpu haben wir weder per Spezifikation noch per Toolchain-Konfiguration Kontrolle über Contraction, Rundung oder FTZ. Bitgenauer Float-Determinismus über NVIDIA, AMD, Intel und Apple ist damit **nicht erreichbar**. Auf identischer Hardware mit identischem Treiber und identischer Shader-Binary ist er wahrscheinlich, aber nicht garantiert. [U, aus der Spec abgeleitet]

### 6.3 Deterministische Alternativen auf der GPU

1. **Integer/Fixed-Point** (z. B. Q16.16 in `i32`, Q32.32 über `vec2<u32>` bzw. i64-Emulation):
   - Addition, Subtraktion und Bitoperationen sind exakt; Überlauf ist definiert.
   - Multiplikation braucht die Breitenerweiterung (`mulhi` emulieren).
   - **Integer-Atomics sind kommutativ und assoziativ**, daher sind Scatter-Adds und Reduktionen unabhängig von der Thread-Reihenfolge bitgleich. Das ist der Standardtrick für deterministische Partikel/MPM-Splats. [Integer-Semantik: V-Doku WGSL; Trick: U, gängige Praxis]
2. **Eigene Transzendente als Polynome:**
   - Nur in Integer-Arithmetik sind sie bitgenau.
   - In f32 ohne Contraction-Kontrolle bleibt die Rundung offen, auch wenn sie bei RTNE-Hardware in der Praxis meist identisch ist [U].
   - Entweder Fixed-Point-Polynome oder LUTs in Storage-Buffers verwenden; Lookups ohne Filterung sind exakt.
3. **Feste Reduktionsreihenfolge:** Baumreduktion mit festem Workgroup-Layout statt Float-Atomics, nicht abhängig von Subgroup-Größe (diese variiert zwischen 8, 16, 32 und 64 je nach GPU) [U, bekannte Hardware-Eigenschaft]. Keine `subgroupAdd` auf Floats in replizierten Islands.
4. **Keine Hardware-Sampler/Interpolation in der Sim:** Filterpräzision und Textur-Formate sind herstellerspezifisch [U]. Nur `textureLoad` bzw. Buffer-Zugriffe nutzen.
5. **Alternative ohne Determinismus:** Die GPU-Sim läuft **autoritativ auf genau einem Knoten**, und der Zustand wird gestreamt bzw. per Videokodierung oder Rohdaten im LAN verteilt. Oder die Sim ist als „visual-only“ deklariert und darf divergieren (§7.2).

---

## 7. Empfehlungen zu unseren offenen Fragen

### 7.1 Presentation Delay: fest oder dynamisch?

**Empfehlung: fest pro Show bzw. Szene, mit Uhrsynchronisation und gemessener Kalibrierung. Dynamik nur als langsame Drift-Korrektur, nie als Sprung.**

- Croquet hat **gar keine** Presentation Delay. Jeder Client rendert seinen neuesten Stand, und `extrapolatedNow()` korrigiert lokal ohne Smoothing (§3.5). Das reicht für kollaborative Apps, aber nicht für LED-Wand plus Projektor nebeneinander: Unterschiedliche Netzlatenzen würden direkt als Versatz zwischen Flächen sichtbar. [V-Code]
- AoE lehrt: „consistent latency“ ist besser als schwankende. Quantum und AoE adaptieren an den Ping, aber mit Hysterese bzw. geglätteter Korrektur. [V-Sek]/[V-Doku]
- **Konkret:**
  - Jeder Viewer bildet *Render-Zeit = synchronisierte Server-Uhr − D*. D wird beim Soundcheck aus dem p99,9-Jitter der Log-Ankunft plus Decode- und Scanout-Latenz kalibriert. Im LAN wird D vermutlich im Bereich weniger Ticks liegen [U].
  - Dafür brauchen wir eine **explizite Uhrsynchronisation**: Server-Zeitstempel pro Log-Batch, NTP-artige Offset- und Drift-Schätzung pro Viewer, und idealerweise PTP oder Genlock auf Hardware-Ebene. Croquet hat nichts davon.
  - Läuft ein Viewer leer (Tick fehlt bei Render-Zeit), dann extrapoliert die Render-Island; die Welt hält nicht an. Das wird geloggt und bei Bedarf für die nächste Szene nachkalibriert.
  - **Performer-Monitore dürfen D ≈ 0 fahren** (eigene Klasse „low-latency viewer“), weil sie nicht bildsynchron zur Bühne sein müssen.

### 7.2 Bitgenauer Determinismus von GPU-Simulationen

**Empfehlung: Den Determinismus pro Island als Typ deklarieren, statt ihn global zu versprechen.**

- `:replicated-exact`:
  - CPU in Rust: IEEE-Basisoperationen, keine Fast-Math-Intrinsics, Transzendente aus einer eigenen bzw. portablen Implementierung (wie Croquet mit stdlib-js oder Box2D mit eigenen Approximationen), deterministische Iterationsreihenfolge, kein `HashMap` mit Zufalls-Seed, keine parallelen Float-Reduktionen ohne feste Baumform.
  - **Oder** GPU ausschließlich mit Integer/Fixed-Point und Integer-Atomics (§6.3).

  Rust führt nach meinem Kenntnisstand keine automatische FMA-Contraction durch, und `f32::sin` hängt von der Plattform-libm ab [U, nicht in dieser Sitzung verifiziert].
- `:replicated-visual`: GPU-Float erlaubt. Divergenz ist akzeptiert, solange das Ergebnis nicht in exakte Islands zurückfließt. Die Islands werden periodisch neu verankert, z. B. über die Snapshot-Übernahme vom Referenz-Viewer oder über deterministische Neuinitialisierung bei Szenenwechsel.
- `:authoritative-single`: Die GPU-Float-Sim läuft auf einem Knoten, und der Zustand bzw. die Textur wird gestreamt. Das passt im LAN für Dinge, die exakt gleich aussehen müssen.
- **Divergenzerkennung wie bei Croquet, aber billiger und häufiger:**
  - Ein Integer-Hash über Zustandspuffer, auf der GPU berechnet (Reduktion von `u32`-Hashes ist reihenfolgeunabhängig, wenn sie per XOR oder Addition kombiniert werden).
  - Alle N Ticks wird der Hash an den Server gemeldet, der abstimmt (Mehrheit, Tie-Break wie Croquet).
  - Bei Abweichung lädt die **Minderheit automatisch** den Mehrheits-Snapshot nach, mit Crossfade (Croquet repariert nicht, Factorio reconnectet).
  - In der Entwicklung prüfen wir pro Tick und mit einem Sync-Test-Modus (GGRS `SyncTestSession`, Factorio FFF #47).
  - CI-Determinismustest pro Commit auf der Ziel-Hardware-Matrix, wie Box2D es macht.

### 7.3 Snapshot-Größe und Late Join bei großen GPU-Zuständen

- **Lokal snapshotten bleibt richtig.** Croquet lädt JSON mit gzip in die Cloud und kämpft genau damit (Hänger, Frequenz).
- **Snapshots asynchron am Tick-Rand erzeugen:** Copy in Staging-Buffer, `map_async`, Kompression im Hintergrund. So gibt es keinen Hänger im Render-Pfad.
- **Late Join als „Buddy-Snapshot“ von einem Viewer**, dessen Hash zum Snapshot-Tick in der Mehrheit lag (Croquet-Vote plus Quantum-Buddy):
  - in inhaltsadressierten Chunks (Hash pro Chunk), damit mehrere Viewer parallel liefern und der Empfänger verifizieren kann,
  - die Last über Viewer verteilen (Quantum: „load balancing“),
  - dann `:resimulate` ab Snapshot-Tick im Zeitraffer.
- **Zustände trennen:** *ableitbarer* Zustand (aus Seed, Code und Assets regenerierbar, z. B. initiale Partikelfelder) gegenüber *akkumuliertem* Zustand. Snapshots sollten nur den akkumulierten Teil enthalten.
- **Log-Retention an Snapshots koppeln:** Croquet hält maximal 100 000 Nachrichten und fordert ab 60 000 Snapshots an. Bei 120 Hz und ersetzbaren Tails muss das Log die zum jeweiligen Tick gültigen Tail-Werte enthalten, sonst ist Resimulate nicht exakt. Kompaktieren kann man nur hinter dem ältesten benötigten Snapshot.

### 7.4 Große Medien (Videoframes nur als Verweis)

- **Übernehmen wie die Croquet Data API**, die nur einen Handle im Model hält und die Daten auf dem Dateiserver ablegt. Bei uns **inhaltsadressiert** (Hash als ID) mit Prefetch auf allen Viewern vor dem Cue. Bracha bestätigt die Event-Größenlimits als Motivation.
- In der replizierten Welt stehen nur *(Asset-Hash, Start-Tick, Playback-Rate)*. Die Bildnummer ist eine **reine Funktion der Zeit** und wird render-seitig ausgewertet; das passt zu unseren Render-Islands.
- **Wichtiges Risiko:** Dekodierte Pixel dürfen **nicht** in `:replicated-exact`-Islands einfließen, etwa für Video-gesteuerte Simulation oder Farbanalyse. Hardware-Decoder sind nicht bitgleich [U, gängige Erfahrung]. Gebraucht wird entweder eine deterministische Software-Dekodierung, ein Feature-Extraktor auf genau einem Knoten, der seine Ergebnisse als Input ins Log schreibt, oder `:replicated-visual`.
- **Asset fehlt beim Viewer:** Der Viewer rendert einen Fallback; die Welt darf nicht vom Ladezustand abhängen.

### 7.5 Ordnung von Inputs mehrerer Performer

- **Ankunftsordnung am Server beibehalten**, wie Croquet. Sie ist einfach, deterministisch für alle Viewer und ohne zusätzliche Latenz.
- **Ergänzen:**
  1. Quell-ID plus monotone Quell-Sequenz pro Port. So kann ein Failover deduplizieren und Lücken erkennen (Replicache-Prinzip `lastMutationID`, Croquet prüft Lückenlosigkeit).
  2. Quell-Zeitstempel der synchronisierten Performer-Uhr als *Datum im Input*. Damit kann die Sprache musikalisch quantisieren („auf den nächsten Beat“), ohne die Log-Ordnung zu ändern.
  3. Deterministische Tie-Break-Regel *innerhalb eines Ticks* (Server-Ankunft, dann Quell-ID) dokumentieren, analog zu Croquets „Zeit → intern vor extern → Sequenz“.
- Ein festes Sammelfenster nach Quantum-Art (`HardTolerance`, verspätete Inputs ersetzen) lohnt sich erst, wenn Fairness zwischen Performern auf verschiedenen Netzwegen wichtig wird. Im Bühnen-LAN eher nicht [U].

### 7.6 Latenz für Performer

- Der Roundtrip zum Server dominiert. Daher sollte der Server **physisch im Bühnen-LAN** stehen; Croquet wählt den Reflector entsprechend „nahe dem ersten Nutzer“.
- **`:local-predicted` beibehalten.** Das ist die Worldcore-Pawn-Idee: spekulativ zeichnen und weich auf die replizierte Wahrheit blenden.
- Ein Rollback ist unnötig, solange das Overlay nur *eigene* Striche zeigt.
- **Kurvensegmente:** Worldcore empfiehlt, Raten statt Positionen zu senden; das bestätigt unseren Ansatz. Den Tail aber **nicht jeden Tick unbedingt senden**, sondern nur bei signifikanter Änderung (Fehlerschranke). Sonst erreicht man bei 120 Hz und mehreren Performern schnell Croquets Rate-Limit-Problem (20/s, Bündelung).
- **Transport:** UDP/QUIC-Datagramme mit redundanten Inputs bis zum Ack (Fiedler), damit Paketverlust nicht die RTT·2-Retransmit-Pause von TCP kostet.
- **Failover (verwandt):** Croquet überspringt die Ausfallzeit, wir holen sie mit leeren Ticks auf.
  - **Aufholen** ist richtig, wenn die Welt an externe Zeit gebunden ist (Timecode, Musik).
  - **Überspringen** (Welt-Zeit pausiert) ist robuster für zustandsbehaftete Simulationen ohne externe Uhr.

  Am besten machen wir das zum Island-Attribut (`:on-outage :catch-up | :pause`).
- **Kein Log-Verlust bei Failover:** Croquet verliert nicht persistierte Nachrichten. Wir sollten das vermeiden, indem der Server einen Tick erst verteilt, nachdem der Standby ihn bestätigt hat (Mehrkosten: ein LAN-Hop). Alternativ rekonstruiert der neue Primary das Log aus dem höchsten lückenlosen Präfix der Zeugen-Viewer (Log-Matching nach Raft-Art) [U, Designvorschlag].

---

## 8. Risiken und Dinge, die wir übersehen haben

1. **Code-Versionen sind Teil des Zustands.** Croquet macht den Code-Hash zur Session-Identität und koppelt Persistenz über Versionen explizit. Bei Live-Coding brauchen wir Folgendes:
   - **Code-Änderungen als Log-Einträge** („ab Tick n gilt Code-Hash h“).
   - Deterministische Kompilierung, damit jeder Viewer dasselbe IR erzeugt.
   - Eine Migrationsfunktion für Zustandsschemata.
   - Snapshots, die den Code-Hash enthalten.

   Croquets QFuncs (Quelltext plus Umgebung im Zustand, beim Laden neu kompiliert) sind dafür ein Vorbild. Shader-Neukompilierung kann je nach Treiber unterschiedlich lange dauern; das darf nicht in die Welt-Zeit eingehen.
2. **Divergenz ist der Normalfall, nicht die Ausnahme.** Croquet erkennt sie nur alle ≥ 5 s und repariert nicht. Wir brauchen eine automatische Reparatur als eingebaute Funktion, nicht als Debug-Feature.
3. **Determinismus-Lecks im Rust- und WASM-Tooling** (alle [U], aus bekanntem Verhalten, nicht hier verifiziert):
   - Zufälliger `HashMap`-Seed und Iterationsreihenfolge.
   - Rayon-Reduktionen.
   - SIMD-Breite: Rapier schließt `simd8` bei Determinismus aus [V-Doku].
   - Plattform-libm.
   - WASM-NaN-Bitmuster sind laut WASM-Spec nichtdeterministisch.
   - Float-Formatierung und -Parsing in Serialisierung.
   - Zeitabfragen in der Sprache: Croquet patcht `Date` im Model, wir müssen das per Sprachdesign verbieten.
4. **Langsame Viewer:** Viewer mit niedriger Bildrate müssen trotzdem 120-Hz-Islands in Echtzeit simulieren. Croquet nimmt in Kauf, dass langsame Clients zurückfallen (Overlay). Für einen Projektor in der Show geht das nicht. Wir brauchen Rechenbudget und Admission Control beim Programmieren („diese Island ist zu teuer für Viewer X“), oder solche Viewer laufen als `:render-only` an einem gestreamten Zustand.
5. **Heartbeat-Bandbreite bei 120 Hz:** Leere Ticks implizit übertragen (§4, Zeile „Zeitfortschritt ohne Input“). Croquet sendet Ticks nicht an Clients mit Rückstau; wir sollten Back-Pressure ebenfalls explizit behandeln.
6. **Kausalität zwischen Islands:** Was passiert, wenn Island A (120 Hz) eine Nachricht an Island B (30 Hz) schickt? In welchem B-Tick kommt sie an? Croquet hat dieses Problem nicht (eine VM). Wir brauchen eine deterministische Abbildung von Tick-Zeit zu Tick-Zeit, eine Rundungsregel und eine Reihenfolge.
7. **Snapshot-Konsistenz über Islands:** Ein Late Join mit Snapshots verschiedener Islands zu verschiedenen Ticks braucht entweder einen gemeinsamen „Cut“ oder Islands, die unabhängig voneinander joinbar sind.
8. **Uhrsynchronisation fehlt im Modell:** Für bildsynchrone Projektion ist sie Pflicht (§7.1). Croquet zeigt, dass das Replikationsmodell allein sie nicht liefert.
9. **Tails im Log:** Ersetzbare Tails sind für den Determinismus Teil der Historie. Sie müssen pro Tick (oder als Delta) geloggt werden, sonst ist `:resimulate` nicht exakt (§7.3).
10. **Medien und Pixel-Rückkopplung** (§7.4) sowie **Hardware-Sampler** in Simulationen (§6.3).
11. **Sicherheit:** Croquet verschlüsselt Ende-zu-Ende. Im Show-LAN ist das vermutlich unnötig, für WASM-Editoren über das Internet aber nicht.

---

## 9. Quellen

**Croquet / Multisynq (Primärquellen)**

- Croquet-Repo (Apache-2.0), Commit `0cc03eeb` vom 12.11.2026: https://github.com/croquet/croquet
  - Reflector: https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/reflector/reflector.js
  - Reflector-README: https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/reflector/README.md
  - Controller (Snapshots, Voting, Rejoin, Ticks): https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/controller.js
  - VM (Math-Patch, QFunc, Message-Ordnung, Hashing): https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/vm.js
  - View (`extrapolatedNow`): https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/view.js
  - Session-Parameter: https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/teatime/src/session.js
  - `@croquet/math`: https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/math/math.js
  - CHANGELOG: https://github.com/croquet/croquet/blob/0cc03eeb075a8fe8653221803809d788ff1899c9/packages/croquet/CHANGELOG.md
  - Tutorials (Quelltext der Doku): https://github.com/croquet/croquet/tree/0cc03eeb075a8fe8653221803809d788ff1899c9/docs/tutorials
- Croquet-SDK-Doku: https://croquet.io/sdk/docs, Model/View/Reflector: https://croquet.io/sdk/docs/tutorial-2_1_model_view_reflector.html
- Croquet OS (Marketing): https://croquet.io/croquet-os
- Worldcore `PM_Avatar`: https://apps.croquet.io/docs/worldcore/PM_Avatar.html
- Multisynq-Client-README: https://unpkg.com/@multisynq/client@1.0.4/README.md
- Multisynq Protocol / Foundation (mirror.xyz, ohne Datum):
  - https://mirror.xyz/0x55cf7dffbcdD99952452A1a764239F4059b8a08F/KlLMTKhqb0YU8pxmhhLl7QrKZKV2no7P9ZkoqhrcxYk
  - https://mirror.xyz/0x55cf7dffbcdD99952452A1a764239F4059b8a08F/b9pFkcv1XtuN2MHkwaKe7GDuYGhn_5rWol1nn5aOvwo
- V. Freudenberg, „What is Croquet.io, really?“, 30.08.2021: https://blog.codefrau.net/2021/08/what-is-croquet-anyways.html
- G. Bracha, „Online Collaboration for Free“ (Newspeak auf Croquet), 2025: https://newspeaklanguage.org/pubs/newspeak_on_croquet.pdf
- Ohshima et al., LIVE 2022 (Microverse Live Programming): https://2022.splashcon.org/details/live-2022-papers/6/Live-Programming-and-Text-Editor-Integration-in-the-Croquet-Microverse-3D-Collaborati

**Croquet-Historie**

- Smith, Kay, Raab, Reed: „Croquet – A Collaboration System Architecture“, C5 2003 (Bibtex): https://researchr.org/publication/SmithKRR03/bibtex
- D. P. Reed, TeaTime, OOPSLA 2005: https://oopsla.org/2005/ShowEvent2455.html
- H. Stearns, „Controlling Time: TeaTime“, 2011: https://wetmachine.com/?p=2603
- Wikipedia „Croquet Project“: https://en.wikipedia.org/wiki/Croquet_Project
- Reed 1978 (Dissertation, Hinweis): https://lispmeister.github.io/posts/2010/11/naming-and-synchronization-in-a-decentralized

**Lockstep, Rollback, Sync-Engines**

- Bettner/Terrano, „1500 Archers on a 28.8“: https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond
- Factorio FFF #47 (CRC): https://direct.factorio.com/blog/post/fff-47, FFF #76 (MP): https://factorio.com/blog/post/fff-76, Wiki: https://wiki.factorio.com/Desynchronization
- Photon Quantum:
  - Intro: https://doc.photonengine.com/quantum/v2/quantum-intro
  - Config: https://doc.photonengine.com/quantum/v3/manual/config-files
  - Server/Client: https://doc.photonengine.com/quantum/v3/concepts-and-patterns/server-client-role
  - Reconnecting: https://doc.photonengine.com/quantum/v3/manual/game-session/reconnecting
- GGRS: https://github.com/gschup/ggrs, SessionBuilder: https://docs.rs/ggrs/latest/ggrs/struct.SessionBuilder.html
- Unreal Networked Physics: https://dev.epicgames.com/documentation/en-us/unreal-engine/networked-physics-overview
- Unity-Forum „State of Determinism“: https://discussions.unity.com/t/state-of-determinism-in-unity/867770
- Replicache „How it works“: https://doc.replicache.dev/concepts/how-it-works
- G. Fiedler, „Floating Point Determinism“ (2010): https://gafferongames.com/post/floating_point_determinism, „Deterministic Lockstep“ (2014): https://gafferongames.com/post/deterministic_lockstep/
- E. Catto, „Determinism“ (Box2D, 27.08.2024): https://box2d.org/posts/2024/08/determinism/
- Rapier Determinism: https://rapier.rs/docs/user_guides/rust/determinism/

**GPU-Determinismus**

- WGSL (CRD 06.11.2026): https://www.w3.org/TR/2026/CRD-WGSL-20261106/. Quelltext `wgsl/index.bs` @ `ca61f22c`: https://github.com/gpuweb/gpuweb/blob/ca61f22ce89f36537fe2f6b9706ea5bd138d2f64/wgsl/index.bs (§15.7.2 Differences from IEEE-754, §15.7.4 Accuracy, §15.7.5 Reassociation and Fusion, atomic types)
- Vulkan Spec, Appendix A, Precision and Operation of SPIR-V Instructions: https://registry.khronos.org/vulkan/specs/1.3/html/chap37.html
- `VK_KHR_shader_float_controls2`: https://docs.vulkan.org/features/latest/features/proposals/VK_KHR_shader_float_controls2.html
- Apple Developer Forum, Metal FP32 rounding/denormal controls (September 2026, DTS-Antwort): https://developer.apple.com/forums/thread/844598
- Apple `MTLCompileOptions.mathMode`: https://developer.apple.com/documentation/metal/mtlcompileoptions/mathmode.md, `fastMathEnabled`: https://developer.apple.com/documentation/metal/mtlcompileoptions/fastmathenabled.md
- NVIDIA, „Controlling Floating-Point Determinism in NVIDIA CCCL“ (05.03.2026): https://developer.nvidia.com/blog/controlling-floating-point-determinism-in-nvidia-cccl
- Yang et al., „Taming Bitwise Behavior in GPU Kernels…“, arXiv 2609.11356 (10.09.2026): https://arxiv.org/abs/2609.11356
- wgpu/naga, Commit `1edb79d1` (23.11.2026): https://github.com/gfx-rs/wgpu
  - Metal-Compile-Options: https://github.com/gfx-rs/wgpu/blob/1edb79d1bdc17ef3cf042d9e0e72f7c46c5ce48e/wgpu-hal/src/metal/device.rs
  - DXC-Argumente: https://github.com/gfx-rs/wgpu/blob/1edb79d1bdc17ef3cf042d9e0e72f7c46c5ce48e/wgpu-hal/src/dx12/shader_compilation.rs
  - naga-Backends: https://github.com/gfx-rs/wgpu/tree/1edb79d1bdc17ef3cf042d9e0e72f7c46c5ce48e/naga/src/back
