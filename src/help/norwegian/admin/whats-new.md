# Hva er nytt for turneringsarrangører

## Utgitt 2026-12-31

### Turneringen

- **En knapp som trykkes to ganger, gjør det én gang.** Et dobbeltklikk på en knapp som **Arkiver** eller **Opp** kunne sende endringen to ganger, og nettstedet sa da at den ikke kunne lagres selv om den var det, eller flyttet en spiller to plasser. Et nytt trykk blir nå forbigått til det første er ferdig og listen er lest på nytt. Hvis en knapp ikke ser ut til å gjøre noe, vent et øyeblikk og trykk igjen. Gjør den fortsatt ingenting, som kan skje hvis forbindelsen din ble brutt underveis, last siden på nytt.

- **Du får ikke et spørsmål mens noe annet blir gjort.** **Fjern** og **Trekk** på fanen **Spillere** i en konkurranse, og **Arkiver** på den samme fanen i turneringen, venter til den siste endringen er ferdig før de spør om du er sikker, slik at svaret gjelder spilleren du trykket på.

### Konkurranser

- **En blokks runder velges ved navn.** **Runder** er nå et valg mellom **Enkel serie**, **Dobbel serie** og **Trippel serie**, der det før var et tall å skrive inn. En blokk som allerede har mer enn tre runder, beholder dem med mindre du velger en av disse.

- **En spiller som ikke kan legges til, forblir valgt,** med grunnen under, slik at du ser hvem det gjelder. Den neste spilleren kan velges mens den forrige fortsatt legges til, og går ikke lenger tapt når listen kommer tilbake.

### Resultater

- **Buer og Mål kan leses i sin helhet** i dialogen **Legg til resultat** i en Advantage-konkurranse, der begge ordene ble kuttet. På en smal telefon har spilleren en egen linje over dem.

