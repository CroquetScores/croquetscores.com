# Personvern

Hva dette nettstedet lagrer om deg, hva det brukes til, hvem som kan se det, og hvordan du får det fjernet. Siden er i tre deler: for alle som har en konto, for alle som står med navn i en turnering som spiller, og for alle som leser nettstedet. Hvis du har en konto og også spiller, gjelder de to første begge for deg, og hver av dem må du be om for seg.

## Hvis du har en konto

### Hva som lagres

- **E-postadressen og navnet ditt.** Begge lagres kryptert i opptegnelsen over kontoen din, med en nøkkel laget for kontoen din. Nettstedet kan dekryptere dem, og gjør det for å sende deg e-post og for å vise e-postadressen din til de få som er nevnt nedenfor. E-postadressen din lagres også i en annen form, som lar nettstedet finne kontoen din når du logger inn, og som ikke kan gjøres om til adressen igjen. Navnet ditt lagres også slik du skrev det, slik at sidene som viser det, kan gjøre det.
- **Passordet ditt**, hvis du har et, som en hash som ikke kan gjøres om til det igjen. Nettstedet lagrer aldri selve passordet og kan ikke fortelle deg hva det var. Når du velger et passord, spør nettstedet Have I Been Pwned om det er et som er blitt stjålet før. Det sender de fem første tegnene i en hash av passordet, og aldri passordet eller hvem du er.
- **Hvem du logger inn med**, hvis du logger inn med Google: identifikatoren de gir nettstedet for deg, og navnet og e-postadressen de deler. Ingenting annet fra dem lagres.
- **Det du skriver inn**: turneringene du oppretter, spillerne og resultatene du legger inn, notatene og kommentarene du skriver, og hvilken konto som la inn hva.
- **Når du logget inn**, og enhetene du er innlogget på, slik at du forblir innlogget og kan logges ut av alle sammen. En enhet som ikke er brukt på 90 dager, logges ut.
- **API-nøklene dine**, hvis du lager noen, som hasher, med navnelappene du ga dem, som er kryptert.
- **Mislykkede innloggingsforsøk**, med e-postadressen som ble skrevet, internettadressen forsøket kom fra, og når det ble gjort; og hver forespørsel om å lage et nytt passord, med internettadressen og når. De lagres slik at gjetting av et passord eller oversvømming av en innboks kan bremses, og ikke til noe annet.

### Hvem som kan se det

**Navnet ditt** ses av de andre lederne av en turnering du leder eller fører resultater for, av de verdensrangeringsansvarlige for idretten, og av nettstedets administratorer. Hvis du skriver en kommentar, vises navnet ditt på den, for alle.

**E-postadressen din** lagres kryptert, men den kan dekrypteres for nettstedets administratorer og for verdensrangeringsansvarlige. Hvis du leder en turnering, kan de se e-postadressen din slik at de kan skrive til deg om den, en verdensrangeringsansvarlig bare for turneringer i sin egen idrett. Den vises ikke til andre ledere, til resultatførere eller til publikum.

**Det du skriver inn** er offentlig der nettstedet viser det for publikum. Navnet ditt vises ikke ved siden av turneringene, resultatene og notatene du legger inn.

### E-post

Nettstedet sender deg e-post for å bekrefte en e-postadresse, for å lage et passord eller si at det ble endret, for å si at en konto er flyttet til en ny e-postadresse, og for å glemme en konto. En administrator kan også skrive til deg gjennom nettstedet om en turnering du opprettet. Nettstedet sender deg ingenting annet. E-postene går gjennom tjenesten nettstedet bruker for å sende post, som får e-postadressen din for å kunne gjøre det.

### Å få kontoen din glemt

Du kan få kontoen din glemt når som helst, fra profilen din, når du er logget inn. [Retningslinjene for sletting av data](data-deletion-policy.md) viser trinnene.

Navnet ditt, e-postadressen din, enhver Google- eller Facebook-konto knyttet til den og navnelappene på API-nøklene dine erstattes, for godt, i opptegnelsen over kontoen din. Navnet ditt blir «Forgotten Account» og et tall, og e-postadressen din blir en på example.com som ikke tilhører noen. Ingen kan gjenopprette dem, heller ikke du. Det kan ikke angres, og derfor spørres det to ganger. E-postadressen din kan da registreres på nytt som en ny konto.

Dette blir stående:

- **Turneringene, resultatene og notatene du la inn**, siden de er opptegnelsen over partiene. Ingenting i dem sier at det var deg.
- **Kommentarene du skrev** beholdes, men vises ikke lenger til noen.
- **Mislykkede innloggingsforsøk** med e-postadressen din, som lagres atskilt fra kontoen din.
- **Opptegnelsen over en konto som ble overført fra de gamle nettstedene**, hvis din ble det. Den sier hvilken konto hver e-postadresse ble til.
- **En kopi av nettstedet laget før**, som en sikkerhetskopi, så lenge kopien beholdes.

Å glemme kontoen din fjerner ikke navnet ditt fra turneringer du har spilt i. Det handler neste del om.

## Hvis du har spilt i en turnering

Du trenger ikke en konto for at navnet ditt skal stå her. Det er lederne av en turnering som legger inn spillerne, så det som lagres om deg, ble lagt inn av dem og ikke av deg.

### Hva som lagres

- **Navnet ditt**, slik lederne skrev det.
- **Hva du representerer**, som en klubb, en region eller et land, og **flagget ditt**, hvis de ble lagt inn.
- **Handicapet ditt**, hvis det ble lagt inn.
- **Navnet verdensrangeringene kjenner deg under**, og hvilken spiller i rangeringene du er, der det er kjent.
- **Partiene dine**: hvem du spilte mot, resultatene, når de ble lagt inn, og konkurransene og lagene du var med i.
- **Det som ble skrevet om deg** i en turnerings notater og kommentarer.

