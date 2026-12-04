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
- **Behälter voll** zählt die vollen Abfallbehälter.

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

Ist ein Betriebshof noch nicht eingerichtet, steht ganz oben die Checkliste **Richte deinen Betriebshof
ein**. Sie führt durch die Schritte, die nötig sind, damit die Startseite später Sinnvolles
zeigt. Darunter steht, wie viele Schritte schon erledigt sind. Dabei zählen nur die
Pflichtschritte:

- **Aufgabenbereich einschalten** führt in die Einstellungen der Aufgabenbereiche. Welche
  Aufgabenbereiche dort zur Wahl stehen, gibt zuerst die Verwaltung der Instanz frei. Bei
  einem ganz neuen Betriebshof ist das oft noch keiner, dann wendest du dich an sie.
- **Objekte anlegen** führt zum Anlegen oder Importieren der Objekte eines
  Aufgabenbereichs. Ist nur ein Aufgabenbereich eingeschaltet, trägt der Schritt dessen
  Wortlaut, etwa **Bäume anlegen oder importieren** bei der Bewässerung oder
  **Abfallbehälter anlegen** bei der Abfallsammlung. Bei mehreren Aufgabenbereichen gilt
  der Schritt erst als erledigt, wenn jeder Bereich Objekte hat.
- **Station anlegen** öffnet die Stationen. Dort beginnen und enden die Touren.
- **Fahrzeug anlegen** öffnet das Formular für ein neues Fahrzeug.

Dazu kommt der Schritt **Sensor anbinden**, als **Empfohlen** markiert. Er zählt nicht zum
Fortschritt und hält die Checkliste auch nicht offen. Erledigte Schritte tragen ein Häkchen.
Stationen einer übergeordneten Organisation zählen für Betriebshöfe darunter mit.

Fehlt dir für einen Schritt das Recht, steht an ihm der Hinweis, dass die Verwaltung deines
Betriebshofs ihn erledigen kann, und er hat keinen Knopf. Kannst du keinen der offenen
Schritte selbst ausführen und ist der Betriebshof noch nicht eingerichtet, zeigt die
Startseite stattdessen den Hinweis **Einrichtung läuft**. Sobald erste Daten da sind,
verschwindet er und die Startseite zeigt wie gewohnt, was ansteht. Einen Schritt, dessen
Stand du nicht sehen darfst, etwa die Fahrzeuge ohne Leserecht für Fahrzeuge, zählt die
Startseite dabei weder als offen noch als erledigt. Auf einem eingerichteten Betriebshof
erscheint der Hinweis deshalb auch dann nicht, wenn dir solche Leserechte fehlen.

Neben der Liste steht eine kleine, bewegte Stadt in isometrischer Ansicht. Jeder Schritt
ist dort ein Ort: das Rathaus für die Aufgabenbereiche, der Stadtpark für die Objekte, der
Betriebshof für die Station, der Stellplatz für die Fahrzeuge und die Messstelle für den
Sensor. Fährst du mit der Maus über einen Schritt der Liste oder über eine Markierung in
der Stadt, oder fokussierst du sie mit der Tastatur, erklärt eine Karte, was an diesem
Ort passiert. Erledigte Schritte erscheinen in der Stadt als fertig. Die Stadt ist eine
Veranschaulichung, bedienen musst du sie nicht: Jede Aktion erreichst du über die Liste.
Unterstützt dein Browser kein WebGL oder hast du im Betriebssystem reduzierte Bewegung
eingestellt, zeigt die Stadt ein Bild oder ein Standbild ohne Animation.

![Die Checkliste für einen leeren Betriebshof mit der Stadt und der Erklärkarte zum Betriebshof](../images/dashboard-setup.png)

Sind alle Pflichtschritte erledigt, verschwindet die Checkliste und die Startseite zeigt
nur noch den laufenden Betrieb.

## Von hier aus weiter

Für die vollständige Übersicht aller Bereiche nutzt du die
[Seitennavigation](./getting-started.md#seitennavigation); über den Navigationspfad in
der Kopfzeile kommst du von jeder tieferen Seite mit einem Klick auf **Dashboard**
wieder hierher zurück.
