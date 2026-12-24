# Skóre

Na kartě **Skóre** stránky soutěže se hry zadávají, opravují a odkládají stranou. Zapisovatel vidí jen tuto kartu a může na ní dělat všechno, co organizátor.

![Karta Skóre bloku s použitými skóre, jedním neuznaným a jedním archivovaným](images/scores-tab.png)

## Zadání skóre {#entering-a-score}

Stiskněte **Přidat skóre** nad seznamem. Dialog se čte tak, jak se výsledek říká nahlas: vítěz a jeho skóre, pak „porazil(a)“, pak poražený a jeho skóre.

![Dialog Přidat skóre, vyplněný](images/add-score-dialog.png)

Vítěz i poražený se vybírají z hráčů soutěže, kteří hrají, v pořadí soutěže. Na začátku není vybrán nikdo, aby se hra nikdy nezapsala proti hráči, kterého jste nevybrali. V pavouku výběr vítěze vybere jako poraženého toho, s kým je nalosován, kde to vidíte a můžete vybrat jiného.

Skóre se píše tak, jak ho zapisovatel zapsal: počet bodů a cokoli za ním, což se uloží a zobrazí tak, jak je napsáno, například „26tp“ pro 26 branek a trojitý peel. Číslo tvoří číslice, kterými skóre začíná; skóre, které nezačíná číslicí, se odmítne.

Hra vyhraná při stejném počtu bodů, například když ji zastaví čas a rozhodne se jinak, říká, kdo ji vyhrál, značkou za skóre vítěze: „6w“ porazilo „6“. Na Croquet Scores jsou značky „w“, „won“ a „winner“; Gateball Scores bere i „cb“ a „so“. Skóre vítěze musí být vyšší než skóre poraženého, nebo označené, pokud turnaj nepovoluje remízy; tam se stejný počet bodů bez značky uloží jako remíza.

Stiskněte **Přidat hru**. Hra se přidá, dialog řekne kterou a pole se vyprázdní pro další, protože skóre přicházejí po dávkách přečtených z tabule na konci kola. Až jsou všechna zadána, stiskněte **Zrušit**.

![Dialog po přidání hry](images/add-score-dialog-added.png)

Pokud dialog nedokáže načíst hráče soutěže, řekne „Hráče se nepodařilo načíst. Zavřete toto okno a otevřete ho znovu.“ Udělejte to.

Co se odmítne, říká se pod polem, kterého se to týká: nevybraný vítěz nebo poražený, nenapsané skóre nebo skóre nezačínající číslicí, tentýž hráč na obou místech, skóre poraženého označené jako vítězné, nebo skóre vítěze za skórem poraženého. V pavouku se dva hráči, kteří nejsou nalosováni proti sobě, odmítnou nad poli.

## Zadání skóre v soutěži Advantage {#entering-an-advantage-score}

V soutěži, kde je zaškrtnuto **Advantage golfový kroket**, hraje každý hráč do vlastního cíle. **Přidat skóre** se proto místo skóre ptá na branky, které každý hráč dal, a na cíl, do kterého hrál. Výběr hráčů, přidání hry i zavření dialogu fungují, jak je popsáno výše.

![Vyplněný dialog Přidat skóre v soutěži Advantage](images/add-advantage-score-dialog.png)

Každý hráč má vlastní řádek: **Vítěz**, **Branky** a **Cíl**, potom „porazil(a)“, potom **Poražený**, **Branky** a **Cíl**. Potřeba jsou všechna čtyři čísla a jsou to celá čísla: branek nesmí být víc než cíl a cíl je alespoň 1. Hra zastavená časem se zadává stejně, s brankami danými do chvíle, kdy se přestalo hrát.

Procento nikdy nepíšete. Web spočítá SF% každého hráče, tedy jeho branky jako procento jeho cíle, zaokrouhlené na nejbližší celé číslo, a zobrazí ho s brankami a cílem vedle. 5 branek z cíle 6 porazí 5 z 8 a zobrazí se jako „83% (5/6)“ a „63% (5/8)“. Vítězem je hráč s vyšším SF%, a to nemusí být ten, kdo dal víc branek.

