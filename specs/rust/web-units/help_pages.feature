Feature: Help written in markdown becomes pages of the site

  The help is written as markdown in docs/help, one folder for each language,
  and is read on the site as pages. Each page names the others by the file
  they are written in, and shows its pictures by where they sit among the
  files, because that is how it reads where it is written. On the site neither
  means anything, so each is turned into where the page or the picture is
  found.

  The pictures are kept once, among the English pages, and the other languages
  point at them there. They are found at one place whatever language the page
  is in.

  Only how markdown is turned into a page is here. What the help of each
  language holds is asked of the running site, in `specs/web/common/help-pages`.

  Rule: A page is turned into the words and headings it was written with

    Scenario: A heading stays a heading
      Given help page "# Players"
      When the help page is converted
      Then the page has the heading "Players"

    Scenario: The title of a page is its first heading
      Given help page "# Players" followed by "## Adding a player"
      When the help page is converted
      Then the title of the page is "Players"

    Scenario: A page that begins with a lesser heading is called by it
      Given help page "## Adding a player"
      When the help page is converted
      Then the title of the page is "Adding a player"

    Scenario: A tag written in the markdown is shown as written
      Given help page "A <script>alert(1)</script> in the text"
      When the help page is converted
      Then the page has no script

  Rule: A heading can be given a bookmark, so that an address leads straight to it

    The bookmark is written at the end of the heading, in braces, and is the
    same in every language, since the heading's own words are translated and a
    link to it must not depend on them. The braces are not shown.

    Scenario: A heading written with a bookmark has it
      Given help page "## Adding many {#adding-many}"
      When the help page is converted
      Then the heading "Adding many" has the bookmark "adding-many"

    Scenario: The bookmark is not shown in the heading
      Given help page "## Adding many {#adding-many}"
      When the help page is converted
      Then the page has the heading "Adding many"

    Scenario: A heading written with no bookmark has none
      Given help page "## Adding many"
      When the help page is converted
      Then the heading "Adding many" has no bookmark

    Scenario: Words in braces that are not a bookmark are shown as written
      Given help page "## Adding many {not a bookmark}"
      When the help page is converted
      Then the page has the heading "Adding many {not a bookmark}"

  Rule: A link to another page is turned into where that page is found

    Scenario: A link to a page beside it
      Given help page "[Players](players.md)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page links to "/help/tournament-managers/standard-tournament/players"

    Scenario: A link to the index of a folder
      Given help page "[Managers](../index.md)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page links to "/help/tournament-managers"

    Scenario: A link to the first page of the help
      Given help page "[Help](../../index.md)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page links to "/help"

    Scenario: A link to another part of the site is left alone
      Given help page "[here](/account/register)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page links to "/account/register"

  Rule: A picture is turned into where the one copy of it is found

    Scenario: A picture beside an English page
      Given help page "![Scores](images/scores.png)" at "tournament-managers/standard-tournament/scores.md"
      When the help page is converted
      Then the page shows the picture "/help/images/tournament-managers/standard-tournament/scores.png"

    Scenario: A picture reached from a page in another language
      Given help page "![Scores](../../../english/tournament-managers/standard-tournament/images/scores.png)" at "tournament-managers/standard-tournament/scores.md"
      When the help page is converted
      Then the page shows the picture "/help/images/tournament-managers/standard-tournament/scores.png"

  Rule: A page lists the pages it links to, so that the build can find any that are not there

    Scenario: A link to a page beside it is listed by the page's name
      Given help page "[Players](players.md)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page lists a link to "tournament-managers/standard-tournament/players"

    Scenario: A link to the first page of the help is listed as the first page
      Given help page "[Help](../../index.md)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page lists a link to the first page

    Scenario: A link to a bookmark on another page is listed by the page's name
      Given help page "[Many](players.md#adding-many)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page lists a link to "tournament-managers/standard-tournament/players"

    Scenario: A link to another part of the site is not listed
      Given help page "[here](/account/register)" at "tournament-managers/standard-tournament/index.md"
      When the help page is converted
      Then the page lists no links

    Scenario: A link to another site is not listed
      Given help page "[Croquet](https://croquet.org.uk)"
      When the help page is converted
      Then the page lists no links

  Rule: A page lists the pictures it shows, so that the build can find any that are not there

    Scenario: A picture beside an English page is listed by its name
      Given help page "![Scores](images/scores.png)" at "tournament-managers/standard-tournament/scores.md"
      When the help page is converted
      Then the page lists the picture "tournament-managers/standard-tournament/scores.png"

    Scenario: A picture reached from a page in another language is listed by the same name
      Given help page "![Scores](../../../english/tournament-managers/standard-tournament/images/scores.png)" at "tournament-managers/standard-tournament/scores.md"
      When the help page is converted
      Then the page lists the picture "tournament-managers/standard-tournament/scores.png"

  Rule: A page of what's new says when it was released, by a second level heading

    The date is read from a heading rather than from a line of its own, so
    that it is on the page for a reader as well as for the alert: the page
    says what it is, and the alert goes by what the page says.

    Scenario: A page with a heading "Released" and a date says it was released then
      Given help page "# What's new" followed by "## Released 2026-10-13"
      When the help page is converted
      Then the page says it was released on "2026-10-13"

    Scenario: A page with no such heading does not say
      Given help page "# What's new" followed by "## Players"
      When the help page is converted
      Then the page does not say when it was released

    Scenario: A first level heading does not say
      Given help page "# Released 2026-10-13"
      When the help page is converted
      Then the page does not say when it was released

    Scenario: A heading with words after the date does not say
      Given help page "## Released 2026-10-13 at last"
      When the help page is converted
      Then the page does not say when it was released

  Rule: A page gives up its headings and its words as plain text, for the help to be searched

    A search reads words, not markup, so what is searched is taken from the
    page as it was written and not from the HTML made of it, in which a
    picture's address and a link's would be words too.

    Scenario: The headings of a page are listed in order
      Given help page "# Players" followed by "## Adding a player"
      When the help page is converted
      Then the first heading listed is "Players"
      And the second heading listed is "Adding a player"

    Scenario: The bookmark of a heading is not one of its words
      Given help page "## Adding many {#adding-many}"
      When the help page is converted
      Then the first heading listed is "Adding many"

    Scenario: A paragraph is given as the words it says
      Given help page "Add a **player** to the [tournament](players.md)."
      When the help page is converted
      Then the text of the page is "Add a player to the tournament."

    Scenario: The words of a fenced block of code are words of the page
      Given help page "```" followed by "set-this"
      When the help page is converted
      Then the text of the page says "set-this"

    Scenario: The words of an indented block of code are words of the page
      Given help page "    set-this"
      When the help page is converted
      Then the text of the page says "set-this"

    Scenario: The address of a picture is not a word of the page
      Given help page "![The players tab](images/players-tab.png)"
      When the help page is converted
      Then the text of the page does not say "players-tab.png"

