# Co je nového

## Vydáno 2027-01-02

- **Hledání hráče je rychlejší.** Hledání jediného písmene mohlo trvat dvě sekundy, protože se četl každý turnaj všech, koho mohlo najít. Jména jsou nyní uložena připravená k hledání. Rychleji se otevírá i vlastní stránka hráče s turnaji, ve kterých hrál. Najde se totéž co dosud.

## Vydáno 2026-12-31

- **Tlačítko stisknuté dvakrát udělá věc jednou.** Dvojklik ve formuláři ho mohl odeslat dvakrát, takže vznikly dva klíče API a ukázal se jen druhý, nebo se autor nedostal ke komentáři, který právě založil. Druhé stisknutí se nyní přejde. Stisknutí něčeho jiného, třeba jiného motivu, funguje hned jako dosud.

- **Žádost o cestu zpět do účtu potřebuje zapnuté skriptování.** Stránka nyní používá Google reCAPTCHA, aby poznala člověka od programu, stejně jako registrace, takže ji nelze zneužít k rozesílání e-mailů cizím lidem. Pokud je skriptování vypnuté, dozvíte se to dřív, než cokoli vyplníte. Nastavení nového hesla z odkazu, který vám přijde e-mailem, ho nepotřebuje. Více říká stránka [Skriptování a cookies](readers/scripting-and-cookies.md).

- **Domovská stránka se otevírá rychleji.** Hledání nedávných výsledků mohlo trvat déle než sekundu, protože se kvůli nim četla každá hra, která kdy byla uložena. Nyní se čtou jen hry za poslední týden.

