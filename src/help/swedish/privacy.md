# Integritet

Vad den här webbplatsen sparar om dig, vad det används till, vem som kan se det och hur du kan få det borttaget. Sidan har tre delar: för alla som har ett konto, för alla vars namn finns i en turnering som spelare och för alla som läser webbplatsen. Om du har ett konto och dessutom spelar gäller de två första båda för dig, och var och en begärs för sig.

## Om du har ett konto

### Vad som sparas

- **Din e-postadress och ditt namn.** Båda sparas krypterade i uppgifterna om ditt konto, med en nyckel som skapats för ditt konto. Webbplatsen kan dekryptera dem, och gör det för att skicka e-post till dig och för att visa din e-postadress för de få personer som nämns nedan. Din e-postadress sparas också i en andra form, som låter webbplatsen hitta ditt konto när du loggar in och som inte kan göras om till adressen. Ditt namn sparas också som du skrev det, så att sidorna som visar det kan göra det.
- **Ditt lösenord**, om du har ett, som en hash som inte kan göras om till lösenordet. Webbplatsen sparar aldrig själva lösenordet och kan inte tala om vad det var. När du väljer ett lösenord frågar webbplatsen Have I Been Pwned om det är ett som har stulits tidigare. Den skickar de fem första tecknen i en hash av lösenordet, och aldrig lösenordet eller vem du är.
- **Vad du loggar in med**, om du loggar in med Google: identifieraren som Google ger webbplatsen för dig, och namnet och e-postadressen som de delar. Inget annat av deras sparas.
- **Vad du skriver in**: turneringarna du skapar, spelarna och resultaten du anger, anteckningarna och kommentarerna du skriver, och vilket konto som skrev in vad.
- **När du loggade in**, och vilka enheter du är inloggad på, så att du förblir inloggad och kan loggas ut från dem alla. En enhet som inte har använts på 90 dagar loggas ut.
- **Dina API-nycklar**, om du skapar några, som hashar, med etiketterna du gav dem, som är krypterade.
- **Misslyckade försök att logga in**, med e-postadressen som skrevs, internetadressen försöket kom från och när det gjordes; och varje begäran om ett nytt lösenord, med internetadressen och tidpunkten. De sparas så att gissning av lösenord eller översvämning av en inkorg kan bromsas, och för inget annat.

### Vem som kan se det

**Ditt namn** ses av de andra arrangörerna av en turnering som du arrangerar eller rapporterar resultat för, av de rankingansvariga för dess sport och av webbplatsens administratörer. Om du skriver en kommentar visas ditt namn på den, för alla.

**Din e-postadress** sparas krypterad, men den kan dekrypteras för webbplatsens administratörer och för de rankingansvariga. Om du arrangerar en turnering kan de se din e-postadress så att de kan skriva till dig om den, en rankingansvarig bara för turneringar i sin egen sport. Den visas inte för andra arrangörer, för dem som rapporterar resultat eller för allmänheten.

**Det du skriver in** är offentligt där webbplatsen visar det för allmänheten. Ditt namn visas inte bredvid turneringarna, resultaten och anteckningarna du skriver in.

### E-post

Webbplatsen skickar e-post till dig för att bekräfta en e-postadress, för att ange ett lösenord eller berätta att det har ändrats, för att berätta att ett konto har flyttat till en ny e-postadress och för att glömma ett konto. En administratör kan också skriva till dig via webbplatsen om en turnering du har skapat. Webbplatsen skickar inget annat till dig. E-posten går via tjänsten som webbplatsen använder för att skicka e-post, som får din e-postadress för att kunna göra det.

### Få ditt konto glömt

Du kan få ditt konto glömt när som helst, från din profil, när du är inloggad. Stegen finns i [policyn för radering av data](data-deletion-policy.md).

Ditt namn, din e-postadress, eventuellt Google- eller Facebook-konto som är länkat till kontot och etiketterna på dina API-nycklar ersätts för alltid i uppgifterna om ditt konto. Ditt namn blir "Forgotten Account" och ett nummer, och din e-postadress blir en på example.com som inte tillhör någon. Ingen kan återskapa dem, inte heller du. Det kan inte ångras, och därför frågas det två gånger. Din e-postadress kan sedan registreras igen som ett nytt konto.

Det här finns kvar:

- **Turneringarna, resultaten och anteckningarna du skrev in**, eftersom de är protokollet över partierna. Inget i dem säger att det var du.
- **Kommentarerna du skrev** sparas, men visas inte längre för någon.
- **Misslyckade försök att logga in** med din e-postadress, som sparas skilt från ditt konto.
- **Uppgiften om ett konto som fördes över från de gamla webbplatserna**, om ditt var ett sådant. Den säger vilket konto varje e-postadress blev.
- **En kopia av webbplatsen som gjordes innan**, till exempel en säkerhetskopia, så länge kopian sparas.

Att ditt konto glöms tar inte bort ditt namn från turneringar du har spelat i. Det är nästa del.

## Om du har spelat i en turnering

Du behöver inget konto för att ditt namn ska finnas här. Det är arrangörerna av en turnering som lägger in dess spelare, så det som sparas om dig har skrivits in av dem och inte av dig.

### Vad som sparas

- **Ditt namn**, som arrangörerna skrev det.
- **Vad du representerar**, till exempel en klubb, en region eller ett land, och **din flagga**, om de angavs.
- **Ditt handicap**, om det angavs.
- **Namnet världsrankingen känner dig under**, och vilken spelare i rankingen du är, där det är känt.
- **Dina partier**: vem du spelade mot, resultaten, när de skrevs in, och tävlingarna och lagen du var med i.
- **Vad som skrevs om dig** i en turnerings anteckningar och kommentarer.