- **Hjelpen sier hvordan en konkurranse spilles som Advantage Golf Croquet,** i [Konkurranser](../tournament-managers/standard-tournament/competitions.md), og [hvordan resultatene legges inn](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Kontoen din

- **Å be om en vei inn igjen i kontoen din trenger skripting,** slik registreringen gjør, siden siden nå bruker Googles reCAPTCHA for å skille et menneske fra et program.

### Apper

- **En app kan gjøre mer av det du gjør her.** Med nøkkelen din kan den lese, redigere og slette notater fra ledere, liste poengførerne, lagene og spillerne deres, rette spillere, lag og tester, endre en konkurranse eller gjøre den om til et annet slag, og si hva en spiller tar med seg. En poengførers nøkkel kan fortsatt bare gjøre det som gjøres med resultater. [GET-endepunktene](../api/get-endpoints.md#managers-only) og [POST-endepunktene](../api/post-endpoints.md) sier hvordan.

- **En app kan liste [turneringene du har ansvar for](../api/get-endpoints.md#my-tournaments),** slik at du kan velge en i stedet for å skrive adressen.

## Utgitt 2026-12-20

### Kontoen din

- **Et nytt passord stopper API-nøklene dine.** Setter du et passord fra lenken et glemt passord sender, eller endrer det på profilen din, trekkes alle API-nøklene på kontoen din tilbake, så en app du har gitt en nøkkel, må få en ny. Siden eller e-posten som følger, sier det, og nøklene blir stående i listen din, merket som tilbakekalt.

- **[Personvernerklæringen](../privacy.md) sier hvem som ser navnet ditt:** de andre lederne av turneringene dine, de verdensrangeringsansvarlige for idretten deres og nettstedets administratorer, og alle, på en kommentar du skriver.

### Hva publikum ser

- **Årets turneringer er ett trykk unna fra hver side,** med **Turneringer** blant lenkene, og på en telefon i den festede linjen ved siden av hjem-symbolet.

- **Et notat eller en kommentar der en linje begynner med to turnummer, vises.** En linje som "1. 1. Sam roquets Alex" hindret hele notatet i å vises. Nå vises den slik den ble skrevet.

- **[Personvernerklæringen](../privacy.md) snakker også til spillere,** og sier hva som lagres om dem og hvem som ser det, og hvordan en spiller kan be om å få navnet sitt fjernet.

### Apper

- **En app kan finne en turnering ut fra adressen og endre detaljene.** `GET .../tournaments/at/{year}/{sport}/{slug}` svarer med turneringen på den adressen, og [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) endrer bare feltene som sendes, slik at en turnering som er opprettet under ett navn, kan få nytt navn og beholde adressen.

- **En app som bruker din egen innlogging, kan spørre hva du får gjøre** i en turnering, og det den leser, telles mot kontoen din i stedet for å deles med alle på samme adresse.

- **En konkurranses partier sier til en leder eller poengfører om spillerne kan endres,** som `playersChangeable`, slik at en app vet på forhånd om en retting blir avvist.

## Lansert 2026-12-18

### Turneringen

- **Spillere og konkurranser kan dras i rekkefølge.** På fanene **Spillere** og **Konkurranser** i turneringen, og på fanen **Spillere** i en konkurranse, drar et håndtak i begynnelsen av hver rad den med mus eller finger til et annet sted, i ett trekk, i stedet for et trykk på **Opp** eller **Ned** for hver plass. Slipper du der den begynte, eller trykker på Escape, flyttes ingenting. Håndtaket tilbys der **Opp** og **Ned** er, og de er der fortsatt for tastaturet.

### Spillere

- **Hver verdensrangeringsspiller som tilbys, sier hvilket land de er fra,** slik at to spillere med samme navn kan skilles fra hverandre, og to golf croquet-spillere med samme navn tilbys som to.

- **Et verdensrangeringsnavn følger et navn som er endret til en annen spillers.** Der du endrer en spillers navn til et uten ord felles med navnet de hadde, uansett store og små bokstaver og aksenter, følger verdensrangeringsnavnet med, slik det allerede fulgte en retting av et navn rangeringene ikke kjenner. Det går tilbake når navnet er en retting igjen, og et verdensrangeringsnavn du selv har skrevet, endres aldri.

- **Et verdensrangeringsnavn valgt fra tilbudene er knyttet til den verdensrangeringsspilleren,** slik at når verdensrangeringene gir dem nytt navn, får hver spiller som er knyttet til dem, nytt navn med dem. Fanen **Rangeringer** lister hver omdøping siden gjorde, med navnene før og etter og dagen, slik at en leder som finner et verdensrangeringsnavn endret, kan se hvorfor.

### Konkurranser

- **Fanen Rangeringer begynner med å si hvilke konkurranser rangeringsfilen utelater, og hvorfor:** spilt med handicap, med tillatte uavgjorte resultater, Advantage Golf Croquet, eller ikke krysset av for å telle mot verdensrangeringene. Der ingen utelates, står det «Alle konkurranser er tatt med.» En verdensrangeringsansvarlig, som ikke får se fanen **Konkurranser**, kan nå skille en feil fra et valg.

- **En blokks rutenett viser hva hver spiller har ført videre,** i en gruppe kolonner med overskriften **Overført** mellom spillerkolonnene og totalene, der noen i blokken fører noe videre. Et tall ført videre som 0 vises som 0, og et som aldri er ført videre, er tomt. I en blokk med enkeltpartier der en spiller fører kampseiere videre som ikke er partiseirene, viser rutenettet **Kamper**, **Seiere** og **Nettobuer**.

- **En Advantage-konkurranse fører netto SF% videre, ikke buer.** En bue som føres videre, er ikke et prosentpoeng, så den teller ikke lenger mot netto SF% i en Advantage-blokk eller sveitsisk. Dialogen **Før videre** for en Advantage-konkurranse spør om netto SF% i stedet for buer, som kan være under 0, og rutenettet til en Advantage-blokk viser den under **Netto SF%**. Å lagre dialogen beholder alle tall den ikke spør om.

### Hva publikum ser

- **Navnet på en turnering ruller bort med siden,** på en stripe under den festede grønne linjen, slik at et langt navn ikke lenger tar to eller tre linjer på hver skjerm.

- **På en telefon er veien hjem ved siden av menyknappen,** i den festede linjen.

- **Lesere kan fjerne en turnering fra Dine nylige turneringer,** med krysset på slutten av raden.

- **Spanias regioner er dets autonome samfunn,** der de før var provinser. En turnering som holdes i en provins, hører til den provinsens samfunn.

### Apper

- **En konkurransens spillere og Bye-er kan leses, og settes på en plass.** `GET .../competitions/{competition}/players` lister dem i konkurransens rekkefølge, hver med sin plass talt fra 1. En spiller eller en Bye kan føres inn på en plass og flyttes rett til en med `move?place=n`, slik at en app som lager sin egen utslagning kan sette Bye-ene der trekningen har dem. En turnerings spillere og konkurranser kan flyttes til en plass på samme måte.

- **En turnerings spillere leses i turneringens rekkefølge,** hver med `position`, og en blokks stilling sier hvilken rad i rutenettet hver spiller står i, som `displayOrder`.

## Lansert 2026-12-14

- **Nettstedet er gjort om fra TypeScript til Rust, for bedre ytelse.**

### Konkurranser

- **Slaget til en konkurranse kan endres inntil et parti er lagret i den.** **Rediger** spør nå om slaget, så en blokk, en utslagning eller en sveitsisk kan gjøres til hvilken som helst av de andre, med den nye formen, i stedet for å arkiveres og legges til på nytt. Når et parti er lagret i den, avvises endringen. Slaget til en taperutslagning tilbys ikke.

- **Det spørres om walkover uansett hvordan det skrives.** "wo", "walkover", "walk over" og "walk-over" i et resultat åpner nå dialogen som spør om motstanderen skal trekkes, slik "w/o" gjorde. Det er de engelske ordene nettstedet ser etter. Ord som bare inneholder bokstavene, som "two" eller "won", gjør det ikke.

- **Fanen Resultater viser blyanten til Rediger og søppelkassen til Arkiver på en telefon.** Knappene ble tegnet som tomme bokser.

### Hva publikum ser

- **En spillers navn og det som er kjent om dem holdes hver for seg samlet.** Handicapet, hva de representerer og flagget deres brytes aldri over linjer. På en telefon står de på en rad under navnet; på alt bredere står de ved siden av det der det er plass. En spiller som har trukket seg, har alt sammen gjennomstreket.

- **Der begge spillerne i en utslagskamp har trukket seg, sender den offentlige siden videre den som trakk seg sist,** slik konkurransen gjør.

- **Lesere kan skrive til administratoren fra bunnteksten,** via navnet i opphavsrettslinjen, for et spørsmål som ikke er en feil.

## Lansert 2026-11-25

### Turneringen

- **Det spørres før en turnering med et navn som ligner en test lagres.** Lager du en turnering med hele ordet «test», «testing», «trial», «fake» eller «dummy» i navnet, åpnes først en dialog som sier at turneringen blir beholdt og listet for alle, og som lenker til prøvenettstedet, der en test hører hjemme. **Lagre denne turneringen** lager den, og **Avbryt** lar skjemaet stå som du skrev det. Det spørres ikke på et prøvenettsted, og heller ikke når en turnering endres.

### Konkurranser

- **En walkover skrevet som resultat spør om motstanderen skal trekkes.** Trykker du **Legg til parti** på et resultat med «w/o» i, åpnes en dialog som nevner taperen: **Trekk motstanderen**, **Legg til resultat** eller **Avbryt**. Å trekke motstanderen legger ikke til noe parti og tømmer resultatdialogen for det neste. En spiller som er trukket, spiller ikke mer, og partiene vedkommende ikke har spilt, avgjøres uten vedkommende, noe som teller bedre enn et parti som aldri ble spilt. Det spørres bare for et nytt resultat, og ikke i en testkonkurranse eller en Advantage-konkurranse.

### Apper

- **API-et er nå `v1`.** En apps adresser er på `/api/v1` der de var på `/api/v0`. En app som fortsatt kaller `/api/v0`, sendes til den nye adressen med en omdirigering og virker derfor videre, men den bør endres, siden omdirigeringen kan bli fjernet.

## Lansert 2026-11-24

### Konkurranser

- **Oversikten for en blokk sier også nettopartier.** Der kampene i en blokk er det beste av mer enn ett parti, sier oversikten seiere, tap, nettopartier og nettobuer, siden nettopartier avgjør en uavgjort stilling før buer. Oversikten sier ikke lenger hvordan spillerne rangeres.

- **Flisen til en konkurranse i seksjonslinjen er like bred som navnet.** Et kort navn har ikke lenger en flis like bred som et langt.

### Apper

- **En nøkkel kan nå endre ting.** En nøkkel laget for å lese og skrive kan i en turnering gjøre det kontoen den ble laget for kan gjøre: en leders nøkkel alt, og en poengførers nøkkel det som gjøres med resultater og ingenting annet. Lag en under **API-nøkler** i kontoen din, begrens den til én turnering om du vil, og trekk den tilbake når som helst. Hjelpesiden **API-ets POST-endepunkter** sier hva en app kan sende. De settes fortsatt, og noen vil bli tatt bort. Hold en nøkkel like hemmelig som et passord.

## Lansert 2026-11-22

### Turneringen

- **Newzealandske krokketregioner kan velges.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury og de andre regionene New Zealands nasjonale turneringer deles inn i, er med som en turnerings region, ved siden av provinsene.

- **E-posten om en nasjonal eller internasjonal status som er fjernet, sier det.** Når administratoren tar statusen bort fra en turnering, sier e-posten til arrangørene nå at den er fjernet, og ber deg si hvorfor du er uenig, hvis du er det. Den gir Australian Open som eksempel på en nasjonal turnering og WCF Association Croquet Singles som en internasjonal.

### Spillere

- **Et navn i verdensrangeringen som verdensrangeringen ikke kjenner, følger et rettet navn.** Å rette et navn lot **Spillerens navn i verdensrangeringen** stå som det var, så en spiller som ble lagt til som «aaa» og rettet til «Tim Murphy» var fortsatt kjent i rangeringen som «aaa». Der rangeringen ikke kjenner navnet spilleren ble åpnet med, blir det nå det rettede navnet mens du skriver det, til du selv skriver i verdensrangeringsnavnet. Ett rangeringen kjenner, vist med haken ved siden av, beholdes.

- **En handicap vises som det tallet den er.** Listen over spillere viser «4» for en handicap du skrev som «4.0» og «4» for «+4». En handicap med desimal, for eksempel «-1.5», vises som den er. Du kan fortsatt skrive den med fortegn eller punktum.

### Apper

- **En app kan lese turneringene dine fra nettstedets API.** Nettstedet har et åpent API (se **Hjelp for apputviklere**), som bare leser foreløpig. Du kan lage en nøkkel under **API-nøkler** i kontoen din for å gi en app en egen kvote: den kan lages for bare å lese, eller for å lese og skrive, den kan begrenses til én turnering, og du kan trekke den tilbake når som helst. Hold en nøkkel like hemmelig som et passord.

### Hva publikum ser

- **De kommende turneringene på startsiden tar med en turnering som startet de siste to dagene.** En turnering vises fra seksti dager før den starter til dagen den slutter, men en som startet for mer enn to dager siden, utelates. Så de dagene den spilles, kan den finnes før noen har ført inn et parti i den, og etter de to første dagene står den blant de siste resultatene når et parti er lagt til.

- **En utslagning sier hva hver runde sine kamper er best av.** Over hver runde i en utslagnings oppsett, og under hver runde sitt navn i oppsummeringen, står det nå «Best av 3», eller det du har valgt for runden, slik at ingen må telle resultatrutene for å få vite det. Se [Hva publikum ser](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Lansert 2026-11-15

### Turneringen

- **De to avmerkingene for et nasjonalt og et internasjonalt arrangement står i en boks under «Valgfritt».** På siden som oppretter eller endrer en turnering var **Arrangement på nasjonalt nivå** og **Arrangement på internasjonalt nivå** det eneste det ble spurt om under undertittelen, og noen tok dem for et valg som måtte gjøres. En turnering trenger ikke være noen av delene, og boksen sier det nå. Ordet er lagt til i hvert språk nettstedet finnes på, og oversettelsene som ikke er engelske, trenger et blikk fra en som har språket som morsmål.

- **En turnering som bare ble laget som en test, kan administratoren arkivere, og du får beskjed.** Noen som lærer nettstedet, lager av og til en turnering på det virkelige nettstedet som alltid bare var en test. Administratoren kan nå arkivere den og sende e-post til arrangørene, med et prøvenettsted nevnt der de kan øve. Ingenting slettes, så en arkivert turnering kan gjenopprettes. Arrangører som har glemt kontoen sin, og poengførere, får ikke e-post.

### Spillere

- **Et dobbeltpar kan skrives med skråstrek, pluss eller det engelske ordet «and», ikke bare med &.** «Sam Someone / Alex Another» er samme par som «Sam Someone & Alex Another». Ordet «and» teller bare når det står alene, så et navn som «Sam Anderson» regnes ikke som et par. Der et par spiller i en sveitsisk eller en blokk, sies det «T. Murphy & A. Sharpe» i et sveitsisk resultat og «TM&AS» øverst i en blokktabell.

## Lansert 2026-11-11

### Turneringen

- **Navnet på en turnering foreslår navnene nettstedet allerede har.** En turnering er ofte en del av en serie som spilles hvert år under nesten samme navn. Mens du skriver i **Navn** på siden som oppretter eller endrer en turnering, foreslås derfor navnene på nettstedets turneringer. Et navn foreslås når det har hvert ord du har skrevet, i hvilken som helst rekkefølge og med hvilke som helst store og små bokstaver, så «CNSW Bronze» finner «CNSW AC Bronze Medal». Velg et forslag med et klikk, eller med piltastene og Enter, og endre det som du vil. Escape skjuler forslagene. Et navn foreslås én gang uansett hvor mange turneringer som har det, og en turnering du endrer, får ikke sitt eget navn foreslått.

### Konkurranser

- **En konkurranse åpnes på fanen Resultater når et parti er lagt inn.** Når du kommer tilbake til en konkurranse for å legge inn flere resultater, trenger du ikke lenger trykke på **Resultater** hver gang. En konkurranse uten parti i bruk, også en der det eneste partiet er arkivert, åpnes fortsatt på **Spillere**. En poengfører ser bare **Resultater**, som før.

- **Når en konkurranse eller en test arkiveres, får navnet et tall etter seg, så navnet kan brukes igjen.** En konkurranse som er laget med feil slag, må arkiveres og legges til på nytt, og den nye kan nå få navnet den gamle hadde. Når «Block A» arkiveres, heter den «Block A (1)», med det første tallet som ingen annen konkurranses navn slutter på. Adressen blir som den var, og en konkurranse som gjenopprettes, beholder det nye navnet. En test som arkiveres, får tall på samme måte, og blir som den var når lagets korte navn endres. Se [Konkurranser](../tournament-managers/standard-tournament/competitions.md).

## Lansert 2026-11-10

Dette er de største endringene for dem som arrangerer turneringer. [Hjelpen for turneringsarrangører](../tournament-managers/index.md) har alle detaljene.

### Spillere

- **Spillere registreres én gang, i turneringen.** Før ble spillerne lagt til inne i hver konkurranse. Nå er turneringens fane **Spillere** stedet der du legger til, retter, ordner og arkiverer dem, og en spiller som er rettet der, er rettet i alle konkurransene hun eller han er med i, og på alle offentlige sider. Se [Spillere](../tournament-managers/standard-tournament/players.md).

- **Mange spillere kan legges til på en gang.** På fanen **Spillere** trykker du på **Legg til spillere**, ved siden av **Legg til spiller**, og limer inn en liste med én linje for hver spiller. Alle spillerne på listen blir lagt til. Første rad i listen navngir feltene.

- **Et dobbeltpar kan lages av to spillere som allerede er registrert.** På fanen **Spillere** trykker du på **Legg til par**, velger første og andre spiller og trykker på **Legg til par** igjen. Paret får navnet «Sam Someone & Alex Another», eller «Peter & Rosie Landrebe» når begge har samme etternavn. Dialogen blir stående åpen, så du kan lage neste par. Se [Spillere](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **En spiller kan ha handicap**, for eksempel 4, +4 eller -1.5. Det vises etter spillerens navn, sammen med det spilleren representerer hvis det er noe, som i Tim Murphy (4, Australia).

- **Det en spiller representerer, foreslås.** Mens du skriver det, foreslås klubbene og landene som spillere er lagt til som representerer, i alle turneringer og alle idretter. Skriv to bokstaver for å begynne.

### Konkurranser

- **Én knapp legger til en konkurranse.** I stedet for de separate knappene for ny blokk, ny sveitsisk og ny utslagning trykker du på **Legg til konkurranse**. Dialogen spør om navnet og slaget (en blokk, en utslagning eller en sveitsisk), og så om det slaget trenger: hva hver kamp er best av, og for en utslagning plassene i trekningen. Den blir stående åpen, så du kan legge til flere på en gang. En konkurranses slag kan ikke endres etterpå: arkiver den og legg den til på nytt. Se [Konkurranser](../tournament-managers/standard-tournament/competitions.md).

- **En utslagning kan ta imot taperne fra en runde i en annen utslagning.** I dialogen for en utslagning trykker du på **Legg til taperutslagning**, gir den et navn og velger runden som taperne skal spille videre fra. Spillerne settes inn der etter hvert som hver kamp er avgjort, så du trenger ikke legge dem inn for hånd.

- **En blokk kan få beskjed om hvordan spillere med like mange vunne kamper skilles fra hverandre.** I dialogen for en blokk velger du **Uavgjortregler**: nettopartier, så nettobuer, så hvem som slo hvem; hvem som slo hvem alene; eller annet, som er ingen kjent metode, slik at spillerne står likt og deler en plassering. En ny blokk begynner med nettopartier, så nettobuer, så hvem som slo hvem.

- **En konkurranse kan angi det høyeste antallet buer partiene spilles til.** I en konkurransedialog tar **Maksimalt antall buer** et helt tall på minst 1. La det stå tomt for ingen grense, og konkurransen får det vanlige for idretten sin: 26, eller 13 i golfcroquet.

### Spillere i en konkurranse

- **Spillere legges inn i en konkurranse fra en liste.** På en konkurransesiden velger du en spiller fra turneringen i nedtrekkslisten og trykker på **Legg til spiller**. Nedtrekkslisten tilbyr bare spillere som ikke allerede er i konkurransen. I en utslagning tilbyr den også **Bye** for plassene som blir til overs. Se [Spillere i en konkurranse](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Flere spillere kan legges til i en konkurranse på en gang.** På fanen **Spillere** i en konkurranse trykker du på **Legg til flere**, ved siden av **Legg til spiller**, krysser av for spillerne du vil ha, eller ruta over listen for alle, og trykker på **Legg til valgte**. De settes inn i turneringens rekkefølge. Hvis noen ikke kan legges til, sier en ny dialog hvilke og hvorfor, og spør om resten skal legges til. Se [Spillere i en konkurranse](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### Turneringen

- **En ny turnering begynner i måneden det er nå.** Starten er den første i denne måneden og slutten er samme dag, og slutten følger starten til du velger en egen.

- **Velg land, delstat eller provins, og idrett fra lister.** En turnering trenger et land og en idrett. Velger du et annet land, tømmes delstaten eller provinsen. Flagget til en spiller eller et lag velges fra en liste, med de travleste landene først.

- **Avsnittslinjen følger med på konkurransene.** Etter at du har lagt til, endret, flyttet, arkivert eller gjenopprettet en konkurranse eller en test, viser linjen på turneringens side det turneringen nå har, uten at du åpner siden på nytt.

- **Et hjelpeikon på flere av adminsidene.** Det runde spørsmålstegnet står på sidene som oppretter og endrer en turnering, på fanelinjen til en turnering og til en konkurranse, og ved siden av listen over turneringer. Hvert ikon fører til hjelpen for det du ser på, i en ny fane, så siden blir stående.

### Notater

- **Lederens notater: bruk dem i stedet for en kommentar for å si fra til spillerne om det de trenger å vite.** Formatet, en endring i spillerekkefølgen, tidspunktet for lunsj. Et notat skrives på turneringens fane **Notater**, med en tittel og en beskrivelse i Markdown, og du kan se en forhåndsvisning før du legger det til. Spillerne finner notatene på turneringens offentlige side Notater. Et notat de ikke har lest, er merket med en stjerne, og det samme er avsnittet Notater på hver side i turneringen, til de åpner det. Et notat du redigerer, merkes på nytt for alle som hadde lest det. Se [Notater](../tournament-managers/standard-tournament/notes.md).

- **Det som før var en turnerings notater, er nå dens Undertittel.** Det du skrev der, er beholdt som turneringens undertittel, og vises fortsatt under turneringens navn på alle offentlige sider. Den skrives i Markdown og kan være opptil 2000 tegn. Den er for det leserne bør vite uansett hvilken side de er på. Bruk et notat for nyheter som endrer seg underveis i turneringen.

### Hva publikum ser

- **En blokk viser hvor hver spiller er plassert**, i en siste kolonne med overskriften #, med en linje under som sier hvordan spillere med like mange vunne kamper ble skilt fra hverandre.

- **Interstate Shield rangeres etter nettokamper.** Lagene rangeres etter tester, kampene de vant minus kampene de tapte.
