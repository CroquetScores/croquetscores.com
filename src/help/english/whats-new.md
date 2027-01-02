# What's new

## Released 2027-01-02

- **Searching for a player is quicker.** A search for a single letter could take two seconds, since every tournament of everybody it might find was read. The names are now kept ready to be searched. A player's own page, with the tournaments they have played in, opens sooner too. What is found is what was found before.

## Released 2026-12-31

- **A button pressed twice does the thing once.** A double click on a form could send it twice, so that two API keys were made and only the second was shown, or a writer was not taken to the commentary they had just started. The second press is now passed over. Pressing something else, such as another theme, still works at once.

- **Asking for a way back into your account needs scripting switched on.** The page now uses Google's reCAPTCHA to tell a person from a program, as registering does, so that it cannot be used to send emails to strangers. If scripting is off you are told so before you fill anything in. Setting the new password, from the link you are emailed, does not need it. [Scripting and cookies](readers/scripting-and-cookies.md) says more.

- **The home page opens sooner.** Finding the recent results could take more than a second, since every game ever kept was read for them. Now only the last week's are.

- **The help says how to keep a tournament to hand with a bookmark,** [in Chrome on Android](readers/home-screen.md#a-bookmark-on-android) and [in Safari on an iPhone or an iPad](readers/home-screen.md#a-bookmark-on-an-iphone), since the site's icon on your home screen always opens at the home page.

### For app developers

- **What a tournament's managers read can be read by an app:** [its manager notes, its scorers, its teams and each team's players](api/get-endpoints.md#managers-only). They are answered to a manager's key, or to a manager signed in, and to nobody else.

- **An app can ask for [the caller's own tournaments](api/get-endpoints.md#callers-own),** those they manage or score in a year, and the years they have one in. It can also ask for the names of the website's tournaments and competitions, to suggest as one is typed.

- **More can be corrected.** [The POST endpoints](api/post-endpoints.md) now edit and delete a manager note, correct a player, a team, a team's player and a test, change a competition or make it another kind, and say what a player carries forward.

- **A block says the `rounds` it is played in,** which is how many times each two of its players meet.

- **An app can ask [whether Advantage Golf Croquet is offered](api/get-endpoints.md#advantage)** by the site it is asking, before it sends a competition that would be refused.

## Released 2026-12-20

- **This year's tournaments are one press from every page.** **Tournaments**, among the links after **Home**, leads to this year's tournaments. On a phone it is also in the pinned bar, between the house and the menu button, so a tournament further off or long finished is no longer a scroll down the home page away.

- **A note or commentary whose line begins with two turn numbers is shown.** A line such as "1. 1. Sam roquets Alex" stopped the whole note being drawn. It is now shown as written.

- **The [privacy statement](privacy.md) speaks to players as well as to account holders.** It is in three parts: for account holders, for anybody who has played in a tournament, and for every reader. Each says what is kept, who can see it, and how to have it corrected or taken away. A player can now ask for their name to be taken off.

- **A security problem with the site can be reported privately.** The site's security file, at `/.well-known/security.txt`, says how, as finders of such problems expect.

### For app developers

- **A tournament can be found by its address,** at `/api/v1/tournaments/at/{year}/{sport}/{slug}`, in one request, rather than by paging through its year. A tournament's read also says `usualMaximumHoops` and `countsTowardsWorldRankings`, its sport's, which the site's own form starts a new competition from.

- **A tournament can be changed,** with [`PATCH /api/v1/tournaments/{id}`](api/post-endpoints.md#change-tournament). It takes the fields making a tournament takes, and only those that are to change. A renamed tournament keeps its address.

- **A competition's games say whether their players can be changed,** as `playersChangeable`, to a manager or scorer who may correct them, so an app knows before it sends a correction naming other players whether it will be refused.

- **[What a key may do](api/get-endpoints.md#permissions) is answered for somebody signed in,** where no key is sent, so an app that works with a reader's own sign-in can ask whether they may enter results.

- **Somebody signed in who sends no key is counted by their account,** with the allowance of a request with no key, and not by their address, so people signed in to one app from one address each have their own allowance.

- **An IPv6 address is counted by its network,** its first 64 bits, for the allowance of a request with no key. An IPv4 address is counted whole, as before.

- **A new password stops an account's API keys working.** Setting one from the link a forgotten password sends, or changing it while signed in, revokes every key the account has. The page or the email that follows says so, and the keys stay in the account's list, marked revoked.

## Released 2026-12-18

- **A tournament's name scrolls away with the page.** It is on a strip beneath the green bar pinned to the top of the window, with the tournament's subtitle, rather than in the bar, so a long name no longer takes two or three lines of every screen. The bar holds the site's name, the search, the menu and your account, and is one row on every page. The search's and the players' pages have their names on the strip too.

- **On a phone the way home is beside the menu button.** The house that leads to the list of tournaments was behind the button. It is now in the pinned bar as well, wherever the links are behind the button, so it stays in sight as the page scrolls.

- **A tournament can be taken off Your Recent Tournaments.** Each row ends in a cross that removes that tournament from the list, keeping your filter and sorting, so one opened by mistake no longer stays until five others push it off.

- **The link beneath the upcoming tournaments goes to the years they start in.** It always went to this year, so late in the year, when the upcoming tournaments are next year's, it led to a page that did not list them. There is now a link for each year the upcoming tournaments start in, the earlier first.

- **The search's and a player's tournaments are dated as the other lists are on a phone.** Dates that run into another month break before the hyphen, and a year other than this one goes beneath the dates, so the names have more room.

- **A block's grid shows what each player carried forward.** Where anybody in the block carries something forward, a group of columns headed **Carry Forward** stands between the players' columns and the totals, holding what is carried into each total, so a total less what is carried is what was played. A withdrawn player's carry forward is struck through, as their games are.

- **A block of single games shows matches as well as wins where the two differ.** Its placings count match wins, carried ones included, so where a player carries forward match wins other than their game wins the grid gives **Matches**, **Wins** and **Net Hoops**, and says why a player is placed where they are.

- **An Advantage competition counts net SF% carried forward, and not hoops.** A hoop carried forward is not a percentage point, so it no longer counts towards a player's net SF% in an Advantage block or Swiss. Net SF% can be carried forward instead, and an Advantage block's grid shows it beneath **Net SF%**.

- **Spain's regions are its autonomous communities**, where they were its provinces, since Spanish croquet is organised by community. A tournament held in a province is in that province's community.

### For app developers

- **A block's standings say the row of its grid each player is in,** as `displayOrder`, the first being 1, so that an app can lay its players out as the block's page does. The standings are still in the order of the places.

- **A tournament's players are listed in the tournament's own order,** each with `position`, their place among the players in use counted from 1. They were listed by name.

- **A competition's players and byes can be read** at `/api/v1/tournaments/{tournament}/competitions/{competition}/players`, in the competition's order, each with its place counted from 1. A player or a bye can be entered at a place, and moved straight to one with `move?place=n`, so an app can put a knockout's byes where its draw has them. A tournament's players and competitions can be moved to a place in the same way.

- **A sport the website does not offer is refused as unknown.** Asking croquetscores.com for `sport=gb`, or gateballscores.com for `sport=ac`, was answered 500. It is now answered 400 with `Tournaments.SportUnknown`.

## Released 2026-12-14

- **The site has been converted from TypeScript to Rust, for better performance.**

- **You can write to the administrator from the footer.** The name in the copyright line opens a new email to the person who runs the site, for a question that is not a bug. **Report a bug** is still there for those.

- **Your Recent Tournaments is above the filter on the home page.** A note beneath its heading says that the filter does not change it.

- **A From with no To lists every tournament from that day on.** Before, it was taken as that one day. A To earlier than the From is stopped by the form, which says so beside To, rather than sending you to a page that refuses it.

- **A country's regions are offered as soon as you choose the country** in the filter, without pressing **Filter** first. The pages of 2026 and 2027 say, when a region is chosen, that tournaments added before November 2026 may not have one.

- **A player's name and what is known of them are each kept whole.** Their handicap, what they represent and their flag are never broken across lines, and nor is their name. On a phone they go on a row beneath the name; on anything wider they are beside it where there is room. A player who has withdrawn has all of it struck through.

- **A knockout on a phone shows its arrows above and below the grid only**, and not halfway down its edges as well.

- **Where both players of a knockout match withdrew, the page sends through the one who withdrew later,** as the competition does. It sent through whoever was drawn second.

- **The help says how to find another tournament, and where to ask about the world rankings.** Both are among the popular questions on the help's first page. Questions about how the rankings are worked out go to the World Croquet Federation.

### For app developers

- **An app can read the Golf Croquet world ranking players and their games,** at `/api/v1/gc/world-ranking-players`, as it can the Association Croquet ones at `/api/v1/ac/world-ranking-players`.

## Released 2026-11-25

- **On a phone the page has more room.** The white panel that holds a page runs from one edge of the screen to the other, and the text and the bars above and below it are held in from the edge by 10 pixels where they were held in by 41. A form on the green page keeps its margin. Wider screens are as they were.

- **A name in a knockout's summary is never broken part-way along a word.** It wraps only at its spaces. Where a word is wider than the room beside the scores, the summary scrolls across within the page rather than pushing the page out.

## Released 2026-11-24

- **A block's summary gives net games as well as net hoops.** Where a block's matches are the best of more than one game, its summary gives wins, losses, net games and net hoops, since net games decide a tie before hoops do. A block of single games gives wins, losses and net hoops as it did. The summary no longer says how its players are ranked.

- **A competition's tile in the section bar is as wide as its name.** A short name such as "Block A" had a tile as wide as a long one, so the bar ran out of room sooner than it had to.

- **On a phone the home page's dates take less room.** The dates' column is as wide as a weekend's dates, such as "19-21 Nov", and the names have the rest. Dates that run from one month into another break before the hyphen, so the second line begins with it. In **Your Recent Tournaments** a tournament of this year says no year, and one of another year says it beneath its dates.

### For app developers

- **An app can change things, with a key made to write.** What the website's own pages change is changed by the same addresses at `/api/v0`: making a tournament, its competitions, players, teams and games, and who may manage and score it. A key may do what the account it was made for may do, and a scorer's key may do what is done with scores and nothing else. **The API's POST endpoints** in the help say what each address takes and answers. They are still being settled, and some will be taken away.

- **An app can ask what a tournament can be.** The sports, the formats and the countries with their regions are at `/api/v0/tournaments/sports`, `/api/v0/tournaments/formats` and `/api/v0/countries`, in the language the app asks for, so that what it makes a tournament with is what the website offers.

- **An app can read the world ranking players and their games.** The Association Croquet players the world rankings know are at `/api/v0/ac/world-ranking-players`, and each player's games, in the order they were added, are at the address the player says. The names are brought up to date from the rankings when the list is asked for from its start, at most once an hour.

- **The API's endpoints are two pages in the help, one for the GET endpoints and one for the POST endpoints,** in every language.

- **A player of the Association Croquet rankings is kept by the number the rankings give them.** A player the rankings rename is the same player, one that drops off the list is archived and not forgotten, and one listed again is no longer archived. A list that gives one name to two players, or one number to two names, is refused whole and nothing is changed, and the administrator is told by email.

## Released 2026-11-22

- **The home page keeps the tournaments you looked at lately.** Opening a tournament puts it first in **Your Recent Tournaments**, between the filter and the recent results, up to five of them, so that you can go back to the ones you follow without finding them in the lists. It is kept on your own device, in a cookie that holds the addresses of the tournaments and nothing else, and the list is not shown at all until you have opened one. The help says what the cookie is.

- **The upcoming tournaments include the ones that started in the last two days.** A tournament that has started and not finished is listed until the day it finishes, as long as it started no more than two days ago, so on the days it is played it can be found before anybody has scored a game in it. The ones that started longer ago are in the recent results once a game is added.

- **A knockout says what each round's matches are the best of.** Above each round of a knockout's grid, and beneath each round's name in its summary, it says "Best of 3", or whatever the tournament manager chose for that round.

- **A score fits in its box in a knockout's summary, and a name stays together in a block's summary.** On a narrow screen an Advantage score written as "83% (5/6)" ran out of its box over the names, and a name in a block's summary could break after its first name. A pair is kept together on each side of its ampersand.

- **You can put the site on your phone's home screen.** A button in the footer offers it when your browser can, and **Add the site to your home screen** in the help says how, for an iPhone and for an Android phone. Croquet Scores and Gateball Scores have an icon each, so that you can tell them apart.

- **The croquet regions of New Zealand are listed.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury and the others New Zealand's national tournaments are split into can be chosen as the region of a tournament.

### For app developers

- **There is a public API.** An app can read a year's tournaments, a tournament with its competitions and players, a competition's games and standings, the tournaments that have changed year and the tournaments that have been archived, as JSON, at `/api/v0`. It is `v0` while it is in development. Anybody may read, and an app that sends a key made under **API Keys** in your account has an allowance of its own, 60 requests a minute and 10,000 a day to begin with. An app with no key shares an allowance by its address, 10 a minute and 500 a day.

- **A key lets an app act for you without your password.** Make a key in your account, say what it is for, and revoke it when you no longer want it used. A key may be made to read only or to read and write, and may be limited to one tournament. The API only reads for now. Only a hash of the key is kept, so the key is shown once, when you make it.

- **Fields may be added to an answer without a new version.** An app must ignore a field it does not know. A change that would break an app is made as a new version beside the old, so an app written against `v1` keeps working when `v2` arrives. **Help for app developers** and **The API's endpoints** in the help say what each address takes and answers, in every language.

- **A handicap in the API is a number.** It is `4.5` and not `"4.5"`, and `null` where a player has none.

### World ranking officers

- **A second spreadsheet of Golf Croquet games has the day each was entered.** Add `rankings2` to the address, where `rankings` is, and column I says the day each game was entered, as an Excel date, in the time of the place the tournament is played. The Rankings tab offers it as **Download games for world ranking with game date**. The first spreadsheet is as it was, since the officers' software reads it by position.

## Released 2026-11-15

- **A doubles pair is one player in the search, whichever of its two players is named first.** "Sam Someone & Alex Another" and "Alex Another & Sam Someone" were two entries on the players page, and so were "Peter & Rosie Landrebe" and "Rosie & Peter Landrebe". They are now one, at one address, listed by the name the most recent tournament wrote.

- **A doubles pair can be written with a slash, a plus or the word "and", as well as an ampersand.** "Sam Someone / Alex Another", "Sam Someone + Alex Another" and "Sam Someone and Alex Another" are all read as a pair. The word "and" counts only on its own, so a name such as "Sam Anderson" is not taken for a pair.

- **A pair is said shortly in Swiss results and block grids.** A Swiss result gave the first initial of the first player and the last name of the second. It now says each player, as "T. Murphy & A. Sharpe", and a last name that both share is said once, as "R. & P. Landrebe". The columns of a block grid are headed by each player's initials joined by an ampersand, such as "TM&AS", or "RL&PL" for a shared last name.

- **Guatemala is listed with the countries nobody has played in lately.** It was drawn with the countries tournaments have been played in since 2025.

- **The site counts how many readers come and which pages they read.** It does so with Cloudflare's web analytics, on every page readers see. The pages managers work in are not counted. This is cookie free and does not identify the user in any way other than their IP address.

- **The tournaments are published as files anybody can use.** Every public tournament, of croquet and of gateball, is written as a file of its own, with its players and competitions, or its teams and tests where it is played by teams, withdrawn games included and said to be withdrawn. They are kept in a Git repository, `CroquetScores/data.croquetscores.com`, which is brought up to date every hour, so you can rank the results or build something from them, and a correction shows as a change with a date on it. No account, email address, note or comment is in a file, and nor is anything archived or from a try website.

### In case of an emergency

- **There is a page for somebody who has to take the website over.** If the person who runs the website cannot, because they are ill or away for a long time, anyone signed in can open **In case of emergency** in the admin, say who they are and why they are taking it on, and press Send. After a confirmation, what they said is emailed to the people who hold the password to the note that has everything the website needs, with replies coming to the sender. An account may ask once in 48 hours, and is told when it may ask again. The page opens with a warning not to use it unless the administrator has been emailed and has not answered in 48 hours, and not to test it. Once the message is sent, the page says so and asks nothing more.

## Released 2026-11-11

- **The menu on a phone is put away by pressing outside it.** The menu behind the button at the top of a narrow screen shuts when you press anywhere else on the page, as well as when you press the button again or follow a link.

- **The account menu is put away by pressing outside it.** The person at the end of the header, which opens on registering, signing in and the rest, shuts when you press anywhere else on the page, as well as when you press it again.

- **Pinch and pull to change the size of the text.** On a touch screen, pinch with two fingers to make the text smaller and pull them apart to make it larger, to between half and twice its usual size. Unlike the browser's own zoom, the page stays as wide as the screen, so you are never left scrolling sideways to read a line. The size is kept, so it is the same on every page and on every visit. One finger still scrolls as before.

- **The menu on a phone scrolls.** On a short screen the menu is no taller than the screen and scrolls within it, so every item can be reached, and the page behind it stays where it was until the menu is shut.

- **The Spanish has been improved by Pedro Echeguren.** Pedro reviewed the Spanish words of the site and corrected them. Thank you, Pedro.

## Released 2026-11-10

Croquet Scores has been completely rewritten. I hope you like the new version.

### Finding things

- **Search.** Every page has a search box at the top. Type a name and press Search to find tournaments, competitions and players.

- **Narrow the tournaments by country, state or province, and sport.** On the home page, choose a country to see only the tournaments played in it. Once you have chosen a country you can choose a state or province of it, and you can choose a sport as well. Your phone or computer remembers what you chose, and starts from it the next time. **Choosing a state or province only finds new tournaments.** Older ones were not given a state or province, so choosing one leaves them out.

- **Narrow the tournaments by days.** Give a first day and a last day, together, and only the tournaments that start between them are listed. Both days are included.

- **A year's page shows its months.** Each month is listed closed, saying how many tournaments start in it. Press a month to open its tournaments, and open as many as you like. **+ Show all** opens every month.

- **Long lists are in pages.** A list of tournaments shows a hundred at a time, so a wide search no longer loads every row at once.

- **The help finds an answer by what you mean.** Ask a question in the search box on the help's first page, and it finds the article even where the article uses other words that mean the same. The first page also offers popular questions and the subjects as cards.

### Following a tournament

- **Notes from the managers.** A tournament's managers can now write notes to tell its players what they need to know as it is played: the format, a change to the order of play, the time of lunch. They are in the tournament's new Notes section, with the newest first and how long ago each was written.

- **An asterisk (\*) marks what you have not read.** A note has one until you open it, and again if it is changed after you read it. While any note is unread, the Notes section has one too, on every page of the tournament, so you can see there is news without going to look. Commentaries are marked in the same way. Your browser remembers what you have read, so you do not need to sign in. Another phone or computer starts with nothing read.

- **Commentary is easier to follow.** Before, every new comment threw the page down to the bottom, so anyone looking back through earlier comments lost their place. Now the page only moves down to a new comment if you are already at the bottom, reading the latest. If you have scrolled back to read earlier comments, it leaves you where you are.

- **A block shows where each player is placed.** The last column gives each player's place: 1, or =2 where players cannot be told apart and share second. Where players are level on the matches they have won, a line beneath says how they were told apart.

- **The order of play can be sorted.** Press Game to sort the games by the winner's name, or Date to sort by when each was added. Press again to turn them round. The site remembers how you sorted, for every competition and for the lists of tournaments too, and a link beneath a list, Back to the usual order, forgets it.

- **Handicaps are shown.** Where a player has a handicap, it is after their name, with what they represent, as in Tim Murphy (4, Australia).

- **A competition says how many hoops its games are played to** where that is not the usual for its sport, as "Played to 14 hoops".

### The site

- **Your language.** The site is now in twelve languages: Afrikaans, Arabic (Egypt), Czech, English, German, Greek, Latvian, Norwegian, Portuguese, Spanish, Swedish and Welsh. You are shown the first language your browser asks for that the site has, or English if it has none. To choose another, use the list in the footer at the bottom of any page and press the button beside it. If you would like a language added, email <croquetscores@gmail.com>.

- **Light or dark.** Also in the footer: choose Light, Dark or System. System follows your phone or computer. The site remembers your choice on every page and every visit.

- **Which version you are on.** The footer now shows the version of the site you are looking at, such as v234. If you report a problem, please say which version it was.

- **Your data.** The page /data-deletion-policy says how to have what the site keeps about you deleted, what is deleted and what is kept.

### Open Source

The code is now open source, under the GNU Affero General Public License version 3 (AGPL-3.0). Anyone may read it, use it and change it, and anyone who runs a changed version as a website must share their changes under the same license.