Kde mají oba hráči stejné SF%, například 3 z 6 i 4 z 8 je 50%, napište za branky nebo cíl vítěze malé „w“, například „3w“, a tím řeknete, kdo vyhrál. Je to jediná značka, která se tu bere, a odmítne se, když vítěz už vede. Bez „w“ se hra odmítne, kromě bloku nebo švýcarského systému, který povoluje remízy; tam se uloží jako remíza.

**Upravit** otevře dialog s brankami a cíli tak, jak byly napsány.

## Los pavouka musí být nejdřív obsazen {#draw-filled-first}

Pavouk se hraje až tehdy, když každé místo jeho losu drží hráče nebo bye. Do té doby Přidat skóre místo otevření dialogu vysvětlí, proč se skóre přidat nedá.

![Co říká Přidat skóre v pavouku, jehož los není obsazen](images/draw-not-filled.png)

## Seznam skóre

Použitá skóre jsou vypsána v pořadí, v jakém byla zadána, nejstarší první, aby se seznam četl tak, jak se soutěž hrála. Seznam je tabulka s řádkem pro každou hru a bez záhlaví sloupců. Řádek říká číslo hry, vítěze a jeho skóre, slovo „porazil(a)“, pak poraženého a jeho skóre a nabízí **Upravit** a **Archivovat**.

Číslo hry je její místo mezi zadanými hrami, první je 1, archivované hry se počítají. Archivace hry nemění číslo žádné jiné, takže mezera v číslech říká, že některá hra byla archivována.

## Oprava skóre {#correcting-a-score}

**Upravit** otevře stejný dialog na tomto skóre, nazvaný Upravit skóre, s vybranými hráči a skóre, jak byla napsána. Stisknutím **Uložit** opravu uložíte a dialog se zavře.

![Dialog Upravit skóre](images/edit-score-dialog.png)

Oprava ponechává výsledek: vyhraná hra zůstává vyhraná a remizovaná hra zůstává remizovaná. Hra, jejíž výsledek byl špatně, se archivuje a zadá znovu.

Kde lze skóre archivovat, lze měnit i jeho hráče, nejen skóre. V pavouku skóre, jehož vítěz už hrál v dalším kole, ponechává své hráče, protože změna, kdo vyhrál, by nechala další hru hrát někoho, kdo se tam nedostal; opravit lze jen jeho skóre.

## Archivace skóre

**Archivovat** odloží skóre stranou, aby se nepočítalo. Je vypsáno pod **Archivovaná skóre**, přeškrtnuté, a nabízí jen **Obnovit**. Ani jedno se nejprve neptá, protože každé z nich druhé vrací.

V pavouku vítěz zápasu postupuje do dalšího kola, a proto se skóre zápasu, jehož vítěz hrál v dalším kole, Archivovat nenabízí. Nejprve se archivuje hra v dalším kole a pak ty před ní. Je-li kolo nejlepší ze 3 nebo 5, drží se tak každá hra zápasu. Blok a švýcarský systém nemají kola, která by na sobě závisela, a proto lze archivovat každé skóre v nich.

## Neuznání skóre

Hráč, který soutěž opustí, obvykle odstoupí na kartě Hráči a tím je vše hotovo: už nehraje a hry, které odehrál, platí, ale jeho hry se už nezapočítávají do výher/proher a branek. Neuznání skóre je pro vzácnější případ, kdy se odehraná hra nemá počítat. V australském President's Eights například výsledky prvního kola platí, když hráč odstoupí, a z počítání se vyřadí jen jeho hry druhého kola: ty hry neuznejte.

V bloku nebo ve švýcarském systému se skóre, které bylo odehráno, ale nemá se počítat, neuzná místo archivace. **Neuznat** ho ponechá mezi použitými skóre, na jeho místě, ale přeškrtnuté a na veřejných stránkách se nepočítá. **Uznat** ho znovu započítá. Ani jedno se nejprve neptá. Skóre pavouka se Neuznat nenabízí, protože tam skóre rozhoduje o víc než o pořadí.

Další: [Poznámky](notes.md).