- **Nápověda říká, jak mít turnaj po ruce díky záložce,** [v Chromu na Androidu](readers/home-screen.md#a-bookmark-on-android) a [v Safari na iPhonu nebo iPadu](readers/home-screen.md#a-bookmark-on-an-iphone), protože ikona webu na ploše se vždy otevře na domovské stránce.

### Pro vývojáře aplikací

- **Co čtou organizátoři turnaje, může číst i aplikace:** [poznámky organizátora, zapisovatele, týmy a hráče každého týmu](api/get-endpoints.md#managers-only). Odpovídá se klíči organizátora nebo přihlášenému organizátorovi a nikomu jinému.

- **Aplikace se může zeptat na [vlastní turnaje volajícího](api/get-endpoints.md#callers-own),** tedy na ty, které v daném roce organizuje nebo zapisuje, a na roky, ve kterých nějaký má. Může se také zeptat na názvy turnajů a soutěží webu, aby je nabízela při psaní.

- **Opravit lze více věcí.** [Koncové body pro POST](api/post-endpoints.md) nyní upraví a smažou poznámku organizátora, opraví hráče, tým, hráče týmu a test, změní soutěž nebo její druh a řeknou, co si hráč přenáší.

- **Blok uvádí, na kolik kol se hraje,** jako `rounds`: kolikrát se utkají každí dva jeho hráči.

- **Aplikace se může zeptat, [zda se nabízí Advantage Golf Croquet](api/get-endpoints.md#advantage)** na webu, kterého se ptá, ještě než pošle soutěž, která by byla odmítnuta.

## Vydáno 2026-12-20

- **Letošní turnaje jsou z každé stránky na jedno klepnutí.** Odkaz **Turnaje** mezi odkazy za **Domů** vede na letošní turnaje. Na telefonu je také v připnuté liště, mezi domečkem a tlačítkem menu, takže turnaj, který je ještě daleko nebo dávno skončil, už není až dole na domovské stránce.

- **Poznámka nebo komentář, jejichž řádek začíná dvěma čísly tahů, se zobrazí.** Řádek jako „1. 1. Sam roquets Alex“ způsobil, že se celá poznámka nezobrazila. Nyní se zobrazí tak, jak byl napsán.

- **[Prohlášení o ochraně soukromí](privacy.md) mluví k hráčům stejně jako k držitelům účtů.** Má tři části: pro držitele účtů, pro každého, kdo hrál v turnaji, a pro každého čtenáře. Každá říká, co se uchovává, kdo to může vidět a jak to nechat opravit nebo odstranit. Hráč nyní může požádat o odstranění svého jména.

- **Bezpečnostní problém webu lze nahlásit soukromě.** Bezpečnostní soubor webu na adrese `/.well-known/security.txt` říká jak, tak jak to ti, kdo takové problémy nacházejí, očekávají.

### Pro vývojáře aplikací

- **Turnaj lze najít podle jeho adresy,** na `/api/v1/tournaments/at/{year}/{sport}/{slug}`, jedním požadavkem, místo procházení celého roku. Čtení turnaje také uvádí `usualMaximumHoops` a `countsTowardsWorldRankings` jeho sportu, ze kterých vychází formulář webu při zakládání nové soutěže.

- **Turnaj lze změnit** pomocí [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). Přijímá pole, která přijímá založení turnaje, a jen ta, která se mají změnit. Přejmenovaný turnaj si ponechá svou adresu.

- **Hry soutěže říkají, zda lze změnit jejich hráče,** jako `playersChangeable`, organizátorovi nebo zapisovateli, který je smí opravovat, takže aplikace předem ví, zda bude oprava jmenující jiné hráče odmítnuta.

- **Na [Co smí klíč](api/get-endpoints.md#permissions) se odpovídá i přihlášenému,** pokud není poslán žádný klíč, takže aplikace, která pracuje s vlastním přihlášením čtenáře, se může zeptat, zda smí zadávat výsledky.

- **Přihlášený, který neposílá klíč, se počítá podle svého účtu,** s limitem požadavku bez klíče, a ne podle své adresy, takže lidé přihlášení do jedné aplikace z jedné adresy mají každý svůj vlastní limit.

- **Adresa IPv6 se počítá podle své sítě,** tedy podle prvních 64 bitů, pro limit požadavku bez klíče. Adresa IPv4 se počítá celá, jako dosud.

- **Nové heslo vyřadí klíče API účtu.** Nastavení hesla z odkazu, který přijde při zapomenutém hesle, nebo jeho změna po přihlášení zruší každý klíč, který účet má. Stránka nebo e-mail, které následují, to sdělí, a klíče zůstanou v seznamu účtu, označené jako zrušené.

## Vydáno 2026-12-18

- **Název turnaje se posouvá pryč spolu se stránkou.** Je na pruhu pod zelenou lištou připnutou nahoře okna, spolu s podtitulem turnaje, a ne v liště, takže dlouhý název už nezabírá dva nebo tři řádky každé obrazovky. Lišta nese název webu, hledání, menu a váš účet a na každé stránce je jednou řádkou. Stránky hledání a hráčů mají své názvy na pruhu také.

- **Na telefonu je cesta domů vedle tlačítka menu.** Domeček, který vede na seznam turnajů, byl za tlačítkem. Je nyní také v připnuté liště, kde jsou odkazy za tlačítkem, takže zůstává na očích, jak se stránka posouvá.

- **Turnaj lze odebrat z části Vaše nedávné turnaje.** Každý řádek končí křížkem, který ten turnaj ze seznamu odebere a ponechá váš filtr a řazení, takže turnaj otevřený omylem nezůstává, dokud ho nevytlačí pět dalších.

- **Odkaz pod nadcházejícími turnaji vede na roky, ve kterých začínají.** Vždy vedl na letošní rok, takže pozdě v roce, kdy jsou nadcházející turnaje příštího roku, vedl na stránku, která je nevypisovala. Nyní je odkaz pro každý rok, ve kterém nadcházející turnaje začínají, ten dřívější první.

- **Hledání a turnaje hráče jsou na telefonu datovány jako ostatní seznamy.** Data, která přecházejí do jiného měsíce, se lámou před spojovníkem a rok jiný než letošní se píše pod data, takže jména mají víc místa.

- **Rozpis bloku ukazuje, co každý hráč převedl.** Kde kdokoli v bloku něco převádí, je mezi sloupci hráčů a součty skupina sloupců s nadpisem **Převedeno**, která drží, co se převádí do každého součtu, takže součet minus převedené je to, co se odehrálo. Převod odstoupivšího hráče je přeškrtnutý, stejně jako jeho hry.

- **Blok jednotlivých her ukazuje zápasy i výhry, kde se liší.** Jeho umístění počítají výhry v zápasech, včetně převedených, takže kde hráč převádí výhry v zápasech, které nejsou jeho výhrami ve hrách, rozpis ukazuje **Zápasy**, **Výhry** a **Rozdíl branek** a říká, proč je hráč umístěn tam, kde je.

- **Soutěž Advantage počítá převedený rozdíl SF%, ne branky.** Převedená branka není procentní bod, takže se už nepočítá do rozdílu SF% hráče v bloku Advantage nebo švýcarském systému. Místo ní lze převést rozdíl SF%, a rozpis bloku Advantage ho ukazuje pod **Rozdíl SF%**.

- **Regiony Španělska jsou jeho autonomní společenství,** kde dříve byly provincie, protože španělský kroket se organizuje podle společenství. Turnaj konaný v provincii je ve společenství té provincie.

### Pro vývojáře aplikací

- **Pořadí bloku říká, ve kterém řádku jeho tabulky každý hráč je,** jako `displayOrder`, přičemž první je 1, aby aplikace mohla hráče rozložit tak jako stránka bloku. Pořadí je stále seřazeno podle umístění.

- **Hráči turnaje jsou vypsáni v pořadí turnaje,** každý s `position`, tedy místem mezi hráči v užívání počítaným od 1. Dříve byli vypsáni podle jména.

- **Hráče a byes soutěže lze číst** na `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, v pořadí soutěže, každého s místem počítaným od 1. Hráč nebo bye lze zadat na místo a přesunout přímo na něj pomocí `move?place=n`, takže aplikace může dát byes tam, kde je má její rozpis vyřazovací soutěže. Hráče a soutěže turnaje lze přesunout na místo stejným způsobem.

- **Sport, který web nenabízí, je odmítnut jako neznámý.** Dotaz na croquetscores.com s `sport=gb` nebo na gateballscores.com s `sport=ac` dostal 500. Nyní dostane 400 a `Tournaments.SportUnknown`.

## Vydáno 2026-12-14

- **Web byl převeden z TypeScriptu do Rustu kvůli lepšímu výkonu.**

- **Správci webu můžete napsat z patičky.** Jméno v řádku s autorskými právy otevře nový e-mail tomu, kdo web provozuje, pro dotaz, který není chybou. **Nahlásit chybu** tam zůstává pro chyby.

- **Vaše nedávné turnaje jsou na domovské stránce nad filtrem.** Poznámka pod nadpisem říká, že filtr je nemění.

- **Od bez Do vypíše každý turnaj od toho dne dál.** Dříve se bral jako jediný den. Do dřívější než Od zastaví už formulář, který to řekne vedle Do, místo aby vás poslal na stránku, která ho odmítne.

- **Oblasti země se nabídnou hned, jak zemi zvolíte** ve filtru, bez stisknutí **Filtrovat**. Stránky let 2026 a 2027 při zvolené oblasti říkají, že turnaje přidané před listopadem 2026 ji nemusí mít.

- **Jméno hráče a to, co se o něm ví, zůstává vždy celé.** Hendikep, koho hráč zastupuje, ani jeho vlajka se nikdy nerozdělí na více řádků, a jméno také ne. Na telefonu jsou na řádku pod jménem; na čemkoli širším jsou vedle něj, kde je místo. Hráč, který odstoupil, má vše přeškrtnuté.

- **Vyřazovací soutěž na telefonu ukazuje šipky jen nad a pod mřížkou**, a už ne také v polovině jejích okrajů.

- **Kde z vyřazovacího zápasu odstoupili oba hráči, stránka posune dál toho, kdo odstoupil později,** stejně jako soutěž. Dříve posunula toho, kdo byl nalosován jako druhý.

- **Nápověda říká, jak najít jiný turnaj a kam se obrátit s dotazy ke světovému žebříčku.** Obojí je mezi oblíbenými otázkami na první stránce nápovědy. Dotazy na to, jak se žebříček počítá, patří Světové kroketové federaci.

### Pro vývojáře aplikací

- **Aplikace může číst hráče světového žebříčku Golf Croquet a jejich hry,** na `/api/v1/gc/world-ranking-players`, stejně jako hráče Association Croquet na `/api/v1/ac/world-ranking-players`.

## Vydáno 2026-11-25

- **Na telefonu má stránka víc místa.** Bílý panel, který stránku drží, sahá od jednoho okraje obrazovky k druhému a text i lišty nad ním a pod ním jsou od okraje odsazeny o 10 pixelů místo dřívějších 41. Formulář na zelené stránce si svůj okraj ponechává. Širší obrazovky zůstávají, jak byly.

- **Jméno v souhrnu vyřazovacího turnaje se už nikdy nezlomí uprostřed slova.** Zalamuje se jen u mezer. Kde je slovo širší než místo vedle skóre, souhrn se uvnitř stránky posouvá do strany, místo aby stránku roztahoval.

## Vydáno 2026-11-24

- **Souhrn bloku uvádí i rozdíl her.** Kde se zápasy bloku hrají na více než jednu hru, souhrn uvádí výhry, prohry, rozdíl her a rozdíl branek, protože rozdíl her rozhoduje při shodě dřív než branky. Blok jednotlivých her uvádí výhry, prohry a rozdíl branek jako dřív. Souhrn už neříká, jak se jeho hráči řadí.

- **Dlaždice soutěže v liště oddílů je tak široká jako její název.** Krátký název jako „Block A“ měl dlaždici stejně širokou jako dlouhý, takže liště došlo místo dřív, než bylo třeba.

- **Na telefonu zabírají data na úvodní stránce méně místa.** Sloupec s daty je tak široký jako data víkendu, například „19-21 Nov“, a jména mají zbytek. Data, která přecházejí z jednoho měsíce do druhého, se zalomí před spojovníkem, takže druhý řádek jím začíná. V části **Vaše nedávné turnaje** turnaj tohoto roku neuvádí rok a turnaj z jiného roku ho uvádí pod svými daty.

### Pro vývojáře aplikací

- **Aplikace může něco měnit klíčem, který byl vytvořen pro zápis.** Co mění vlastní stránky webu, mění stejné adresy na `/api/v0`: vytvoření turnaje, jeho soutěží, hráčů, týmů a her a to, kdo ho smí řídit a zapisovat. Klíč smí dělat to, co smí účet, pro který byl vytvořen, a klíč zapisovatele smí dělat to, co se dělá se skóre, a nic jiného. **Koncové body API pro POST** v nápovědě říkají, co každá adresa přijímá a čím odpovídá. Stále se ladí a některé budou odebrány.

- **Aplikace se může zeptat, čím může turnaj být.** Sporty, formáty a země s jejich regiony jsou na `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` a `/api/v0/countries`, v jazyce, o který aplikace požádá, takže to, s čím turnaj vytvoří, je to, co web nabízí.

- **Aplikace může číst hráče světového žebříčku a jejich hry.** Hráči Association Croquet, které světové žebříčky znají, jsou na `/api/v0/ac/world-ranking-players` a hry každého hráče, v pořadí, v jakém byly přidány, na adrese, kterou hráč uvádí. Jména se aktualizují podle žebříčků, když se seznam žádá od začátku, nejvýše jednou za hodinu.

- **Koncové body API jsou v nápovědě dvě stránky, jedna pro koncové body pro GET a jedna pro koncové body pro POST,** v každém jazyce.

### Správci světového žebříčku

- **Hráč žebříčků Association Croquet se vede podle čísla, které mu žebříčky dávají.** Hráč, kterého žebříčky přejmenují, je stejný hráč, ten, kdo vypadne ze seznamu, se archivuje a nezapomíná, a ten, kdo je uveden znovu, už není archivován. Seznam, který dává jedno jméno dvěma hráčům nebo jedno číslo dvěma jménům, se odmítne celý a nic se nezmění, a administrátor je informován e-mailem.

## Vydáno 2026-11-22

- **Úvodní stránka si pamatuje turnaje, na které jste se nedávno dívali.** Když otevřete turnaj, objeví se jako první v **Vaše nedávné turnaje**, mezi filtrem a nedávnými výsledky, nejvýše pět, abyste se mohli vrátit k těm, které sledujete, aniž byste je hledali v seznamech. Ukládá se na vašem vlastním zařízení v cookie, která obsahuje jen adresy turnajů, a seznam se nezobrazí vůbec, dokud nějaký turnaj neotevřete. Nápověda říká, co ta cookie je.

- **Připravované turnaje zahrnují i ty, které začaly v posledních dvou dnech.** Turnaj, který začal a neskončil, se uvádí až do dne, kdy končí, pokud začal před nejvýše dvěma dny, takže ho lze ve dnech, kdy se hraje, najít dřív, než do něj někdo zapíše hru. Ty, které začaly dříve, jsou mezi nedávnými výsledky, jakmile se do nich přidá hra.

- **Pavouk říká, na kolik her se hrají zápasy každého kola.** Nad každým kolem v rozpisu pavouka a pod názvem každého kola v jeho přehledu stojí „Nejvýše 3 her“, nebo to, co pro dané kolo zvolil správce turnaje.

- **Skóre se vejde do svého políčka v přehledu pavouka a jméno drží pohromadě v přehledu bloku.** Na úzké obrazovce přetékalo skóre Advantage zapsané jako „83% (5/6)“ ze svého políčka přes jména a jméno v přehledu bloku se mohlo zalomit za křestním jménem. Dvojice drží pohromadě na každé straně svého ampersandu.

- **Web si můžete přidat na plochu telefonu.** Tlačítko v patičce to nabídne, když to váš prohlížeč umí, a **Přidání webu na plochu telefonu** v nápovědě říká jak, pro iPhone i pro telefon s Androidem. Croquet Scores a Gateball Scores mají každý svou ikonu, abyste je od sebe rozeznali.

- **Jsou uvedeny kroketové regiony Nového Zélandu.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury a další regiony, na které se dělí novozélandské národní turnaje, lze zvolit jako region turnaje.

### Pro vývojáře aplikací

- **Existuje veřejné API.** Aplikace může číst turnaje jednoho roku, turnaj s jeho soutěžemi a hráči, hry a pořadí soutěže, turnaje, které změnily rok, a turnaje, které byly archivovány, jako JSON na adrese `/api/v0`. Dokud se vyvíjí, je `v0`. Číst smí kdokoli a aplikace, která posílá klíč vytvořený v části **Klíče API** ve vašem účtu, má vlastní limit, zpočátku 60 požadavků za minutu a 10 000 za den. Aplikace bez klíče sdílí limit podle své adresy, 10 za minutu a 500 za den.

- **Klíč umožní aplikaci jednat za vás bez vašeho hesla.** Vytvořte klíč ve svém účtu, řekněte, k čemu je, a odvolejte ho, až nebudete chtít, aby se používal. Klíč lze vytvořit jen pro čtení, nebo pro čtení i zápis, a lze ho omezit na jeden turnaj. API zatím jen čte. Uchovává se jen otisk (hash) klíče, takže se klíč ukáže jednou, když ho vytvoříte.

- **Do odpovědi mohou přibýt pole bez nové verze.** Aplikace musí ignorovat pole, které nezná. Změna, která by aplikaci rozbila, se provede jako nová verze vedle staré, takže aplikace napsaná pro `v1` funguje dál, i když přijde `v2`. **Nápověda pro vývojáře aplikací** a **Koncové body API** v nápovědě říkají, co která adresa přijímá a odpovídá, ve všech jazycích.

- **Handicap v API je číslo.** Je `4.5` a ne `"4.5"`, a `null`, kde ho hráč nemá.

### Správci světového žebříčku

- **Druhá tabulka her Golf Croquetu má den, kdy byla každá hra zapsána.** Přidejte k adrese `rankings2` tam, kde je `rankings`, a sloupec I říká den, kdy byla každá hra zapsána, jako datum v Excelu, v čase místa, kde se turnaj hraje. Karta Žebříčky ji nabízí jako **Stáhnout hry pro světový žebříček s datem hry**. První tabulka zůstala, jaká byla, protože software správců ji čte podle pozice.

## Vydáno 2026-11-15

- **Pár ve čtyřhře je ve vyhledávání jeden hráč, ať je jmenován jako první kterýkoli z obou hráčů.** „Sam Someone & Alex Another“ a „Alex Another & Sam Someone“ byly na stránce hráčů dva záznamy, stejně jako „Peter & Rosie Landrebe“ a „Rosie & Peter Landrebe“. Nyní jsou jeden, na jedné adrese, uvedený pod jménem, které napsal nejnovější turnaj.

- **Pár ve čtyřhře lze zapsat také lomítkem, plusem nebo anglickým slovem „and“, nejen ampersandem.** „Sam Someone / Alex Another“, „Sam Someone + Alex Another“ i „Sam Someone and Alex Another“ se čtou jako pár. Slovo „and“ se počítá, jen když stojí samo, takže jméno jako „Sam Anderson“ se za pár nepovažuje.

- **Pár se ve výsledcích švýcarského systému a v tabulkách bloků uvádí krátce.** Výsledek švýcarského systému uváděl první písmeno křestního jména prvního hráče a příjmení druhého. Nyní uvádí každého hráče, jako „T. Murphy & A. Sharpe“, a příjmení, které mají oba společné, se uvede jednou, jako „R. & P. Landrebe“. Sloupce tabulky bloku jsou nadepsány iniciálami každého hráče spojenými ampersandem, například „TM&AS“, nebo „RL&PL“ při společném příjmení.

- **Guatemala je zařazena mezi země, kde se v poslední době nehrálo.** Dříve byla uváděna mezi zeměmi, ve kterých se turnaje hrály od roku 2025.

- **Web počítá, kolik čtenářů přichází a které stránky čtou.** Používá k tomu webovou analytiku Cloudflare na každé stránce, kterou čtenáři vidí. Stránky, ve kterých pracují organizátoři, se nepočítají. Nepoužívá cookies a uživatele neidentifikuje jinak než podle jeho IP adresy.

- **Turnaje jsou zveřejňovány jako soubory, které může používat kdokoli.** Každý veřejný turnaj, v kroketu i v gateballu, se zapisuje do vlastního souboru, s jeho hráči a soutěžemi, nebo s týmy a testy tam, kde se hraje v týmech, včetně odstoupených her, které jsou označeny jako odstoupené. Jsou uloženy v repozitáři Git `CroquetScores/data.croquetscores.com`, který se aktualizuje každou hodinu, takže můžete výsledky řadit nebo z nich něco stavět a oprava se ukáže jako změna s datem. V souboru není žádný účet, e-mailová adresa, poznámka ani komentář, a také nic archivovaného ani z webu určeného k vyzkoušení.

### Pro případ nouze

- **Existuje stránka pro někoho, kdo musí web převzít.** Pokud ten, kdo web provozuje, nemůže, protože je nemocný nebo dlouho pryč, může kdokoli přihlášený otevřít v administraci **In case of emergency**, napsat, kdo je a proč web přebírá, a stisknout **Send**. Po potvrzení se to, co napsal, pošle e-mailem lidem, kteří znají heslo k poznámce se vším, co web potřebuje, a odpovědi chodí odesílateli. Účet může požádat jednou za 48 hodin a je mu řečeno, kdy může požádat znovu. Stránka začíná varováním, aby se nepoužívala, pokud administrátor nebyl e-mailem zpraven a neodpověděl do 48 hodin, a aby se netestovala. Jakmile je zpráva odeslána, stránka to oznámí a nežádá nic dalšího.

## Vydáno 2026-11-11

- **Menu na telefonu se zavře stisknutím mimo něj.** Menu za tlačítkem v horní části úzké obrazovky se zavře, když stisknete kdekoli jinde na stránce, stejně jako když znovu stisknete tlačítko nebo otevřete odkaz.

- **Nabídka Účet se zavře stisknutím mimo ni.** Postava na konci záhlaví, která otevírá možnosti Registrovat se, Přihlásit se a další, se zavře, když stisknete kdekoli jinde na stránce, stejně jako když ji znovu stisknete.

- **Sevřením a roztažením prstů změníte velikost textu.** Na dotykové obrazovce text zmenšíte sevřením dvou prstů a zvětšíte ho jejich roztažením, na velikost mezi polovinou a dvojnásobkem běžné velikosti. Na rozdíl od přiblížení v samotném prohlížeči zůstává stránka stejně široká jako obrazovka, takže nemusíte posouvat obsah do stran, abyste přečetli řádek. Velikost se pamatuje, a je tedy stejná na každé stránce i při každé návštěvě. Jedním prstem se stránka posouvá jako dřív.

- **Menu na telefonu se posouvá.** Na nízké obrazovce není menu vyšší než obrazovka a posouvá se uvnitř ní, takže se dá dosáhnout na každou položku. Stránka za ním zůstane na místě, dokud se menu nezavře.

- **Pedro Echeguren vylepšil španělštinu.** Pedro prošel španělská slova webu a opravil je. Děkuji, Pedro.

## Vydáno 2026-11-10

Croquet Scores bylo celé napsáno znovu. Doufám, že se vám nová verze bude líbit.

### Vyhledávání

- **Hledat.** Každá stránka má nahoře vyhledávací pole. Zadejte jméno a stiskněte Hledat, aby se našly turnaje, soutěže a hráči.

- **Zúžení turnajů podle země, státu nebo provincie a sportu.** Na domovské stránce vyberte zemi a uvidíte jen turnaje, které se v ní hrají. Po výběru země můžete vybrat i její stát nebo provincii a také sport. Váš telefon nebo počítač si vaši volbu pamatuje a příště z ní vyjde. **Výběr státu nebo provincie najde jen nové turnaje.** Starším turnajům stát ani provincie zadány nebyly, takže je výběr vynechá.

- **Zúžení turnajů podle dnů.** Zadejte první a poslední den, obojí dohromady, a vypíšou se jen turnaje, které začínají mezi nimi. Oba dny se počítají.

- **Stránka roku ukazuje jeho měsíce.** Každý měsíc je ve výpisu zavřený a říká, kolik turnajů v něm začíná. Stiskněte měsíc, aby se otevřely jeho turnaje, a otevřít jich můžete, kolik chcete. **+ Zobrazit vše** otevře každý měsíc.

- **Dlouhé seznamy jsou na stránkách.** Seznam turnajů ukazuje sto položek najednou, takže se při širokém hledání už nenačítá každý řádek naráz.

- **Nápověda najde odpověď podle toho, co myslíte.** Zeptejte se v hledacím poli na první stránce nápovědy a najde článek, i když článek používá jiná slova stejného významu. První stránka nabízí také oblíbené otázky a témata jako karty.

### Sledování turnaje

- **Poznámky od organizátorů.** Organizátoři turnaje teď mohou psát poznámky, kterými hráčům sdělí, co potřebují vědět během hry: formát, změnu pořadí hry, čas oběda. Jsou v novém oddíle turnaje Poznámky, nejnovější nahoře, a u každé je napsáno, před jak dlouhou dobou vznikla.

- **Hvězdička (\*) označuje, co jste nečetli.** Poznámka ji má, dokud ji neotevřete, a znovu, pokud se po přečtení změní. Dokud je jakákoli poznámka nepřečtená, má hvězdičku i oddíl Poznámky, na každé stránce turnaje, takže vidíte, že jsou novinky, aniž byste je museli jít hledat. Komentáře jsou označeny stejně. Váš prohlížeč si pamatuje, co jste přečetli, takže se nemusíte přihlašovat. Jiný telefon nebo počítač začíná s tím, že nic přečtené není.

- **Komentář se lépe sleduje.** Dříve každý nový komentář srazil stránku úplně dolů, takže kdo se vracel k dřívějším komentářům, ztratil místo. Teď se stránka k novému komentáři posune jen tehdy, když už jste dole a čtete ten nejnovější. Pokud jste se vrátili ke starším komentářům, nechá vás tam, kde jste.

- **Blok ukazuje, na kterém místě je každý hráč.** Poslední sloupec uvádí umístění každého hráče: 1, nebo =2, kde hráče nelze rozlišit a dělí se o druhé místo. Kde jsou hráči shodní v počtu vyhraných zápasů, řádek pod tím říká, jak byli rozlišeni.

- **Pořadí hry lze řadit.** Stiskněte Hra, aby se hry seřadily podle jména vítěze, nebo Datum, aby se seřadily podle toho, kdy byla každá přidána. Dalším stisknutím řazení obrátíte. Web si pamatuje, jak jste řadili, u každé soutěže i u seznamů turnajů, a odkaz pod seznamem, Zpět na obvyklé pořadí, to zapomene.

- **Zobrazují se handicapy.** Má-li hráč handicap, je za jeho jménem, spolu s tím, koho zastupuje, jako v Tim Murphy (4, Australia).

- **Soutěž říká, na kolik branek se její hry hrají,** pokud to není obvyklé pro její sport, jako „Počet branek ve hře: 14“.

### Web

- **Váš jazyk.** Web je teď ve dvanácti jazycích: afrikánština, arabština (Egypt), čeština, angličtina, němčina, řečtina, lotyština, norština, portugalština, španělština, švédština a velština. Zobrazí se první jazyk, o který váš prohlížeč žádá a který web má, a když žádný nemá, angličtina. Chcete-li zvolit jiný, použijte seznam v zápatí dole na kterékoli stránce a stiskněte tlačítko Změnit vedle něj. Pokud byste chtěli přidat nějaký jazyk, napište na <croquetscores@gmail.com>.

- **Světlý nebo tmavý motiv.** Také v zápatí: vyberte Světlý, Tmavý nebo Systémový. Systémový se řídí vaším telefonem nebo počítačem. Web si vaši volbu pamatuje na každé stránce a při každé návštěvě.

- **Která verze je spuštěná.** Zápatí teď ukazuje verzi webu, kterou si prohlížíte, například v234. Když nahlásíte problém, napište prosím, o kterou verzi šlo.

- **Vaše data.** Stránka /data-deletion-policy říká, jak si nechat smazat, co si o vás web uchovává, co se maže a co se zachovává.

### Open source

Kód je teď open source, pod licencí GNU Affero General Public License verze 3 (AGPL-3.0). Kdokoli si ho může přečíst, používat ho a měnit ho a kdokoli, kdo upravenou verzi provozuje jako web, musí své změny sdílet pod toutéž licencí.
