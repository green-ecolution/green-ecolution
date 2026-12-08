---
slug: getting-started
title: Erste Schritte
part: intro
summary: Anmelden, sich in der Oberfläche zurechtfinden, die Sprache wechseln und Green Ecolution als App installieren.
routes: ['/login']
---

## Anmelden

Über die Schaltfläche **Anmelden** gelangst du zur Anmeldeseite. Green Ecolution
prüft Benutzername und Passwort nicht selbst, sondern überlässt das einem eigenen
Anmeldedienst, der zusammen mit der Anwendung betrieben wird. Deshalb wechselt der
Browser dafür kurz auf eine eigene Seite: Dort gibst du Benutzername und Passwort ein
und bestätigst die Eingabe. Danach kehrst du automatisch zu Green Ecolution zurück,
entweder auf die Seite, die du zuvor aufrufen wolltest, oder auf das Dashboard. Gehörst du
der obersten Organisation der Instanz an, öffnet sich stattdessen die
[Mandantenübersicht](./admin-tenants.md).

Benutzerkonten legt nicht jede Person selbst an, sondern wer in deiner Organisation die
Berechtigung dazu hat, siehe [Eine Person hinzufügen](./settings-team.md#eine-person-hinzufugen).
Hast du noch keine Zugangsdaten oder hast du dein Passwort vergessen, ist die Verwaltung
deiner Organisation die richtige Anlaufstelle.

![Die Anmeldeseite, zu der die Schaltfläche Anmelden führt](../images/login.png)

## Aufbau der Oberfläche

Nach der Anmeldung besteht die Oberfläche aus vier wiederkehrenden Elementen: der
Seitennavigation, dem Navigationspfad, dem Benutzermenü sowie Kopf- und Fußzeile.

![Die Oberfläche nach der Anmeldung mit ausgeklappter Seitennavigation, Navigationspfad und Benutzermenü](../images/app-shell.png)

### Seitennavigation

Die Seitennavigation gliedert sich in die vier Bereiche **Grünflächen**, **Bestand**,
**Planung** und **Weiteres**. Unter **Grünflächen** liegen Karte, Bäume und
Bewässerungsgruppen, unter **Bestand** die Sensoren und, sobald der Bestand eingeschaltet ist,
die Abfallbehälter, unter **Planung** Einsatzpläne und Fahrzeuge, unter **Weiteres** das
Handbuch und die Auswertung. Die Bäume erscheinen, sobald der Bestand Bäume eingeschaltet ist,
die Bewässerungsgruppen und die Auswertung nur mit der Bewässerung. Ist der Bestand Bäume
nicht eingeschaltet, entfällt der Bereich **Grünflächen**, und die Karte steht unter
**Bestand**. **Einstellungen** und das Benutzermenü sind davon getrennt
am unteren Rand der Navigation angeheftet. Welche Einträge du siehst, hängt von deinen
Rollen ab; mehr dazu steht in [Rollen und Sichtbarkeit](./introduction.md#rollen-und-sichtbarkeit).

Am Desktop wie auf dem Tablet lässt sich die Seitennavigation über die Schaltfläche zum
Ausklappen beziehungsweise Einklappen auf eine schmale Symbolleiste verkleinern, wenn
mehr Platz für den Inhalt gebraucht wird. Auf schmalen Bildschirmen wie einem Smartphone
ist die Navigation zunächst verborgen und öffnet sich über das Symbol für die
Hauptnavigation oben links.

### Benutzermenü

Über deinen Avatar öffnest du das Benutzermenü. Es zeigt, mit welcher E-Mail-Adresse du
angemeldet bist, und führt über **Dein Profil** zu deinen persönlichen Daten oder über
**Abmelden** zurück zur Startseite, von der aus du dich bei Bedarf erneut anmelden kannst.
Auf breiten Bildschirmen liegt der Avatar am
unteren Rand der Seitennavigation, auf schmalen Bildschirmen wie einem Smartphone
stattdessen oben rechts in der Kopfzeile.

### Organisation wählen

Gehörst du mehreren Organisationen an oder verwaltest du eine Organisation mit
Untereinheiten, findest du im Benutzermenü den Eintrag **Organisation**. Er öffnet den
Organisationsbaum, den du erreichen kannst. Solange du nichts ausgewählt hast, ist deine
eigene Organisation markiert, und du siehst alles, was deine Rollen abdecken. Ab neun
Einträgen steht oberhalb der Liste ein Suchfeld bereit. Mit nur einer Organisation fehlt
der Eintrag. Der Einstieg in die Einstellungen öffnet die Organisation, die du im Benutzermenü
gewählt hast, oder deine eigene. In den Einstellungen selbst bestimmt eine eigene
Organisationswahl, wessen Einstellungen du bearbeitest, ohne die Ansicht der übrigen
Anwendung zu ändern; sie ist unter [Einstellungen](./settings-profile.md#aufbau-der-einstellungen)
beschrieben.

Wählst du eine Organisation, gilt die Auswahl samt ihren Untereinheiten. Karte, Listen,
Einsatzpläne und Dashboard zeigen dann nur noch, was zu diesem Teil
gehört, und die Karte öffnet sich an dem Ausschnitt, der für diese Organisation
eingestellt ist. Ausgenommen sind die Zahlen auf der Seite mit den Systeminformationen, die immer
die gesamte Instanz abbilden. Neue Objekte legst du in der gewählten Organisation an; in
Formularen kannst du weiterhin eine ihrer Untereinheiten auswählen. Deine eigenen Rechte
behältst du dabei nur innerhalb der gewählten Organisation. Hast du an anderer Stelle des
Baums mehr Rechte, spielen sie in dieser Ansicht keine Rolle, bis du wieder wechselst.
Wählst du deine eigene Organisation, hebt die Anwendung die Auswahl auf, und du bist
wieder in der gewohnten Ansicht.

![Das geöffnete Benutzermenü mit dem Untermenü zur Auswahl der Organisation](../images/organization-scope-menu.png)

Bist du in einer anderen als deiner eigenen Organisation, erscheint sie auf deiner Karte
im Benutzermenü anstelle der E-Mail-Adresse. Der Browser merkt sich die Auswahl für dein Konto, sodass sie nach einem Neuladen
erhalten bleibt. Öffnest du einen Link auf ein Objekt, das außerhalb der gewählten
Organisation liegt, meldet die Anwendung es als nicht gefunden oder zeigt **Kein
Zugriff**. In beiden Fällen bietet sie an, **Zu meiner Organisation wechseln**.

### Kopf- und Fußzeile

Die Kopfzeile ist auf jeder Seite sichtbar. Links zeigt der Navigationspfad, wo du dich
gerade befindest, beginnend beim **Dashboard**; jede Station darin ist anklickbar und
führt eine Ebene zurück. Rechts daneben liegt ein
Fragezeichen-Symbol für **Hilfe zu dieser Seite**. Es öffnet direkt das
Handbuchkapitel, das zur gerade angezeigten Seite gehört, sodass sich dieses Handbuch
auch aus der laufenden Arbeit heraus aufrufen lässt.

Die Fußzeile trägt die aktuelle Versionsnummer sowie die Links **Handbuch**, **Kontakt**,
**Impressum** und **Datenschutz**. Auf der Kartenansicht wird sie ausgeblendet, damit
die Karte den vollen Platz erhält.

## Sprache wechseln

Green Ecolution spricht Deutsch und Englisch. Am schnellsten wechselst du im
Benutzermenü, das sich über dein Namenskürzel am Fuß der Seitennavigation öffnet: Dort
liegt unter den Einträgen **Dein Profil** und **Abmelden** der Umschalter **Sprache**
mit den beiden Optionen. Dieselbe Auswahl findest du im Abschnitt **Sprache** am Fuß
deiner Profilseite. Die Auswahl wirkt sofort und gilt für den jeweiligen Browser, in dem
du angemeldet bist.

## Green Ecolution als App installieren

Green Ecolution lässt sich auf allen Geräten als App installieren, sodass sie mit einem
eigenen Symbol startet und ohne die Adressleiste des Browsers läuft. Auf Smartphone und
Tablet gewinnst du dadurch spürbar Platz für Karte und Formulare, am Desktop erhält die
Anwendung ein eigenes Fenster in der Taskleiste beziehungsweise im Dock. Funktional
unterscheidet sich die installierte App nicht von der Anwendung im Browser; nur der Weg
zur Installation ist auf jedem System ein anderer.

### Auf dem Desktop mit Chrome oder Edge

In der Adressleiste erscheint rechts ein Installationssymbol. Ein Klick darauf öffnet
eine Rückfrage, die du mit **Installieren** bestätigst. Alternativ findest du den
Eintrag im Menü des Browsers unter **Green Ecolution installieren**. Danach startet die
Anwendung als eigenes Fenster und lässt sich wie ein gewöhnliches Programm an die
Taskleiste oder das Dock anheften.

![Das Installationssymbol in der Adressleiste von Chrome mit der Rückfrage zur Installation](../images/install-desktop-chrome.png)

### Auf iPhone und iPad mit Safari

Safari bietet die Installation nicht von sich aus an, sondern nur über das Teilen-Menü:

1. Tippe auf das Teilen-Symbol.
2. Wähle **Zum Home-Bildschirm**.
3. Bestätige mit **Hinzufügen**.

![Die drei Schritte in Safari: das Menü mit dem Eintrag Teilen, das Teilen-Menü mit Zum Home-Bildschirm und die abschließende Bestätigung mit Hinzufügen](../images/install-ios-safari.png)

### Auf Android

In Chrome führt der Weg über das Menü:

1. Öffne das Menü über das Symbol mit den drei Punkten oben rechts und wähle den Eintrag
   zum Installieren.
2. Bestätige den Hinweis mit **Installieren**.

An geeigneter Stelle, etwa beim Scannen eines QR-Codes zur Aktivierung eines Sensors,
bietet Green Ecolution die Installation auch von sich aus an. Dann erscheint der Hinweis
ohne Umweg über das Menü, und es genügt der zweite Schritt.

![Links das Menü von Chrome mit dem Eintrag zum Installieren, rechts der Hinweis mit der Schaltfläche Installieren](../images/install-android.png)

> [!NOTE]
> Bei einem privaten Fenster beziehungsweise Inkognito-Modus bieten die Browser die
> Installation nicht an. Öffne die Anwendung dann in einem gewöhnlichen Fenster.
