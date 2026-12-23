@browser
Feature: The admin is served as the site it belongs to

  The admin is a single-page application whose page is built once, ahead of
  time, and was sent as it was built. So it could say nothing that is only
  known once a request has come in: it called the site Croquet Scores whatever
  website it was for, it carried no banner on a try website, and it
  took the machine's word on light or dark over the reader's own. Each of
  those is something every page a reader is served says, because the server
  says it into the page as it sends it (`language.feature`, `layout.feature`,
  `theme.feature`). The admin's page is now said into the same way, so the
  three are settled together by one change to how the admin is served rather
  than by three.

  What the admin says is held to the same words as the pages it sits beside:
  the site's name as the website names it, and the try website's banner in the
  reader's language. The admin's own words are held to the reader's language
  as well, and how they reach it is a rule of its own below.

  Scripting is off, as it is for every @browser scenario, except where what is
  looked at is drawn by the admin itself. Everything else here is on the page
  before a script runs, and is looked at with none, so that a scenario cannot
  pass on something the application drew after the server failed to.

  Nothing in the admin is shown to a reader who is not signed in, who is sent
  to sign in first (`admin/(home)/tournaments/`). So every scenario here has a
  reader signed in: the sign in page wears the same header and footer, and a
  scenario looking at them there would pass without the admin being opened at
  all.

  Background:
    Given a reader signed in as "someone@example.com"

  Rule: The admin calls the site by the name its website gives it

    Scenario: The admin's tab names the site
      Given a viewport 1200 pixels wide
      And a site served as "gateballscores.com"
      When the admin is opened
      Then the tab names the site "Gateball Scores"

    Scenario: The admin's bar names the site
      Given a viewport 1200 pixels wide
      And a site served as "gateballscores.com"
      When the admin is opened
      Then the header names the site "Gateball Scores"

  Rule: The admin is set in the public pages' own header and footer

    The admin drew a header of its own, under a name the stylesheet had
    stopped styling as a bar, and a footer that was the theme choice alone. It
    read as another site rather than as part of the one a reader had come
    from. The server now says the public pages' own header and footer into the
    admin's page as it sends it: the same navigation, the same account menu,
    the same Donate button, plea and copyright line, drawn by the same code, so
    that there is one of each rather than a copy of each that drifts. They are
    on the page before a script runs, and what the admin draws is what goes
    between them, in a white panel on the light green page (`docs/LAYOUT.md`).

    Scenario: The admin's header offers the public pages' navigation
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the link "Home" is visible
      And the link "Help" is visible
      And the link "Admin" is visible

    Scenario: On a narrow screen the admin's header has the house in the bar
      Given a viewport 375 pixels wide
      When the admin is opened
      Then the house in the bar is visible

    Scenario: The admin's navigation marks the admin as the page being read
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the link "Admin" is marked as the page being read

    Scenario: The admin's navigation marks the admin from any of its pages
      Given a viewport 1200 pixels wide
      When the admin for 2025 is opened
      Then the link "Admin" is marked as the page being read

    Scenario: The admin's navigation marks the admin on black
      Given a viewport 1200 pixels wide
      And a machine that prefers light
      When the admin is opened
      Then the link "Admin" is on black

    Scenario: The admin's navigation does not underline the admin
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the link "Admin" is not underlined

    Scenario: The admin's header ends in the account menu
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the last item in the header navigation is the account menu

    Scenario: The admin's account menu knows who is reading
      Given a viewport 1200 pixels wide
      And an account for "someone@example.com", confirmed
      And a reader signed in as "someone@example.com"
      When the admin is opened
      And the account menu is pressed
      Then the menu offers a button to sign out

    Scenario: The admin's navigation is behind the menu on a phone
      Given a viewport 375 pixels wide
      When the admin is opened
      Then the menu button is visible
      And the link "Help" is not visible

    Scenario: The admin's footer carries the plea
      Given a viewport 1200 pixels wide
      And a site served as "gateballscores.com"
      When the admin is opened
      Then the plea names the site "Gateball Scores"

    Scenario: The admin's header is in the reader's language
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the header is in the test locale

    Scenario: The admin's footer is in the reader's language
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the footer is in the test locale

    Scenario: The admin's content is set in a panel
      Given a viewport 1200 pixels wide
      And a browser that runs scripts
      When the admin is opened
      Then the site name starts at the same left edge as the text in the panel

    Scenario: The admin's footer is at the foot of the window
      Given a viewport 1200 pixels wide
      And a browser that runs scripts
      When the admin is opened
      Then the footer reaches the bottom of the window

  Rule: The admin of a try website says so

    A reader who has come to the admin of a try website is no less in need of
    knowing where they are than one reading any other of its pages: what they
    set up there may be cleared away at any time (`layout.feature`).

    Scenario: The admin of a try website carries its banner
      Given a viewport 1200 pixels wide
      And a site served as "try.croquetscores.com"
      When the admin is opened
      Then the page carries the try website's banner

    Scenario: The admin of any other website does not
      Given a viewport 1200 pixels wide
      And a site served as "croquetscores.com"
      When the admin is opened
      Then the page carries no try website's banner

    Scenario: The admin's banner is in the reader's language
      Given a viewport 1200 pixels wide
      And a site served as "try.croquetscores.com"
      And a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the try website's banner is in the test locale

  Rule: The admin's own words are in the reader's language

    The admin draws its own words in the browser once the page has arrived,
    so it cannot look them up in a catalogue as a page drawn by the server
    does, and it was written in English while that was so. The server now says
    them into the page as it sends it, as it says the header and the footer:
    every word the admin has, in the reader's language. So the admin reads its
    words from the page it is on and asks for nothing more, and a language
    added to the site by a catalogue is added to the admin by the same one.

    Its words are its own and the refusals it passes on, which are keyed by
    their codes as every form's are, so that a refusal is said the same way
    wherever it is said. What it shows of a tournament is said by the page
    that shows it (`admin/(home)/tournaments/`, `new.feature`, `edit.feature`).

    The tab names the site as well as the admin, and the site's name is nobody's
    language, so it is the admin's own word in the tab that is looked at.

    Scenario: The admin's tab is in the reader's language
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the admin is opened
      Then the tab names the admin in the test locale

    Scenario: A screen the admin does not have yet is in the reader's language
      Given a viewport 1200 pixels wide
      And a browser that runs scripts
      And a browser that asks for "en-XA"
      When the page at "/admin/2026/ac/spring-open/competitions" is opened
      Then every word in the admin's content is in the test locale

  Rule: The admin takes the reader at their word on light or dark

    The choice is kept in a cookie only the server can read, and is kept that
    way on purpose (`theme.feature`), so the admin cannot read it for itself
    and is not made to. The server says it into the admin's page as it does
    into every other, which also means the admin is never drawn once in the
    machine's colours and then again in the reader's.

    @postgres
    Scenario: Wanting dark on a machine that prefers light
      Given a viewport 1200 pixels wide
      And a machine that prefers light
      And the home page is open
      And the theme "Dark" is chosen
      When the admin is opened
      Then the page is dark

    @postgres
    Scenario: Wanting light on a machine that prefers dark
      Given a viewport 1200 pixels wide
      And a machine that prefers dark
      And the home page is open
      And the theme "Light" is chosen
      When the admin is opened
      Then the page is light

    Scenario: A reader who has chosen nothing gets what their machine asks for
      Given a viewport 1200 pixels wide
      And a machine that prefers dark
      When the admin is opened
      Then the page is dark

  Rule: The admin offers the choice of light or dark itself

    A reader who wants the admin dark should not have to leave it for a public
    page to say so. The admin offers the same choice the public pages do, in
    the same words and made the same way, so that there is one choice rather
    than two that could come to disagree: made in the admin, it holds on the
    public pages, as one made there holds here. Like the choice on a public
    page it is made with scripting off, and brings the reader back to where
    they made it.

    Scenario: Wanting dark in the admin on a machine that prefers light
      Given a viewport 1200 pixels wide
      And a machine that prefers light
      And the admin is open
      When the theme "Dark" is chosen
      Then the page is dark

    Scenario: Wanting light in the admin on a machine that prefers dark
      Given a viewport 1200 pixels wide
      And a machine that prefers dark
      And the admin is open
      When the theme "Light" is chosen
      Then the page is light

    Scenario: The choice brings the reader back to the admin
      Given a viewport 1200 pixels wide
      And the admin is open
      When the theme "Dark" is chosen
      Then the admin is shown

    Scenario: The admin says which theme is in force when nothing has been chosen
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the theme "System" is the one in force

    Scenario: The admin says which theme is in force once one has been chosen
      Given a viewport 1200 pixels wide
      And the admin is open
      When the theme "Light" is chosen
      Then the theme "Light" is the one in force

    @postgres
    Scenario: A choice made in the admin holds on the public pages
      Given a viewport 1200 pixels wide
      And a machine that prefers light
      And the admin is open
      And the theme "Dark" is chosen
      When the home page is opened
      Then the page is dark

    Scenario: The choice is in the reader's language
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the theme choice is in the test locale

    Scenario: The choice can be made with a thumb
      Given a viewport 375 pixels wide
      When the admin is opened
      Then the theme button "Light" is at least 44 pixels tall
      And the theme button "Light" is at least 44 pixels wide