Webbplatsen frågar inte efter en spelares e-postadress, födelsedatum, telefonnummer eller postadress.

Webbplatsen sparar också en kopia av världsrankingens egna listor över spelare, med deras namn och länder, så att arrangörer kan stava ett namn som rankingen gör.

### Vad det används till

För att publicera en turnerings spelare, partier och resultat, och för att lämna de resultat som räknas till världsrankingen.

### Vem som kan se det

Alla. Turneringar är offentliga, och det behövs inget konto för att läsa dem. Ditt namn finns på sidorna för varje turnering du har spelat i, i webbplatsens sökning och på en egen sida som listar dina turneringar. Sökmotorer kan hitta de sidorna.

Det går också längre än till den här webbplatsen:

- **Världsrankingen.** Resultaten från en tävling som räknas med i den lämnas till de rankingansvariga, med ditt namn.
- **Appar.** Webbplatsen har ett [gränssnitt för appar](api/index.md), som ger vem som helst det som de offentliga sidorna visar.
- **En offentlig kopia.** Turneringar kopieras som filer till [ett offentligt arkiv](https://github.com/CroquetScores/data.croquetscores.com), som vem som helst får läsa, kopiera och använda.

### Få något rättat

Om ditt namn, det du representerar, din flagga, ditt handicap eller ett resultat är fel, fråga en arrangör av turneringen, som kan rätta det. Om du inte vet vem det är, be webbplatsen tala om vilka turneringens arrangörer är. För att uppgifterna ska förbli tillförlitliga rättar webbplatsens administratörer aldrig resultat, namn eller vad någon representerar.

### Få ditt namn borttaget

Skriv till de som driver webbplatsen, på adressen längst ner på den här sidan, och be om att ditt namn tas bort. Ange namnet du spelade under, eventuella andra namn du har spelat under och några av turneringarna du spelade i, så att rätt spelare hittas. Två personer kan ha samma namn, och webbplatsen kan inte skilja dem åt.

Det måste vara du som ber om det, eller någon du har bett göra det åt dig. Det kan inte ångras, så du kan få en fråga för att det ska vara säkert.

Ditt namn ersätts då för alltid av "Anonymised Player" och ett långt nummer:

- i varje turnering du har spelat i. I ett dubbelpar ersätts bara ditt namn, och din partner behåller sitt;
- i anteckningarna och kommentarerna till de turneringarna, och till andra som nämner dig, där ditt namn är fullständigt utskrivet.

Det här finns kvar:

- **Dina partier och deras resultat**, under det anonyma namnet, eftersom de är dina motståndares resultat också. Det du representerade, ditt handicap och din flagga finns kvar med dem.
- **Ett omnämnande av dig som inte är ditt fullständiga namn**, till exempel ett förnamn eller ett smeknamn i en kommentar. Tala om för de som driver webbplatsen var det finns, så kan de titta på det.
- **Din begäran.** En kopia av e-postmeddelandet som bad om det sparas, med när det gjordes och vem som gjorde det. Ditt namn tas bort ur e-postmeddelandet som bad om det. Bara webbplatsens administratörer kan se den.
- **Den offentliga kopians historik.** Dess filer ersätts med filer utan ditt namn, men arkivet behåller sina tidigare versioner, och vem som helst kan ha tagit en kopia.
- **Världsrankingen.** Den är inte den här webbplatsens, och det är inte heller listan över spelare som kopierats från den. Fråga [World Croquet Federation](https://worldcroquet.org/wcf-world-rankings/) om dem.
- **En kopia av webbplatsen som gjordes innan**, till exempel en säkerhetskopia, så länge kopian sparas. En sökmotor kan också visa en gammal sida ett tag.

Inget hindrar en arrangör från att lägga in ditt namn i en senare turnering. Om du inte vill ha det där, säg det till dem när du anmäler dig.

## Om du läser webbplatsen

### Loggen

Webbplatsen skriver ner varje begäran den får: sidan som efterfrågades, när, och internetadressen den kom från. Loggen används för att ta reda på vad som gick fel och för att hålla webbplatsen igång, och sparas i högst 90 dagar. Varje dag sammanfattas varningarna och felen i den för administratören av Claude, en AI-tjänst som drivs av Anthropic. Eventuella e-postadresser i dem tas bort först.

### Räkning av lästa sidor

De offentliga sidorna använder Cloudflares webbanalys, som räknar hur ofta sidor läses. Din webbläsare hämtar den från Cloudflare, som därför ser vilken sida du är på och vilken internetadress du kom från. En webbläsare med skript avstängda gör inte det.

### Kakor

Webbplatsen sätter en kaka för att hålla dig inloggad, och andra för att komma ihåg vad du valde: temat, språket, hur du sorterade listor, landet, regionen och sporten du filtrerade på, turneringarna du nyligen öppnade, så att startsidan kan lista dem, vyn av en tävling, vilka anteckningar och kommentarer du har läst och vad du har sagt om aviseringar om nyheter. När du loggar in med Google sparar den ytterligare en, tills du är tillbaka. De behövs för att webbplatsen ska göra det du bad om och används inte för att följa dig. Vid registrering och när någon ber om en väg in används Google reCAPTCHA för att skilja människor från program, vilket Google driver under egna villkor.

### Reklam

Webbplatsen har ingen reklam, och om den någon gång får det kommer den inte att dela något om dig med annonsörer.

## Fråga

Allt som inte sägs här, eller varje tvivel om vad som sparas om dig, är en fråga för de som driver webbplatsen.
