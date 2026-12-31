# What's new for Tournament Managers

## Released 2026-12-31

### The tournament

- **A button pressed twice does the thing once.** A double click on a button such as **Archive** or **Up** could send the change twice, and the site then said that it could not be kept when it had been, or moved a player two places. A second press is now passed over until the first is done and the list has been read again. If a button seems to do nothing, wait a moment and press it again. If it still does nothing, as it may where your connection was lost part-way, load the page again.

- **A question is not asked while something else is being done.** **Remove** and **Withdraw** on a competition's **Players** tab, and **Archive** on the tournament's, wait until the last change is finished before they ask whether you are sure, so that the answer is about the player you pressed.

### Competitions

- **A block's rounds are chosen by name.** **Rounds** is now a choice of **Single Round Robin**, **Double Round Robin** and **Triple Round Robin**, where it was a number to type. A block that already has more than three rounds keeps them unless you choose one of these.

- **A player who cannot be added stays chosen,** with the reason beneath, so you can see who it is about. The next player can be chosen while the last is still being added, and is no longer lost when the list comes back.

### Scores

- **Hoops and Target can be read in full** in the **Add Score** dialog of an Advantage competition, where both words were cut short. On a narrow phone the player has a line of their own above them.

- **The help says how a competition is played as Advantage Golf Croquet,** in [Competitions](../tournament-managers/standard-tournament/competitions.md), and [how its scores are entered](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Your account

- **Asking for a way back into your account needs scripting switched on,** as registering does, since the page now uses Google's reCAPTCHA to tell a person from a program.

### Apps

- **An app can do more of what you do here.** With your key it can read, edit and delete manager notes, list the scorers, the teams and their players, correct players, teams and tests, change a competition or make it another kind, and say what a player carries forward. A scorer's key may still do only what is done with scores. [The GET endpoints](../api/get-endpoints.md#managers-only) and [the POST endpoints](../api/post-endpoints.md) say how.

- **An app can list [the tournaments you look after](../api/get-endpoints.md#my-tournaments),** so you can choose one rather than type its address.

## Released 2026-12-20

### Your account

- **A new password stops your API keys working.** Setting one from the link a forgotten password sends, or changing it on your profile, revokes every API key your account has, so an app you gave a key to must be given a new one. The page or the email that follows says so, and the keys stay in your list, marked revoked.

- **The [privacy statement](../privacy.md) says who sees your name:** the other managers of your tournaments, the world ranking officers of their sport and the site's administrators, and everybody, on a commentary you write.

### What the public sees

- **This year's tournaments are one press from every page,** by **Tournaments** among the links, and on a phone in the pinned bar beside the house.

- **A note or commentary whose line begins with two turn numbers is shown.** A line such as "1. 1. Sam roquets Alex" stopped the whole note being drawn. It is now shown as written.

- **The [privacy statement](../privacy.md) speaks to players as well,** saying what is kept of them and who sees it, and how a player can ask for their name to be taken off.

### Apps

- **An app can find a tournament by its address and change its details.** `GET .../tournaments/at/{year}/{sport}/{slug}` answers with the tournament at that address, and [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) changes only the fields sent, so a tournament made under one name can be renamed and keep its address.

- **An app that works with your own sign-in can ask what you may do** in a tournament, and its reads are counted against your account rather than shared with everybody at its address.

- **A competition's games tell a manager or scorer whether their players can be changed,** as `playersChangeable`, so an app knows before it sends a correction whether it will be refused.

## Released 2026-12-18

### The tournament

- **Players and competitions can be dragged into order.** On the tournament's **Players** and **Competitions** tabs, and on a competition's **Players** tab, a handle at the start of each row drags it with a mouse or a finger into another place, in one move, rather than a press of **Up** or **Down** for each place. Letting go where it began, or pressing Escape, moves nothing. The handle is offered wherever **Up** and **Down** are, and they are still there for the keyboard.

### Players

- **Each world ranking player offered says the country they are from,** so two players of one name can be told apart, and two golf croquet players of one name are offered as two.

- **A world ranking name follows a name changed to another player's.** Where you change a player's name to one with no word in common with the name they had, whatever the case and accents, the world ranking name follows it, as it already followed a correction of a name the rankings do not know. It goes back once the name is a correction again, and a world ranking name you have typed in yourself is never changed.

- **A world ranking name chosen from the offers is tied to that world ranking player,** so that when the world rankings rename them, every player tied to them is renamed with them. The **Rankings** tab lists each rename the site made, with the names before and after and the day, so a manager who finds a world ranking name changed can see why.

### Competitions

- **The Rankings tab begins by saying which competitions the rankings file leaves out, and why:** played under handicap, allowing drawn results, Advantage Golf Croquet, or not ticked to count towards the world rankings. Where none is left out it says "All competitions are included." A world ranking officer, who is not shown the **Competitions** tab, can now tell a mistake from a choice.

- **A block's grid shows what each player carried forward,** in a group of columns headed **Carry Forward** between the players' columns and the totals, wherever anybody in the block carries something forward. A count carried as 0 shows as 0, and one never carried is blank. In a block of single games where a player carries forward match wins other than their game wins, the grid gives **Matches**, **Wins** and **Net Hoops**.

- **An Advantage competition carries forward net SF%, and not hoops.** A hoop carried forward is not a percentage point, so it no longer counts towards net SF% in an Advantage block or Swiss. The **Carry Forward** dialog of an Advantage competition asks for net SF% in place of hoops, which may be below 0, and an Advantage block's grid shows it beneath **Net SF%**. Saving the dialog keeps any count it does not ask for.

### What the public sees

- **A tournament's name scrolls away with the page,** on a strip beneath the pinned green bar, so a long name no longer takes two or three lines of every screen.

- **On a phone the way home is beside the menu button,** in the pinned bar.

- **Readers can take a tournament off Your Recent Tournaments,** by the cross at the end of its row.

- **Spain's regions are its autonomous communities,** where they were its provinces. A tournament held in a province is in that province's community.

### Apps

- **A competition's players and byes can be read, and put in a place.** `GET .../competitions/{competition}/players` lists them in the competition's order, each with its place counted from 1. A player or a bye can be entered at a place, and moved straight to one with `move?place=n`, so an app making its own knockout draw can put the byes where the draw has them. A tournament's players and competitions can be moved to a place in the same way.

- **A tournament's players are read in the tournament's order,** each with `position`, and a block's standings say the row of its grid each player is in, as `displayOrder`.

## Released 2026-12-14

- **The site has been converted from TypeScript to Rust, for better performance.**

### Competitions

- **A competition's kind can be changed until a game is kept in it.** **Edit** now asks the kind, so a block, a knockout or a Swiss can be made either of the others, with its new shape, rather than archived and added again. Once a game is kept in it, the change is refused. A losers knockout's kind is not offered.

- **A walkover is asked about however it is written.** "wo", "walkover", "walk over" and "walk-over" in a score now open the dialog that asks whether to withdraw the opponent, as "w/o" did. Words that only contain the letters, such as "two" or "won", do not.

- **The Scores tab shows Edit's pencil and Archive's trash can on a phone.** The buttons were drawn as empty boxes.

### What the public sees

- **A player's name and what is known of them are each kept whole.** Their handicap, what they represent and their flag are never broken across lines. On a phone they go on a row beneath the name; on anything wider they are beside it where there is room. A player who has withdrawn has all of it struck through.

- **Where both players of a knockout match withdrew, the public page sends through the one who withdrew later,** as the competition does.

- **Readers can write to the administrator from the footer,** by the name in its copyright line, for a question that is not a bug.

## Released 2026-11-25

### The tournament

- **A tournament named like a test is asked about before it is saved.** Making a tournament with the whole word "test", "testing", "trial", "fake" or "dummy" in its name opens a dialog first, which says the tournament will be kept and listed for everybody and links to the try website, where a test belongs. **Save This Tournament** makes it, and **Cancel** leaves the form as you typed it. It is not asked on a try website, nor when a tournament is changed.

### Competitions

- **A walkover typed as a score asks whether to withdraw the opponent.** Pressing **Add Game** on a score with "w/o" in it opens a dialog naming the loser: **Withdraw opponent**, **Add score** or **Cancel**. Withdrawing the opponent adds no game and clears the score dialog for the next one. A withdrawn player plays no more, and the games they have not played are decided without them, which counts better than a game that was never played. It is asked only for a new score, and not in a test or Advantage competition.

### Apps

- **The API is now `v1`.** An app's addresses are at `/api/v1` where they were at `/api/v0`. An app already calling `/api/v0` is sent to the new address by a redirect, so it keeps working, but it should be changed, since the redirect may be taken away.

## Released 2026-11-24

### Competitions

- **A block's summary gives net games as well as net hoops.** Where a block's matches are the best of more than one game, the summary gives wins, losses, net games and net hoops, since net games decide a tie before hoops do. The summary no longer says how its players are ranked.

- **A competition's tile in the section bar is as wide as its name.** A short name no longer has a tile as wide as a long one.

### Apps

- **A key can now change things.** A key made to read and write may do in a tournament what the account it was made for may do: a manager's key everything, and a scorer's key what is done with scores and nothing else. Make one under **API Keys** in your account, limit it to one tournament if you like, and revoke it at any time. **The API's POST endpoints** in the help say what an app may send. They are still being settled, and some will be taken away. Keep a key as secret as a password.

## Released 2026-11-22

### The tournament

- **The croquet regions of New Zealand can be chosen.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury and the other regions New Zealand's national tournaments are split into are listed as the region of a tournament, beside the provinces.

- **The email about a national or international status that has been removed says so.** When the administrator takes the status away from a tournament, the email to its managers now says that it has been removed, and asks you to say why you disagree if you do. It gives the Australian Open as an example of a national event, and the WCF Association Croquet Singles as an international one.

### Players

- **A world ranking name the world rankings do not know follows a corrected name.** Correcting a name used to leave the **World Ranking Player Name** as it was, so a player added as "aaa" and corrected to "Tim Murphy" was still known to the rankings as "aaa". Where the rankings do not know the name the player was opened with, it now becomes the corrected name as you type it, until you type in the world ranking name yourself. One the rankings know, shown by the tick beside it, is kept.

- **A handicap is shown as the number it is.** The list of players shows "4" for a handicap you typed as "4.0" and "4" for "+4". A handicap with a fraction, such as "-1.5", is shown as it is. You may still type it with a sign or a point.

### Apps

- **An app can read your tournaments from the site's API.** The site has a public API (see **Help for app developers**), which only reads for now. You can make a key under **API Keys** in your account to give an app an allowance of its own: it may be made to read only, or to read and write, it may be limited to one tournament, and you can revoke it at any time. Keep a key as secret as a password.

### What the public sees

- **The upcoming tournaments on the home page include a tournament that started in the last two days.** A tournament is listed from sixty days before it starts until the day it finishes, but one that started more than two days ago is left out. So on the days it is played it can be found before anybody has scored a game in it, and after the first two days it appears in the recent results once a game is added.

- **A knockout says what each round's matches are the best of.** Above each round of a knockout's grid, and beneath each round's name in its summary, it now says "Best of 3", or whatever you chose for that round, so that nobody has to count the score cells to learn it. See [What the public sees](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Released 2026-11-15

### The tournament

- **The two ticks for a national or an international event are boxed under "Optional".** On the page that creates or changes a tournament, **National-level event** and **International-level event** were the only things asked below the subtitle, and some people took them for a choice that had to be made. A tournament need be neither, and the box now says so. The word is added in every language of the site, and the translations other than English want a native reader's eye.

- **A tournament made only as a test may be archived by the administrator, who tells you.** Somebody learning the site sometimes makes a tournament on the real website that was only ever a test. The administrator can now archive it and email its managers, naming a try website to practise on. Nothing is deleted, so an archived tournament can be restored. Managers who have forgotten their accounts, and scorers, are not emailed.

### Players

- **A doubles pair can be written with a slash, a plus or the word "and", as well as an ampersand.** "Sam Someone / Alex Another" is the same pair as "Sam Someone & Alex Another". The word "and" counts only on its own, so a name such as "Sam Anderson" is not taken for a pair. Where a pair is played in a Swiss or a block, it is said as "T. Murphy & A. Sharpe" in a Swiss result, and as "TM&AS" at the head of a block grid.

## Released 2026-11-11

### The tournament

- **The name of a tournament suggests the names the website already has.** A tournament is often one of a series, played again each year under nearly the same name, so as you type in **Name** on the page that creates or changes a tournament, the names of the website's tournaments are suggested. A name is suggested where it has every word you have typed, in any order and any case, so "CNSW Bronze" finds "CNSW AC Bronze Medal". Choose one with a click, or with the arrow keys and Enter, and change it as you like. Escape puts the suggestions away. A name is suggested once however many tournaments have it, and a tournament you are changing is not offered its own name.

### Competitions

- **A competition opens on its Scores tab once a game has been entered.** Coming back to a competition to enter more scores no longer means pressing **Scores** each time. A competition with no game in use, including one whose only game has been archived, still opens on **Players**. A scorer is shown **Scores** alone, as before.

- **Archiving a competition or a test gives it a number after its name, so that its name can be used again.** A competition made as the wrong kind has to be archived and added again, and the new one can now be given the name the old one had. Archiving "Block A" renames it "Block A (1)", using the first number that no other competition's name ends in. Its address stays as it was, and a competition that is restored keeps the new name. A test archived is numbered in the same way, and is left as it was when a team's short name is changed. See [Competitions](../tournament-managers/standard-tournament/competitions.md).

## Released 2026-11-10

These are the major changes for people who run tournaments. The [help for tournament managers](../tournament-managers/index.md) has all the details.

### Players

- **Players are entered once, into the tournament.** Before, players were added inside each competition. Now the tournament's **Players** tab is where you add, correct, order and archive them, and a player corrected there is corrected in every competition they are in and on every public page. See [Players](../tournament-managers/standard-tournament/players.md).

- **Many players can be added at once.** On the **Players** tab, press **Add Players**, beside **Add Player**, and paste a list with a line for each player. Every player on the list is added. The first row of the list names the fields.

- **A doubles pair can be made from two players already entered.** On the **Players** tab, press **Add Pair**, choose the first and the second player, and press **Add Pair** again. The pair is named "Sam Someone & Alex Another", or "Peter & Rosie Landrebe" where both have the same last name. The dialog stays open so that the next pair can be made. See [Players](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **A player can have a handicap**, such as 4, +4 or -1.5. It is shown after the player's name, with what they represent if there is something, as in Tim Murphy (4, Australia).

- **What a player represents is suggested.** As you type it, the clubs and countries that players have been added representing, in any tournament and in any sport, are suggested. Type two letters to begin.

### Competitions

- **One button adds a competition.** In place of the separate new block, new Swiss and new knockout buttons, press **Add Competition**. The dialog asks for the name, and the kind (a block, a knockout or a Swiss), and then what that kind needs: what each match is the best of, and for a knockout the places in its draw. It stays open so that you can add several at once. A competition's kind cannot be changed afterwards: archive it and add it again. See [Competitions](../tournament-managers/standard-tournament/competitions.md).

- **A knockout can take the losers of another knockout's round.** In the dialog of a knockout, press **Add Losers Knockout**, name it, and choose the round whose losers play on in it. Its players are put there as each match is decided, so you do not enter them by hand.

- **A block can be told how players level on matches won are told apart.** In the dialog of a block, choose its **Tie Breaks**: net games then net hoops then who beat who, who beat who alone, or other, which is no known way, so that players stay level and share a place. A new block begins on net games then net hoops then who beat who.

- **A competition can say the most hoops its games are played to.** In a competition's dialog, **Maximum hoops** takes a whole number of at least 1. Leave it empty for no maximum, and the competition has the usual for its sport: 26, or 13 in golf croquet.

### Players in a competition

- **Players are put into a competition from a list.** On a competition's page, choose a player of the tournament from the drop-down and press **Add Player**. The drop-down offers only players not already in the competition. In a knockout it also offers **Bye** for the places left over. See [Entering players in a competition](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Several players can be added to a competition at once.** On a competition's **Players** tab, press **Add Several**, beside **Add Player**, tick the players you want, or the box above the list for all of them, and press **Add Selected**. They are put in the tournament's order. If some cannot be added, a second dialog says which and why, and asks whether to add the rest. See [Entering players in a competition](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### The tournament

- **A new tournament begins in the month it is now.** Its start is the first of this month and its finish is the same day, and the finish follows the start until you choose one of your own.

- **Choose the country, state or province, and sport from lists.** A tournament needs a country and a sport. Choosing another country clears the state or province. A player's or a team's flag is chosen from a list, with the busiest countries first.

- **The bar of sections keeps up with the competitions.** After you add, change, move, archive or restore a competition or a test, the bar on the tournament's page offers what the tournament now has, without opening the page again.

- **A help icon on more of the admin.** The round question mark is on the pages that create and change a tournament, on the row of tabs of a tournament and of a competition, and beside the list of tournaments. Each leads to the help for what you are looking at, in another tab so that the page is kept.

### Notes

- **Manager notes: use them instead of a commentary to tell players what they need to know.** The format, a change to the order of play, the time of lunch. A note is written on the tournament's **Notes** tab, with a title and a description in Markdown, and you can preview it before you add it. Players find notes on the tournament's public Notes page. A note they have not read is marked with an asterisk, and so is the Notes section on every page of the tournament, until they open it. A note you edit is marked again for everyone who had read it. See [Notes](../tournament-managers/standard-tournament/notes.md).

- **What used to be a tournament's Notes is now its Subtitle.** What you wrote there is kept as the tournament's subtitle, and is still shown beneath the tournament's name on every public page. It is written in Markdown and can be up to 2000 characters. It is for what readers should know whatever page they are on. Use a note for news that changes as the tournament goes on.

### What the public sees

- **A block shows where each player is placed**, in a last column headed #, with a line beneath saying how players level on matches won were told apart.

- **The Interstate Shield is ranked by net matches.** Teams are ranked by tests, the matches they won less the matches they lost.
