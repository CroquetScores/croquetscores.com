Feature: The shape of every page the public side serves

  Every page the public side serves is drawn in one shell: a green header
  with the site's name, its navigation and the account menu; an optional bar
  of the page's sections; what the page itself says, in a white panel; and a
  green footer with the donation, the links, the theme and the language. Error
  pages use it too, since a page that cannot be found is still a page of this
  site. The admin draws its own page, and borrows the header and the footer
  from here, so that there is one of each rather than a copy that drifts.

  The shell is given what it draws: who the reader is, the language they
  read in, the theme they chose and the website the page is served as are
  all decided before it is asked, and it reads no request itself. So these
  scenarios say each of those outright.

  What the shell's scripts do once a browser runs them, the pinching of the
  text, the menus closing when the page is pressed, the button that installs
  the site, is asked of the running site in a browser, in `specs/web/`. What
  is asked here is what the shell writes.

  Every scenario's words are English's, and the site is called
  "Croquet Scores" unless a scenario says otherwise.

  Rule: A page says what it is and which site it is on

    # The part that tells pages apart comes first, so that it is what a narrow
    # tab or a search result shows.
    Scenario: A page's title names the page before the site
      Given a page titled "Players"
      When the page is drawn
      Then the page's title is "Players — Croquet Scores"

    Scenario: The home page is the site, and says only that
      Given a page titled "Croquet Scores"
      When the page is drawn
      Then the page's title is "Croquet Scores"

    Scenario: A site served under another name calls itself that
      Given a page titled "Players"
      And the site is called "Gateball Scores"
      When the page is drawn
      Then the page's title is "Players — Gateball Scores"
      And the site's name in the header is "Gateball Scores"

    # Whatever a page is called is shown as the characters it is, and never
    # read as markup.
    Scenario: A title with markup in it is shown as written
      Given a page titled "<b>Fish</b> & Chips"
      When the page is drawn
      Then the page's title is "<b>Fish</b> & Chips — Croquet Scores"

    Scenario: A page with something of its own to say says it
      Given a page titled "Players"
      And the page says of itself "Every player of the season"
      When the page is drawn
      Then the page describes itself as "Every player of the season"

    # Left out, the page says what the site is, which is added as the page is
    # sent and not by the shell.
    Scenario: A page with nothing of its own to say describes nothing
      Given a page titled "Players"
      When the page is drawn
      Then the page has no description

  Rule: A page is in the reader's language and theme

    Scenario: A page is in the reader's language
      Given a page titled "Players"
      And the page is in Egyptian
      When the page is drawn
      Then the page's language is "ar-EG"

    Scenario: A page in a language written right to left is written right to left
      Given a page titled "Players"
      And the page is in Egyptian
      When the page is drawn
      Then the page is written right to left

    Scenario: A page in a language written left to right says nothing of its direction
      Given a page titled "Players"
      When the page is drawn
      Then the page says nothing of its direction

    Scenario Outline: A theme the reader chose is the page's
      Given a page titled "Players"
      And the reader has chosen the theme "<theme>"
      When the page is drawn
      Then the page's theme is "<theme>"

      Examples:
        | theme |
        | light |
        | dark  |

    # The machine decides, which the stylesheet asks it when the page names
    # no theme.
    Scenario: A reader who has chosen System leaves the theme to the machine
      Given a page titled "Players"
      And the reader has chosen the theme "system"
      When the page is drawn
      Then the page names no theme

  Rule: The head brings what every page is drawn with

    Scenario: A page is drawn with the site's stylesheet by its current address
      Given a page titled "Players"
      When the page is drawn
      Then the page is drawn with the site's stylesheet

    # A stylesheet the site serves, and not rules written into the page, which
    # the page's policy refuses (security_headers.feature). Linked after the
    # site's stylesheet, so that each of the page's own rules wins over the
    # site's for the same thing.
    Scenario: A page's own stylesheet is linked
      Given a page titled "Players"
      And the page has a stylesheet of its own at "/years-fitted/3.1a2b3c4d.css"
      When the page is drawn
      Then the page links the stylesheet "/years-fitted/3.1a2b3c4d.css"

    Scenario: A page's own stylesheet comes after the site's
      Given a page titled "Players"
      And the page has a stylesheet of its own at "/years-fitted/3.1a2b3c4d.css"
      When the page is drawn
      Then the page's own stylesheet comes after the site's stylesheet

    Scenario: A page's own stylesheet is not written into it
      Given a page titled "Players"
      And the page has a stylesheet of its own at "/years-fitted/3.1a2b3c4d.css"
      When the page is drawn
      Then the page has no rules written into it

    Scenario: A page with no stylesheet of its own links only the site's
      Given a page titled "Players"
      When the page is drawn
      Then the page links no stylesheet of its own

    # In the head, so that a page is never shown at one size and then moved to
    # the size the reader kept.
    Scenario: The size the reader keeps the text at is set before the page is shown
      Given a page titled "Players"
      When the page is drawn
      Then the head has the script that sizes the text

    Scenario: A page is counted by the web analytics
      Given a page titled "Players"
      When the page is drawn
      Then the page carries the web analytics

    Scenario: A page that cannot be used without scripting sends a reader without it away
      Given a page titled "New tournament"
      And the page sends a reader without scripting to "/java-script-required"
      When the page is drawn
      Then a reader without scripting is sent to "/java-script-required"

    Scenario: A page that can be used without scripting sends nobody away
      Given a page titled "Players"
      When the page is drawn
      Then a reader without scripting is sent nowhere

  Rule: What the page says is in the white panel, unless it brings its own frame

    Scenario: What the page says is in the panel
      Given a page titled "Players"
      And the page says "Every player of the season"
      When the page is drawn
      Then the panel says "Every player of the season"

    # A dialog brings its own frame, and a panel round it would be a frame
    # round a frame.
    Scenario: What a bare page says is on the page's own background
      Given a page titled "Sign In"
      And the page says "Sign in with your email address"
      And the page brings its own frame
      When the page is drawn
      Then the page has no panel
      And the content says "Sign in with your email address"

    # What a page says is its own markup, already escaped by the page.
    Scenario: What the page says is written in as it is
      Given a page titled "Players"
      And the page says "<em>Every</em> player"
      When the page is drawn
      Then the panel has emphasis on "Every"

  Rule: The header leads home, and names the tournament or the page it is on

    Scenario: The site's name leads home
      Given a page titled "Players"
      When the page is drawn
      Then the site's name in the header is "Croquet Scores"
      And the site's name in the header leads to "/"

    Scenario: The header offers a way past it to the content
      Given a page titled "Players"
      When the page is drawn
      Then the header's way past it says "Skip to content"
      And the header's way past it leads to "#content"

    Scenario: A tournament's page names the tournament beneath the site's name
      Given a page titled "Players"
      And the page is of the tournament "Spring Open" found at "2026/ac/spring-open"
      When the page is drawn
      Then the header names the tournament "Spring Open"
      And the tournament named in the header leads to "/2026/ac/spring-open"

    Scenario: A page of no tournament names none
      Given a page titled "Players"
      When the page is drawn
      Then the header names no tournament

    Scenario: A page of its own kind names itself beneath the site's name
      Given a page titled "Search"
      And the page is named "Search" leading to "/search"
      When the page is drawn
      Then the header names the page "Search"
      And the page named in the header leads to "/search"

    Scenario: A page with a header title shows it in the header
      Given a page titled "Players"
      And the page is headed "Alice Smith"
      When the page is drawn
      Then the header's title is "Alice Smith"

    Scenario: A page with no header title shows none
      Given a page titled "Players"
      When the page is drawn
      Then the header has no title

  Rule: A tournament's subtitle is on a strip beneath the header, drawn from Markdown

    # How the Markdown is drawn is markdown.feature's.
    Scenario: A tournament's subtitle is drawn from its Markdown
      Given a page titled "Players"
      And the page is of the tournament "Spring Open" found at "2026/ac/spring-open"
      And the tournament's subtitle is "Played **on grass**"
      When the page is drawn
      Then the subtitle says "Played on grass"
      And the subtitle has "on grass" in bold

    # A subtitle is kept with its markup taken out, and is drawn so that any
    # that was missed is shown and not run.
    Scenario: Markup in a subtitle is shown as written
      Given a page titled "Players"
      And the page is of the tournament "Spring Open" found at "2026/ac/spring-open"
      And the tournament's subtitle is "Played <script>alert(1)</script>"
      When the page is drawn
      Then the subtitle says "Played <script>alert(1)</script>"
      And the subtitle has no script

    Scenario: A tournament with no subtitle has no strip
      Given a page titled "Players"
      And the page is of the tournament "Spring Open" found at "2026/ac/spring-open"
      When the page is drawn
      Then the page has no subtitle

  Rule: The navigation offers what the reader can use

    Scenario: A reader not signed in is offered the way home first
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's first link is "Home"

    Scenario: A reader not signed in is offered this year's tournaments second
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's second link is "Tournaments"

    Scenario: A reader not signed in is offered the players third
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's third link is "Players"

    Scenario: A reader not signed in is offered help fourth
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's fourth link is "Help"

    Scenario: A reader not signed in is offered nothing else
      Given a page titled "Players"
      When the page is drawn
      Then the navigation offers 4 links

    # The admin shows nothing to a reader who is not signed in, so it is
    # offered only to one who is.
    Scenario: A reader signed in is offered the admin fifth
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the navigation's fifth link is "Admin"

    Scenario: A reader signed in is offered nothing else
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the navigation offers 5 links

    Scenario Outline: Each link leads where it says
      Given a page titled "Players"
      And this year is 2026
      And the reader is signed in
      When the page is drawn
      Then the navigation's link "<words>" leads to "<address>"

      Examples:
        | words       | address  |
        | Home        | /        |
        | Tournaments | /2026    |
        | Players     | /players |
        | Help        | /help    |
        | Admin       | /admin/  |

    Scenario: This year's tournaments are the year the page is drawn in
      Given a page titled "Players"
      And this year is 2027
      When the page is drawn
      Then the navigation's link "Tournaments" leads to "/2027"

    Scenario: This year's tournaments are marked on this year's page
      Given a page titled "2026"
      And this year is 2026
      And the page is "/2026" in the navigation
      When the page is drawn
      Then the navigation marks "Tournaments" as the page being read

    Scenario: This year's tournaments are not marked on another year's page
      Given a page titled "2025"
      And this year is 2026
      And the page is "/2025" in the navigation
      When the page is drawn
      Then the navigation does not mark "Tournaments" as the page being read
    # Its word stays in the link, hidden from the eye, so that a screen reader
    # still says it.
    Scenario: The way home is drawn as a house
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's link "Home" is drawn as a picture
      And the navigation's link "Home" says its words only to a screen reader

    Scenario: The other links are words
      Given a page titled "Players"
      When the page is drawn
      Then the navigation's link "Players" is not drawn as a picture

    Scenario: The page being read is marked
      Given a page titled "Players"
      And the page is "/players" in the navigation
      When the page is drawn
      Then the navigation marks "Players" as the page being read

    Scenario: A page not being read is not marked
      Given a page titled "Players"
      And the page is "/players" in the navigation
      When the page is drawn
      Then the navigation does not mark "Help" as the page being read

    Scenario: The navigation is in the reader's language
      Given a page titled "Spieler"
      And the page is in German
      When the page is drawn
      Then the navigation's fourth link is "Hilfe"

  Rule: The header has the site's search, which holds what was searched for

    Scenario: The header has the search
      Given a page titled "Players"
      When the page is drawn
      Then the header has the search
      And the search is empty

    Scenario: A page that answers a search holds what was searched for
      Given a page titled "Search"
      And the page answers a search for "Spring"
      When the page is drawn
      Then the search holds "Spring"

  Rule: A reader who is not signed in is offered the ways in

    Scenario Outline: The account menu offers each way in
      Given a page titled "Players"
      When the page is drawn
      Then the account menu offers "<words>" leading to "<address>"

      Examples:
        | words           | address                  |
        | Register        | /account/register        |
        | Sign In         | /account/sign-in         |
        | Forgot Password | /account/forgot-password |

    Scenario: The account menu offers nothing that belongs to an account
      Given a page titled "Players"
      When the page is drawn
      Then the account menu does not offer "Profile"
      And the account menu does not offer signing out

  Rule: A reader who is signed in is offered their own pages

    Scenario Outline: The account menu offers each of the account's pages
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the account menu offers "<words>" leading to "<address>"

      Examples:
        | words                | address                       |
        | Profile              | /account/profile              |
        | Change Password      | /account/change-password      |
        | Change Email Address | /account/change-email-address |
        | Change Name          | /account/change-name          |
        | API Keys             | /account/api-keys             |

    # A link can be put in a picture on another site and followed by a
    # reader's browser without their asking; a post from another site is
    # refused by the cross-site guard.
    Scenario: Signing out is a button that posts
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the account menu offers signing out by a button
      And signing out from the account menu posts to "/account/sign-out"

    Scenario: An account with a password is not offered setting one
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the account menu does not offer "Set Password"

    Scenario Outline: An account with no password is offered nothing that asks for one
      Given a page titled "Players"
      And the reader is signed in
      And the reader's account has no password
      When the page is drawn
      Then the account menu does not offer "<words>"

      Examples:
        | words                |
        | Change Password      |
        | Change Email Address |

    Scenario: An account with no password is offered setting one
      Given a page titled "Players"
      And the reader is signed in
      And the reader's account has no password
      When the page is drawn
      Then the account menu offers "Set Password" leading to "/account/set-password"

    Scenario Outline: The account menu offers no way in to a reader who is in
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the account menu does not offer "<words>"

      Examples:
        | words           |
        | Register        |
        | Sign In         |
        | Forgot Password |

    Scenario: The item for the page being read is marked
      Given a page titled "Profile"
      And the reader is signed in
      And the page is "/account/profile" in the navigation
      When the page is drawn
      Then the account menu marks "Profile" as the page being read
      And the account menu does not mark "Change Name" as the page being read

    # Where the navigation is behind its button, the account is the last
    # group in what the button opens, with the same items.
    Scenario: The navigation's button opens on the account too
      Given a page titled "Players"
      And the reader is signed in
      When the page is drawn
      Then the navigation's account group offers "Profile" leading to "/account/profile"
      And the navigation's account group offers signing out by a button
      And signing out from the navigation's account group posts to "/account/sign-out"

  Rule: A reader the site could not tell is offered nothing of an account

    # Either the ways in or an account's pages would be a claim about the
    # reader that the site cannot make.
    Scenario: There is no account menu
      Given a page titled "Players"
      And the site could not tell who the reader is
      When the page is drawn
      Then there is no account menu

    Scenario: The navigation's button has no account group
      Given a page titled "Players"
      And the site could not tell who the reader is
      When the page is drawn
      Then the navigation has no account group

  Rule: The section bar moves between the parts of what is being read

    Scenario: A page with sections offers each
      Given a page titled "Players"
      And the page has the section "Players" leading to "/2026/ac/spring-open/players"
      And the page has the section "Notes" leading to "/2026/ac/spring-open/notes"
      When the page is drawn
      Then the section bar offers "Players" leading to "/2026/ac/spring-open/players"
      And the section bar offers "Notes" leading to "/2026/ac/spring-open/notes"

    # By where it leads rather than what it says, since two sections can say
    # the same, as two tests between the same teams do.
    Scenario: The section being read is marked by where it leads
      Given a page titled "Players"
      And the page has the section "England v Wales" leading to "/2026/ac/spring-open/tests/1"
      And the page has the section "England v Wales" leading to "/2026/ac/spring-open/tests/2"
      And the section being read leads to "/2026/ac/spring-open/tests/2"
      When the page is drawn
      Then the section bar marks the section leading to "/2026/ac/spring-open/tests/2" as being read
      And the section bar does not mark the section leading to "/2026/ac/spring-open/tests/1" as being read

    Scenario: A competition's section is drawn as a tile
      Given a page titled "Players"
      And the page has the section "Championship" leading to "/2026/ac/spring-open/championship"
      And the section "Championship" is a competition
      When the page is drawn
      Then the section "Championship" is drawn as a tile

    Scenario: Any other section is not
      Given a page titled "Players"
      And the page has the section "Players" leading to "/2026/ac/spring-open/players"
      When the page is drawn
      Then the section "Players" is not drawn as a tile

    # Beside the link rather than in it, so that the link is named by its
    # words alone, as every section is.
    Scenario: A section holding something new is marked as new beside its link
      Given a page titled "Players"
      And the page has the section "Notes" leading to "/2026/ac/spring-open/notes"
      And the section "Notes" holds something new
      When the page is drawn
      Then the section "Notes" is marked as new
      And the section "Notes" is named "Notes"

    Scenario: A section holding nothing new is not marked
      Given a page titled "Players"
      And the page has the section "Notes" leading to "/2026/ac/spring-open/notes"
      When the page is drawn
      Then the section "Notes" is not marked as new

    Scenario: A page with no sections has no section bar
      Given a page titled "Players"
      When the page is drawn
      Then the page has no section bar

    Scenario: A page with an empty list of sections has no section bar
      Given a page titled "Players"
      And the page has no sections to move between
      When the page is drawn
      Then the page has no section bar

    # For a page whose bar is more than a row of sections.
    Scenario: A navigation of the page's own is drawn where the section bar is
      Given a page titled "Players"
      And the page has the section "Players" leading to "/2026/ac/spring-open/players"
      And the page has a navigation of its own
      When the page is drawn
      Then the page has its own navigation beneath the header
      And the page has no section bar

  Rule: Something new is marked by a red asterisk, said in words to a screen reader

    # A colour and a shape are not read out.
    Scenario: The mark is said in words
      When the mark of something new is drawn
      Then the mark says "new" to a screen reader

    Scenario: The mark is drawn as an asterisk
      When the mark of something new is drawn
      Then the mark is drawn as a picture hidden from a screen reader

    Scenario: The mark is in the reader's language
      Given the page is in German
      When the mark of something new is drawn
      Then the mark says "neu" to a screen reader

  Rule: A try website says on every page that it is a safe place to learn

    Scenario: A try website says so
      Given a page titled "Players"
      And the site is served as a try website
      When the page is drawn
      Then the page says "This is a safe place to learn Croquet Scores. Anything entered here may be removed at any time." in its banner

    Scenario: The banner is above the site bar
      Given a page titled "Players"
      And the site is served as a try website
      When the page is drawn
      Then the banner comes before the site bar

    Scenario: Any other website has no banner
      Given a page titled "Players"
      When the page is drawn
      Then the page has no banner

  Rule: The footer asks for a donation and says whose the site is

    Scenario: The footer asks for a donation
      Given a page titled "Players"
      When the page is drawn
      Then the footer says "Are you enjoying Croquet Scores? Please donate to help further development."
      And the footer has a button "Donate"

    # Not read from a clock: a year that moves on its own is a year nobody
    # decided.
    Scenario: The footer says whose the site is
      Given a page titled "Players"
      When the page is drawn
      Then the footer says "© Copyright 2012 – 2026, Tim Murphy"

  Rule: The footer says which version of the website the page came from

    Scenario: The footer carries the version
      Given a page titled "Players"
      And the site's version is 1234
      When the page is drawn
      Then the footer carries the version "v1234"

    Scenario: A site with no version says nothing of one
      Given a page titled "Players"
      And the site has no version
      When the page is drawn
      Then the footer carries no version

  Rule: The footer offers its links

    Scenario Outline: The footer offers each link
      Given a page titled "Players"
      When the page is drawn
      Then the footer offers "<words>" leading to "<address>"

      Examples:
        | words              | address                    |
        | Privacy            | /privacy                   |
        | Terms of use       | /terms-of-use              |
        | Add to home screen | /help/readers/home-screen  |

    Scenario: The link to report a bug writes to the administrator
      Given a page titled "Players"
      And the administrator's email address is "admin@example.com"
      When the page is drawn
      Then the link "Report a bug" writes to "admin@example.com"

    # The subject is the administrator's to read, and so not in the reader's
    # language.
    Scenario: The report's subject names the site and the version
      Given a page titled "Players"
      And the site's version is 1234
      When the page is drawn
      Then the subject of the link "Report a bug" is "Croquet Scores 1234 Bug"

    Scenario: A site with no version has no number in the subject
      Given a page titled "Players"
      And the site has no version
      When the page is drawn
      Then the subject of the link "Report a bug" is "Croquet Scores Bug"

    Scenario: The subject is the same in every language
      Given a page titled "Spieler"
      And the page is in German
      And the site's version is 1234
      When the page is drawn
      Then the subject of the link "Fehler melden" is "Croquet Scores 1234 Bug"

  Rule: The administrator's name in the copyright writes to them

    For a reader with a question that is not a bug. The subject, the site's
    name and the word Enquiry, is the administrator's to read, and so not in
    the reader's language.

    Scenario: The name in the copyright writes to the administrator
      Given a page titled "Players"
      And the administrator's email address is "admin@example.com"
      When the page is drawn
      Then the name "Tim Murphy" in the copyright writes to "admin@example.com"

    Scenario: The email's subject is an enquiry about the site
      Given a page titled "Players"
      When the page is drawn
      Then the name "Tim Murphy" in the copyright has the subject "Croquet Scores Enquiry"

    Scenario: The enquiry names the site as it is called
      Given a page titled "Players"
      And the site is called "Gateball Scores"
      When the page is drawn
      Then the name "Tim Murphy" in the copyright has the subject "Gateball Scores Enquiry"

    Scenario: The enquiry's subject is the same in every language
      Given a page titled "Spieler"
      And the page is in German
      When the page is drawn
      Then the name "Tim Murphy" in the copyright has the subject "Croquet Scores Enquiry"

    # The name alone does not say that following it opens an email.
    Scenario: The name says that it writes an email
      Given a page titled "Players"
      When the page is drawn
      Then the name "Tim Murphy" in the copyright is announced as "Send an email to Tim Murphy"

    Scenario: What the name says it does is in the reader's language
      Given a page titled "Spieler"
      And the page is in German
      When the page is drawn
      Then the name "Tim Murphy" in the copyright is announced as "E-Mail an Tim Murphy senden"

  Rule: The footer offers to install the site, except on a try website

    # Hidden until the browser says it can install the site, so that it is
    # never a button that does nothing; specs/web holds what shows it.
    Scenario: The footer has a button to install the site, hidden
      Given a page titled "Players"
      When the page is drawn
      Then the footer has a button "Install the site"
      And the button "Install the site" is hidden

    # What is entered on a try website may be removed at any time, and an
    # icon of it on a home screen would hold nothing that lasts.
    Scenario: A try website offers no button to install it
      Given a page titled "Players"
      And the site is served as a try website
      When the page is drawn
      Then the footer has no button "Install the site"

    Scenario: A try website offers no way to put it on a home screen
      Given a page titled "Players"
      And the site is served as a try website
      When the page is drawn
      Then the footer does not offer "Add to home screen"

  Rule: The footer offers the three themes, and returns the reader to the page

    Scenario Outline: The footer offers each theme
      Given a page titled "Players"
      When the page is drawn
      Then the footer offers the theme "<words>"

      Examples:
        | words  |
        | Light  |
        | Dark   |
        | System |

    Scenario: The theme in force is marked
      Given a page titled "Players"
      And the reader has chosen the theme "dark"
      When the page is drawn
      Then the theme "Dark" is marked as chosen
      And the theme "Light" is not marked as chosen

    Scenario: Choosing a theme returns the reader to the page
      Given a page titled "Players"
      And the page is found at "/players?year=2026"
      When the page is drawn
      Then choosing a theme returns the reader to "/players?year=2026"

  Rule: The footer offers the languages, each in its own name, where there is a choice

    Scenario: The footer offers a language by its own name
      Given a page titled "Players"
      When the page is drawn
      Then the footer offers the language "Deutsch"

    # The lang on each says so to a screen reader, and the dir to a browser
    # setting a name in another script.
    Scenario: A language is named in its own language
      Given a page titled "Players"
      When the page is drawn
      Then the language "Deutsch" is named in "de"
      And the language "Deutsch" is named left to right

    Scenario: A language written right to left is named right to left
      Given a page titled "Players"
      When the page is drawn
      Then the language "العربية (مصر)" is named right to left

    Scenario: The list opens on the language in force
      Given a page titled "Spieler"
      And the page is in German
      When the page is drawn
      Then the language chosen is "Deutsch"

    Scenario: Choosing a language returns the reader to the page
      Given a page titled "Players"
      And the page is found at "/players?year=2026"
      When the page is drawn
      Then choosing a language returns the reader to "/players?year=2026"

    Scenario: A site in one language offers no choice of language
      Given a page titled "Players"
      And the site offers English alone
      When the page is drawn
      Then the footer offers no choice of language

  Rule: The header and the footer can be drawn alone, as the admin draws them

    # The admin, a page of its own kind, has no search in its header.
    Scenario: A header drawn without the search has none
      Given a page titled "Admin"
      When the header is drawn alone without the search
      Then the header has no search
      And the site's name in the header is "Croquet Scores"

    Scenario: A footer drawn alone offers its links
      Given a page titled "Admin"
      When the footer is drawn alone
      Then the footer offers "Privacy" leading to "/privacy"

    Scenario: A footer drawn alone writes to the administrator from the name in the copyright
      Given a page titled "Admin"
      And the administrator's email address is "admin@example.com"
      When the footer is drawn alone
      Then the name "Tim Murphy" in the copyright writes to "admin@example.com"
