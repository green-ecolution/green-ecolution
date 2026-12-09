---
slug: dashboard
title: Das Dashboard
part: intro
summary: Was die Startseite zeigt, wie Kennzahlen, Aufmerksamkeitsliste, Lagekarte und Einsätze zu lesen sind und wie neue Betriebshöfe mit der Einrichtung beginnen.
routes: ['/dashboard']
---

## Was die Startseite zeigt

Nach der Anmeldung landest du auf dem Dashboard, der Startseite der Anwendung. Es begrüßt dich je nach Tageszeit mit
Guten Morgen, Guten Tag oder Guten Abend und deinem Vornamen, nennt darüber das heutige
Datum und beantwortet danach drei Fragen: Wie steht es um meinen Bestand, was braucht
jetzt Aufmerksamkeit und was steht heute an.

Eine Ausnahme gibt es: Gehört deine eigene Organisation ganz oben in den Organisationsbaum,
bist du also Mitglied der obersten Organisation der Instanz, landest du statt auf der
Startseite in der [Mandantenübersicht](./admin-tenants.md). Die Startseite siehst du dann,
sobald du einen Mandanten geöffnet hast.

Die Seite ist fest aufgebaut. Du kannst Bereiche weder umsortieren noch ausblenden. Welche
Bereiche erscheinen, hängt davon ab, was du lesen darfst und welche Aufgabenbereiche für
deine Organisation eingeschaltet sind (siehe
[Aufgabenbereiche](./settings-areas.md#aufgabenbereiche-ein-und-ausschalten)). Ein Bereich,
den du nicht lesen darfst, fehlt ganz und erscheint nicht als leerer Kasten. Hast du über
die Organisationsauswahl deine Sicht auf einen Teil der Organisation eingeschränkt, zeigt
die Startseite nur noch Zahlen und Objekte dieses Teils.

Die Reihenfolge richtet sich nach deiner Arbeit. Sind dir Einsatzpläne zugeteilt, steht
**Meine Einsätze** ganz oben, danach folgen die Kennzahlen. Ohne eigene Einsätze beginnst
du mit den Kennzahlen, es folgen **Braucht Aufmerksamkeit** und **Heute**. Darfst du
Einsatzpläne bearbeiten, behältst du **Heute** auch dann, wenn du selbst eingeteilt bist.
Die **Lagekarte** steht daneben oder, auf schmalen Bildschirmen, darunter.

![Die Startseite mit Kennzahlen, Aufmerksamkeitsliste, Tagesplänen und Lagekarte](../images/dashboard.png)

## Auf einen Blick

Der Bereich zeigt eine Reihe von Kennzahlen. Jede Kachel nennt eine Zahl, und ein Klick
führt zur passenden Liste, bereits gefiltert. Welche Kacheln du siehst, hängt von den
eingeschalteten Aufgabenbereichen ab:

- **Sensoren offline** zählt die aktivierten Sensoren, die sich zu lange nicht gemeldet
  haben. Der Klick öffnet die Sensorliste mit dem Filter **Offline**.
- **Einsatzpläne heute** zählt die Pläne von heute, die laufen oder noch anstehen.
  Darunter steht die Aufteilung, etwa „1 aktiv, 3 geplant“. Der Klick öffnet die
  Einsatzpläne.
- **Gruppen sehr trocken** zählt die Bewässerungsgruppen in diesem Zustand. Der Klick
  öffnet die Gruppenliste, auf diesen Zustand gefiltert. Leicht trockene Gruppen haben
  keine eigene Kachel, sie erscheinen in der Liste **Braucht Aufmerksamkeit**.
- **Behälter voll** zählt die vollen Abfallbehälter. Die Kachel gehört zur Entleerung und
  fehlt, solange sie ausgeschaltet ist. Der Klick öffnet die
  [Behälterliste](./bins.md), auf die Füllstufe **Voll** gefiltert.

Eine Kachel mit einer Zahl über null, die etwas zu tun anzeigt, trägt einen farbigen
Punkt, rot für kritisch und gelb für eine Warnung. Die Zahl und die Beschriftung nennen
den Zustand zusätzlich, die Farbe allein sagt also nichts aus.

## Braucht Aufmerksamkeit

Die Liste führt bis zu sechs Objekte auf, die deine Aufmerksamkeit brauchen, die dringendsten
zuerst. Kritische Einträge stehen vor Warnungen, innerhalb einer Stufe kommt das Objekt
mit dem stärkeren Befund zuerst. Es gibt keine Schaltfläche, die die Liste verlängert. Für
alles darüber hinaus nutzt du die Kennzahlen darüber, die auf die gefilterten Listen führen.

Jeder Eintrag nennt das Objekt mit seinem Namen, bei Abfallbehältern mit vorangestelltem Wort „Behälter“, und seine Art, zum Beispiel
Bewässerungsgruppe, Abfallbehälter oder Sensor. Rechts steht der Grund, etwa
„12 von 40 Bäumen“ bei einer trockenen Gruppe, „85 % voll“ bei einem Behälter oder „Seit
3 Tagen ohne Messwert“ bei einem Sensor. Das Badge am Ende nennt den Zustand mit
einem Wort, bei Gruppen **Sehr trocken** oder **Leicht trocken**, bei Behältern **Voll**,
sonst **Kritisch** oder **Warnung**. Ein Klick öffnet das Objekt. Siehst du mehrere
Organisationen, steht hinter der Art außerdem der Name der Organisation, zu der das Objekt
gehört.

Sensoren erscheinen in der Liste, wenn sie offline sind, wenn sie noch nie gemeldet haben
oder wenn ihre Messwerte unplausibel wirken. Bei einem Sensor, der offline ist, nennt der
Eintrag unter zwei Tagen die Stunden seit dem letzten Messwert und ab zwei Tagen die Tage.
Ein Sensor, von dem noch kein Messwert angekommen ist, trägt den Grund „Hat noch nie
gemeldet“ und steht unter den Warnungen oben. Gibt es nichts, was Aufmerksamkeit braucht,
bleibt der Bereich weg.

## Lagekarte

Die Lagekarte zeigt dein Gebiet als feststehende Vorschau mit den Ebenen der
eingeschalteten Aufgabenbereiche. Du kannst darin weder zoomen noch verschieben. Ein Klick
auf die Karte oder auf **Karte öffnen** führt zur [Karte](./map.md), auf der du alles
bedienen kannst. Den Bereich siehst du nur, wenn mindestens ein Aufgabenbereich mit Karte
für dich lesbar ist.

## Heute und Meine Einsätze

**Heute** listet die Einsatzpläne des heutigen Tages aus allen Planungsmodulen, die du
lesen darfst. Jede Zeile nennt Beschreibung, Aufgabenbereich, Fahrzeug und Zahl der
Stopps, dazu den Status des Plans und, wenn du Personen lesen darfst, wer eingeteilt
ist. Laufende Pläne stehen vor geplanten. Ein Klick öffnet den Plan. Ist für heute nichts
geplant, steht dort ein entsprechender Hinweis. Die Schaltfläche **Plan anlegen** erscheint
nur, wenn du Pläne anlegen darfst; sie öffnet das Formular für einen neuen Plan. Die Startseite selbst
startet keinen Plan.

**Meine Einsätze** zeigt die Pläne, in denen du eingeteilt bist, für heute und die nächsten
sieben Tage. Pläne von heute erscheinen als Karten mit Aufgabenbereich, Stoppzahl,
Fahrzeug und Status. Liegt für heute nichts an, steht dort dein nächster Plan. Die weiteren
Tage folgen als kurze Liste unter **Nächste Tage**. Auf jeder Karte öffnet **Plan öffnen**
die Detailseite des Plans. Dort kannst du den Status ändern, sofern du Pläne bearbeiten darfst. Wer Einsätze unterwegs vom Telefon aus
übernimmt, findet die Karten deshalb als Erstes auf der Seite.

Ob neben deinen eigenen Einsätzen auch **Heute** erscheint, hängt davon ab, ob du
Einsatzpläne bearbeiten darfst. Darfst du das in mindestens einem eingeschalteten
Aufgabenbereich, planst du den Tag mit und behältst **Heute** unter **Braucht
Aufmerksamkeit**; hast du eigene Einsätze, kommt **Meine Einsätze** ganz oben dazu. Darfst
du Pläne nur lesen und bist selbst eingeteilt, ersetzt **Meine Einsätze** den Bereich
**Heute**.

## Einrichtung für neue Betriebshöfe

Ist ein Betriebshof noch nicht eingerichtet, steht ganz oben die Karte **Richte deinen Betriebshof
ein**. Sie führt durch die Schritte, die nötig sind, damit die Startseite später Sinnvolles
zeigt. Darunter steht, wie viele Schritte schon erledigt sind. Dabei zählen nur die
Pflichtschritte.

### Die Schritte

Jeder eingeschaltete Bestand bringt einen eigenen Schritt mit, in dessen Wortlaut: der Bestand
Bäume **Bäume anlegen oder importieren**, der Bestand Abfallbehälter **Abfallbehälter
anlegen**. Er gilt als erledigt, sobald es dazu Objekte gibt. Danach folgen
**Station anlegen**, wo die Touren beginnen und enden, und **Fahrzeug anlegen**. Dazu kommt der
Schritt **Sensor anbinden**, als **Empfohlen** markiert. Er zählt nicht zum Fortschritt und hält
die Einrichtung auch nicht offen. Erledigte Schritte tragen ein Häkchen. Stationen einer
übergeordneten Organisation zählen für Betriebshöfe darunter mit.

Den Schritt **Aufgabenbereich einschalten** gibt es nur, solange noch kein Aufgabenbereich
eingeschaltet ist. Er führt in die Einstellungen der Aufgabenbereiche. Welche dort zur Wahl
stehen, gibt zuerst die Verwaltung der Instanz frei. Bei einem ganz neuen Betriebshof ist das
oft noch keiner, dann wendest du dich an sie. Ist ein Aufgabenbereich eingeschaltet, fällt der
Schritt weg und zählt auch nicht mehr mit.

Fehlt dir für einen Schritt das Recht, steht an ihm der Hinweis, dass die Verwaltung deines
Betriebshofs ihn erledigen kann, und er hat keinen Knopf. Kannst du keinen der offenen Schritte
selbst ausführen und hast du die Einrichtung nie gesehen, zeigt die Startseite stattdessen den
Hinweis **Einrichtung läuft**. Sobald erste Daten da sind, verschwindet er und die Startseite
zeigt wie gewohnt, was ansteht. Einen Schritt, dessen Stand du nicht sehen darfst, etwa die
Fahrzeuge ohne Leserecht für Fahrzeuge, zählt die Startseite dabei weder als offen noch als
erledigt. Auf einem eingerichteten Betriebshof erscheint der Hinweis deshalb auch dann nicht,
wenn dir solche Leserechte fehlen. Hast du die Einrichtung schon einmal gesehen oder die
Startseite des Betriebshofs besucht, als er schon fertig eingerichtet war, verfolgst du sie
weiter, auch wenn du die offenen Schritte nicht selbst erledigen darfst.

### Die Stadt

Neben der Liste steht eine kleine Stadt in isometrischer Ansicht. Jeder Schritt hat dort seinen
Ort: das Rathaus für die Aufgabenbereiche, der Betriebshof für die Station, der Stellplatz für
die Fahrzeuge und die Messstelle für den Sensor. Jeder Bestand hat seine eigenen Plätze, etwa
die Straßenbäume des Bestands Bäume oder die Abfallbehälter des gleichnamigen Bestands. Zeigst du mit
der Maus auf einen Schritt der Liste oder auf eine Markierung in der Stadt, oder fokussierst du
sie mit der Tastatur, fährt die Ansicht an den Ort des Schritts heran und eine Karte erklärt,
was dort passiert. Danach geht sie wieder auf die ganze Stadt zurück. Solange der Mauszeiger auf
der Einrichtung ruht, ob auf der Liste oder auf der Stadt, bleibt die Ansicht auf der ganzen
Stadt. Steht er außerhalb, folgt die Ansicht einem Fahrzeug an seine Halte und zeigt die ganze
Stadt, solange keines arbeitet. Erledigte Schritte erscheinen in der Stadt als fertig, offene
Plätze bleiben leer und sind nur markiert.

Sobald es Fahrzeuge gibt und ein Aufgabenbereich Objekte hat, fährt dessen Fahrzeug seine Runde
und arbeitet an den Objekten, bei der Bewässerung als Gießwagen, bei der Entleerung als
Müllwagen. Ist nur ein Bestand ohne seinen Aufgabenbereich eingeschaltet, stehen seine Objekte
in der Stadt, aber das Fahrzeug fehlt: bei den Bäumen ohne Bewässerung der Gießwagen, bei den
Behältern ohne Entleerung der Müllwagen. Bei bis zu zwei Fahrzeugen fahren sie nacheinander, bei mehr sind bis zu drei
gleichzeitig unterwegs. Das Licht am Sensor zeigt den Zustand seines Objekts: Grün steht für ein
frisch versorgtes Objekt, Gelb für eines, das sich verändert, Rot für eines, das an der Reihe
ist. Fährt das Fahrzeug los, leuchtet es rot, und sobald das Fahrzeug an dem Objekt gearbeitet
hat, wird es wieder grün. Die Stadt ist eine Veranschaulichung und bildet keine echten Daten ab,
bedienen musst du sie nicht: Jede Aktion erreichst du über die Liste. Unterstützt dein Browser
kein WebGL, zeigt die Stadt stattdessen ein Standbild mit Schaltflächen für die Schritte. Hast
du im Betriebssystem reduzierte Bewegung eingestellt, bleibt die Stadt stehen, die Ansicht
springt statt zu fahren und folgt keinem Fahrzeug, und die Stadt zeigt jeden erledigten Schritt
fertig, ohne Fahrten. Ein Stück, zu dem noch eine Erfolgsmeldung aussteht, erscheint erst, wenn
diese beginnt, auch bei reduzierter Bewegung.

![Die Einrichtung für einen Betriebshof mit zwei Aufgabenbereichen, der Stadt und der Karte zum Betriebshof](../images/dashboard-setup.png)

### Schließen

Oben rechts auf der Karte schließt das **X** (**Einrichtung schließen**) die Einrichtung.
Danach meldet eine Mitteilung **Einrichtung geschlossen**, mit der Aktion **Rückgängig**. Nur
dort holst du sie zurück. Einen anderen Weg gibt es nicht, auch ein neuer Besuch der Startseite
zeigt sie nicht wieder. Sie kommt erst zurück, wenn ein weiterer Aufgabenbereich eingeschaltet
wird (siehe unten). Nach dem Schließen zeigt die Startseite auch den Hinweis **Einrichtung
läuft** nicht mehr.

### Erfolgsmeldung nach einem Schritt

Hast du einen Schritt erledigt und kommst zur Startseite zurück, siehst du sofort die neue Zahl.
Die Stadt zeigt zuerst den bisherigen Stand, fährt dann an den Ort des Schritts, lässt das neue
Stück entstehen und nennt den Erfolg auf einer Karte, zum Beispiel **Die Station steht. Hier
starten und enden eure Touren.** Die Texte sind neutral gehalten, weil auch jemand anderes den
Schritt erledigt haben kann. Mit **Weiter** schließt du die Karte. Sie schließt sich auch nach
einigen Sekunden von selbst, solange du nicht mit der Maus oder der Tastatur darauf bist. Diese
Zeit läuft nur, während die Karte zu sehen ist: Liegt sie außerhalb des sichtbaren Bereichs,
etwa auf dem Smartphone unter der Liste, oder ist der Tab im Hintergrund, wartet sie, bis du sie
vor dir hast. Die Seite scrollt dafür nicht von selbst. Bei reduzierter Bewegung endet die Karte
nur mit **Weiter**. Ist noch ein Pflichtschritt offen, den du erledigen darfst, bietet die Karte
ihn als **Nächster Schritt** an. Den empfohlenen Schritt **Sensor anbinden** bietet sie dort
nicht an, damit nach dem letzten Pflichtschritt der Abschluss folgt. Wurden mehrere Schritte
erledigt, kommen die Meldungen nacheinander. Beim allerersten Besuch gibt es keine Meldung, dort
gilt der aktuelle Stand als gesehen.

### Neuer Aufgabenbereich

Wird später ein weiterer Aufgabenbereich eingeschaltet, erscheint die Einrichtung wieder, auch
wenn du sie geschlossen oder abgeschlossen hattest, mit allen Schritten und dem neuen als
offenem. Das gilt auch für einen Betriebshof, der schon fertig eingerichtet war, als du seine
Startseite in diesem Browser zum ersten Mal geöffnet hast: Die Startseite merkt sich dann den
eingerichteten Stand, ohne etwas anzuzeigen. Die Einrichtung beginnt mit einer Ankündigung: Die
Ansicht fährt an die leeren Plätze des neuen Aufgabenbereichs, und eine Karte mit dem Titel, zum
Beispiel **Neu in deiner Stadt: Abfallbehälter**, sagt, was als Nächstes zu tun ist. Der Schritt steht
dort als Schaltfläche bereit. Die Stadt, die schon steht, bleibt erhalten, und für die früheren
Schritte gibt es keine Erfolgsmeldung. Ist der neue Schritt erledigt und sind es die übrigen
Pflichtschritte auch, folgt nach seiner Erfolgsmeldung wieder der Abschluss. Wird dagegen ein
Schritt wieder offen, den es schon gab, etwa weil das letzte Fahrzeug gelöscht wurde, bleibt
eine geschlossene oder abgeschlossene Einrichtung verborgen.

### Der Abschluss

Sind alle Pflichtschritte erledigt, zeigt die Karte einmal die fertige Stadt über die ganze
Breite, in der alle Aufgabenbereiche arbeiten, mit der Meldung **Deine Stadt läuft**. Hatte dein
letzter Schritt noch keine Erfolgsmeldung, kommt sie davor. Ein Screenreader liest die Meldung
vor, sobald der Abschluss erscheint. Die Ansicht verhält sich dabei wie sonst in der Stadt: Sie
folgt einem Fahrzeug an den Halt, an dem es arbeitet, und zeigt dazwischen die ganze Stadt.
Ruht der Mauszeiger auf dem Abschluss, bleibt sie auf der ganzen Stadt, bei reduzierter Bewegung
ebenso. Der Abschluss steht, bis du ihn mit **Zur Startseite** oder dem **X** beendest oder die
Seite verlässt. Beides beendet ihn endgültig, ein **Rückgängig** gibt es hier nicht. Beim
nächsten Besuch, auch nach dem Neuladen, steht die normale Startseite da. Einen Abschluss sieht
nur, wer die Einrichtung zuvor unfertig gesehen hat, ein längst eingerichteter Betriebshof
bekommt keinen.

### Was darunter steht

Solange die Einrichtung oder ihr Abschluss zu sehen ist, zeigt die Startseite darunter nur
Abschnitte mit Inhalt: **Auf einen Blick** mit Kennzahlen über null, **Braucht Aufmerksamkeit**
mit Einträgen, **Meine Einsätze** und **Heute** mit Plänen, und die **Lagekarte**, sobald der
Schritt eines Aufgabenbereichs erledigt ist. Ein neuer Betriebshof sieht deshalb nur die
Begrüßung und die Stadt. Bis die Startseite weiß, ob die Einrichtung erscheint, zeigt sie unter
der Begrüßung noch nichts, damit keine leeren Abschnitte kurz aufblitzen. Kann sie das nicht
ermitteln, weil eine Anfrage fehlschlägt, zeigt sie die Abschnitte wie gewohnt. Ist die
Einrichtung geschlossen oder abgeschlossen, steht die Startseite wieder vollständig da, auch mit
den Hinweisen für leere Abschnitte.

Was du schon gesehen oder geschlossen hast, merkt sich der Browser, getrennt für jede Person
und jede Organisation. In einem anderen Browser oder auf einem anderen Gerät kann eine Meldung
deshalb noch einmal erscheinen. Kann der Browser nichts speichern, gilt das Gemerkte nur bis zum
Neuladen: Das Schließen wird dann vergessen, und danach gibt es keine Meldung zu bereits
erledigten Schritten.

## Von hier aus weiter

Für die vollständige Übersicht aller Bereiche nutzt du die
[Seitennavigation](./getting-started.md#seitennavigation); über den Navigationspfad in
der Kopfzeile kommst du von jeder tieferen Seite mit einem Klick auf **Dashboard**
wieder hierher zurück.