Nettstedet ber ikke om en spillers e-postadresse, fødselsdato, telefonnummer eller postadresse.

Nettstedet lagrer også en kopi av verdensrangeringenes egne lister over spillere, med navn og land, slik at ledere kan stave et navn slik rangeringene gjør.

### Hva det brukes til

Å publisere en turnerings spillere, partier og resultater, og å gi resultatene som teller, til verdensrangeringene.

### Hvem som kan se det

Alle. Turneringer er offentlige, og ingen trenger konto for å lese dem. Navnet ditt står på sidene til hver turnering du har spilt i, i nettstedets søk, og på en egen side som viser turneringene dine. Søkemotorer kan finne disse sidene.

Det går også lenger enn til dette nettstedet:

- **Verdensrangeringene.** Resultatene fra en konkurranse som teller med i dem, gis til de verdensrangeringsansvarlige, med navnet ditt.
- **Apper.** Nettstedet har et [grensesnitt for apper](api/index.md), som gir hvem som helst det de offentlige sidene viser.
- **En offentlig kopi.** Turneringer kopieres som filer til [et offentlig arkiv](https://github.com/CroquetScores/data.croquetscores.com), som hvem som helst kan lese, kopiere og bruke.

### Å få noe rettet

Hvis navnet ditt, det du representerer, flagget ditt, handicapet ditt eller et resultat er feil, spør en leder av turneringen, som kan rette det. Hvis du ikke vet hvem det er, be nettstedet fortelle deg hvem som leder turneringen. Av hensyn til dataenes integritet retter nettstedets administratorer aldri resultater, navn eller det en spiller representerer.

### Å få navnet ditt fjernet

Skriv til dem som driver nettstedet, på adressen nederst på denne siden, og be om å få navnet ditt fjernet. Oppgi navnet du spilte under, andre navn du har spilt under, og noen av turneringene du spilte i, slik at den riktige spilleren blir funnet. To personer kan ha samme navn, og nettstedet kan ikke skille dem fra hverandre.

Det må være du som ber om det, eller noen du har bedt om å gjøre det for deg. Det kan ikke angres, så du kan bli spurt om noe for å være sikker på det.

Navnet ditt erstattes da, for godt, av «Anonymised Player» og et langt tall:

- i hver turnering du spilte i. I et doublepar erstattes bare navnet ditt, og partneren din beholder sitt;
- i notatene og kommentarene til disse turneringene, og til andre som nevner deg, der navnet ditt er skrevet fullt ut.

Dette blir stående:

- **Partiene dine og resultatene av dem**, under det anonyme navnet, siden de også er motstandernes resultater. Det du representerte, handicapet ditt og flagget ditt blir stående sammen med dem.
- **En omtale av deg som ikke er det fulle navnet ditt**, som et fornavn eller et kallenavn i en kommentar. Fortell dem som driver nettstedet hvor den er, så kan de se på det.
- **Forespørselen din.** En kopi av e-posten som ba om det, beholdes, med når det ble gjort og hvem som gjorde det. Navnet ditt utelates fra e-posten med forespørselen. Bare nettstedets administratorer kan se den.
- **Historikken til den offentlige kopien.** Filene i den erstattes med filer uten navnet ditt, men arkivet beholder de tidligere versjonene, og hvem som helst kan ha tatt en kopi.
- **Verdensrangeringene.** De tilhører ikke dette nettstedet, og det gjør heller ikke listen over spillere som er kopiert fra dem. Spør [World Croquet Federation](https://worldcroquet.org/wcf-world-rankings/) om dem.
- **En kopi av nettstedet laget før**, som en sikkerhetskopi, så lenge kopien beholdes. En søkemotor kan også vise en gammel side en stund.

Ingenting hindrer en leder i å legge inn navnet ditt i en senere turnering. Hvis du ikke vil ha det der, si fra når du melder deg på.

## Hvis du leser nettstedet

### Loggen

Nettstedet skriver ned hver forespørsel det får: siden det ble spurt etter, når, og internettadressen den kom fra. Loggen brukes til å finne ut hva som gikk galt og til å holde nettstedet i gang, og beholdes i høyst 90 dager. Hver dag oppsummeres advarslene og feilene i den for administratoren av Claude, en KI-tjeneste som drives av Anthropic. Eventuelle e-postadresser i dem tas ut først.

### Telling av sidene som leses

De offentlige sidene bruker Cloudflares nettanalyse, som teller hvor ofte sider leses. Nettleseren din henter den fra Cloudflare, som derfor ser siden du er på, og internettadressen du kom fra. En nettleser med skript slått av gjør ikke det.

### Informasjonskapsler

Nettstedet setter en informasjonskapsel for å holde deg innlogget, og andre for å huske hva du valgte: temaet, språket, hvordan du sorterte lister, landet, regionen og idretten du filtrerte på, turneringene du nylig åpnet, slik at hjemmesiden kan vise dem, visningen av en konkurranse, hvilke notater og kommentarer du har lest, og hva du har sagt om varsler om hva som er nytt. Mens du logger inn med Google, har det en til, til du er tilbake. De trengs for at nettstedet skal gjøre det du ba om, og brukes ikke til å følge deg. Registrering og å be om en vei inn igjen bruker Google reCAPTCHA for å skille mennesker fra programmer, som Google driver på sine egne vilkår.

### Reklame

Nettstedet har ingen reklame, og hvis det noen gang får det, vil det ikke dele noe om deg med annonsører.

## Spørsmål

Alt som ikke er sagt her, eller tvil om hva som lagres om deg, er opp til dem som driver nettstedet.
