# Tävlingar

Fliken **Tävlingar** på en turnerings sida är där dess tävlingar läggs till, ordnas och läggs undan. En tävling är ett block, en utslagning eller en schweizer. Var och en har en egen sida, där dess spelare sätts in och dess resultat skrivs in.

![Fliken Tävlingar, med tävlingar av varje slag och en arkiverad](images/competitions-tab.png)

## Lägga till en tävling {#adding-a-competition}

Tryck på **Lägg till tävling**, ovanför listan. En dialogruta öppnas över sidan och frågar efter tävlingens namn, dess slag och den form slaget har.

**Namn** är det spelarna letar efter på turneringens sida för att hitta sina partier. Det är mellan 1 och 254 tecken, och en ensam bokstav räcker, eftersom ett block ofta kallas med en. Två tävlingar i en turnering kan inte ha samma namn.

**Slag** är ett block, en utslagning eller en schweizer. Dialogrutan börjar på block, vilket de flesta tävlingar är.

### Ett block

Ett block frågar vad varje match spelas **Bäst av**, i hur många **Ronder** det spelas och hur spelare med lika andel vunna matcher skiljs åt, genom dess **Särskiljning**.

**Bäst av** börjar på 1. Bäst av 3 vinns av den som vinner två partier. Det får vara ett jämnt tal, eftersom en spelare i ett block rangordnas efter de partier spelaren vinner, och en match på två partier som delas ett vardera är ett resultat som vilket annat.

**Ronder** är hur många gånger varje par av spelare i blocket möts, med en match i varje rond. Det börjar på **Enkel serie**, som nästan alltid är vad ett block vill ha: varje spelare möter varje annan en gång. Välj **Dubbel serie** eller **Trippel serie** bara för ett block där de möts igen, två eller tre gånger totalt.

**Särskiljning** är hur spelare som har vunnit lika stor andel av sina matcher skiljs åt. Det finns tre sätt, och block i en och samma turnering kan använda olika, eftersom regler skiljer sig åt. **Nettopartier, sedan nettobågar, sedan vem som slog vem** är hur block alltid har rangordnats och det som ett nytt block börjar med: spelare som är lika på vunna matcher skiljs åt av sina nettopartier, de som fortfarande är lika av sina nettobågar, och de som fortfarande är lika av vem som slog vem bland dem. Där varje match är ett enda parti utelämnas nettopartier. I en tävling där **Advantage Golfcroquet** är förbockat lyder det här valet **Nettopartier, sedan netto-SF%, sedan vem som slog vem**, eftersom netto-SF%, de procentenheter en spelare har fått minus dem som gjorts mot spelaren, tar nettobågarnas plats. **Vem som slog vem** tittar bara på de matcher som de lika spelarna spelade mot varandra. **Annat** är för regler som webbplatsen inte känner till, och skiljer ingen åt. Spelare som inte kan skiljas åt delar en placering, som visas som =2, och sidan säger under tabellen hur spelare som är lika skiljs åt.

![Dialogrutan Lägg till tävling för ett block](images/add-competition-block.png)

### En schweizer

En schweizer frågar bara vad varje match spelas **Bäst av**, vilket börjar på 1, precis som för ett block. Bäst av 3 vinns av den som vinner två partier. Det får vara ett jämnt tal, eftersom en spelare i en schweizer rangordnas efter de partier spelaren vinner, och en match på två partier som delas ett vardera är ett resultat som vilket annat.

![Dialogrutan Lägg till tävling för en schweizer](images/add-competition-swiss.png)

### En utslagning

En utslagning frågar hur många **Platser** dess lottning har, och vad varje rond spelas bäst av. Platserna erbjuds som 2, 4, 8, 16, 32, 64 och 128, eftersom inget annat antal kan halveras rond för rond ned till en final, och dialogrutan börjar på 8. Platser som blir över när spelarna har satts in fylls med byes, som läggs till där spelarna läggs till.

En lottning har så många ronder som det tar att halvera dess platser ned till en, så en lottning med 8 platser har tre ronder. Dialogrutan frågar vad var och en spelas bäst av, samlat under **Bäst av per rond**, i den ordning de spelas. De tre sista är namngivna som man talar om en lottnings ronder, **Kvartsfinaler**, **Semifinaler** och **Final**, och de före dem efter nummer, Rond 1 först. Att välja fler platser lägger till ronder i början av lottningen, och att välja färre tar bort dem från början, så det som skrevs för finalen är fortfarande finalens. Varje rond spelas bäst av ett udda antal partier, eftersom en match i en utslagning måste ha en vinnare.

![Dialogrutan Lägg till tävling för en utslagning med 4 platser](images/add-competition-knockout.png)

### En förlorarutslagning {#losers-knockout}

En utslagning kan skicka dem som förlorar en omgång vidare till en egen utslagning, en förlorarutslagning. Tryck på **Lägg till förlorarutslagning** under **Bäst av per rond** i en utslagning. En dialogruta frågar efter **Förlorare från**, omgången vars förlorare spelar vidare, bland alla omgångar utom finalen, och efter **Förlorarutslagningens namn**. Tryck på **Lägg till** för att lägga den i listan under knappen, där **Ta bort** tar bort den igen. Den läggs till tillsammans med utslagningen när den läggs till, och om någon av dem nekas läggs ingen till.

En förlorarutslagning har en plats för varje match i den omgången, och varje omgång i den är bäst av 1, vilket **Redigera** kan ändra. Dess spelare läggs in när matcherna i den omgången avgörs, i den ordning de lottades, så fliken **Spelare** visar dem bara. Om ett parti rättas eller läggs åt sidan flyttas eller tas förloraren bort igen, om inte hen redan har spelat vidare.

