# Koncové body API

Každá adresa je pod `/api/v1` na webu a každá odpověď je JSON. Co platí pro všechny, jako klíče, limity, chyby a levné dotazování, je v [nápovědě pro vývojáře aplikací](index.md).

Jsou dva druhy a každý má svou stránku:

- [Koncové body pro GET](get-endpoints.md) čtou: turnaje jednoho roku, turnaj, soutěž, její tabulku, hry a hráče, sporty, formáty a země, čím může turnaj být, hráče světového žebříčku Association Croquet a Golf Croquet a jejich hry, co klíč smí, co se změnilo nebo bylo archivováno, turnaje, o které se volající stará, názvy, které formulář nabízí, zda se nabízí Advantage Golf Croquet, a pro organizátory poznámky, zapisovatele a týmy turnaje.
- [Koncové body pro POST](post-endpoints.md) něco mění: vytvoření a opravu turnaje, jeho soutěží, testů, hráčů, týmů, her a poznámek, to, co si hráč přenáší, a to, kdo ho smí řídit a zapisovat.