En utslagnings sida har en tredje flik, **Förlorare**, efter Spelare och Resultat, som listar de utslagningar som tar dess förlorare, var och en med en länk till sin sida. **Lägg till förlorarutslagning** finns också där och frågar efter samma två saker; här läggs en förlorarutslagning till direkt. Bara en utslagning har fliken, och en resultatförare erbjuds den inte.

På en utslagning som redan lagts till visar **Redigera** samma knapp, och förlorarutslagningen läggs till direkt, som från fliken Förlorare. En utslagning vars förlorare tas av en annan som används kan inte arkiveras eller få sina platser ändrade: arkivera förlorarutslagningen först.

### Hur den spelas och räknas

Under sin form frågar varje slag hur tävlingen spelas och räknas.

**Advantage Golfcroquet.** Frågas bara i golfcroquet, där webbplatsen erbjuder det. Bocka för det här för en tävling där varje spelare spelar till ett eget mål, så att varje resultat skrivs in som bågar och ett mål och räknas som en procentsats: se [Skriva in ett resultat i en Advantage-tävling](scores.md#entering-an-advantage-score). En Advantage-tävling spelas inte också med handikapp och räknas inte med i världsrankingen, så när du bockar för det här försvinner de två frågorna, och när du bockar för **Spelas med handikapp** försvinner den här. När ett parti har sparats i tävlingen, arkiverade och utdragna medräknade, kan den inte längre ändras till eller från Advantage.

**Spelas med handikapp.** Bocka för det här för en tävling som spelas med handikapp.

**Tillåter oavgjorda resultat.** Bocka för det här där ett parti kan sluta utan att någon av spelarna vinner. De flesta tävlingar tillåter det inte. Där det är förbockat sparas ett resultat med lika poäng och utan markering som oavgjort; där det inte är det måste ett parti med lika poäng säga vem som vann genom en markering efter vinnarens resultat, till exempel "6w". En matchs vinnare i en utslagning står alltid fast, så ett oavgjort parti avgör ingen.

**Räknas med i världsrankingen.** Frågas bara där det kan räknas: en tävling i association croquet eller golfcroquet som varken spelas som Advantage eller med handikapp och som inte tillåter oavgjorda resultat. Det är förbockat från början, så bocka av det för en tävling som inte ska räknas.

**Högsta antal bågar.** Det största antal bågar som ett parti i tävlingen spelas till, ett heltal på minst 1. Det börjar på det vanliga för sporten, 26, eller 13 i golfcroquet, så ändra det för en tävling som spelas kortare, till exempel ett block med partier på 14 bågar. Töm det för en tävling vars partier inte spelas till ett antal bågar. En tävling som spelas till ett annat antal än det vanliga säger det på sin offentliga sida, som "Spelas till 14 bågar". En Advantage-tävling säger det inte, eftersom varje spelare har ett eget mål.

### Lägga till flera på en gång

Tryck på **Lägg till**. Tävlingen läggs till, dialogrutan säger det, och namnet töms för nästa, med slaget och dess form kvar som de var: tävlingar som läggs till tillsammans är för det mesta lika, så "Block B" efter "Block A" är bara dess namn. Tryck på **Avbryt** för att stänga dialogrutan när alla är inlagda.

## Ändra en tävling {#changing-a-competition}

**Redigera** öppnar samma dialogruta på tävlingen, med rubriken Redigera tävling, med dess namn, dess form och hur den spelas och räknas som de är. Dess slag frågas också efter, med dess eget förvalt: ett block, en utslagning eller en schweizer kan göras till vilken som helst av de andra genom att du väljer den och anger den nya formen, som när den läggs till, tills ett parti sparas i den, arkiverade och utdragna medräknade. Därefter avvisas ändringen. En förlorarutslagning tar sina spelare och platser från en annan utslagning, så dess slag frågas inte efter, och en utslagning vars förlorare en annan tar behåller sitt slag, även när förlorarutslagningen har arkiverats, eftersom den kan återställas. Tryck på **Spara** för att spara ändringen och stänga dialogrutan.

En utslagning som har ett parti har spelare placerade i sin lottning, och en ändring av dess platser skulle flytta dem, så den godtas inte när ett parti har skrivits in. Vad varje rond spelas bäst av kan fortfarande ändras.

## Ordning

Tävlingarna listas i turneringens ordning, som är den ordning de visas i på de offentliga sidorna och i det mörkgröna fältet. **Upp** och **Ner** flyttar en tävling ett steg. För att flytta en tävling flera steg på en gång drar du den i handtaget först på raden, ⠿, med musen eller fingret, och släpper där den ska stå. Att släppa där den började, eller trycka på Escape, flyttar ingenting. En arkiverad tävling kan inte dras, och en tävling som släpps bland de arkiverade hamnar sist av dem som används.

## Gå till en tävling

En tävlings namn, eller **Visa**, öppnar dess sida, där dess spelare sätts in och dess resultat skrivs in. Det mörkgröna fältet under sidhuvudet leder också dit, från vilken sida som helst i turneringen.

## Arkivera en tävling

**Arkivera** lägger undan en tävling, vare sig den har partier eller inte; de behålls med den och kommer tillbaka när den återställs. En arkiverad tävling listas under **Arkiverade tävlingar**, överstruken, erbjuder bara **Återställ** och finns inte på de offentliga sidorna. Att arkivera frågar inte först, eftersom att återställa ångrar det.

Nästa: [Sätta in spelare i en tävling](entering-players-in-a-competition.md).
