Feature: The site can be read in Czech

  The site is offered in Czech as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Czech itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  What the catalogue holds is in `specs/rust/web-units/languages`, since it is
  read as a file; what the site does with it is asked of the running site,
  which offers every language it has.

  Rule: The site offers Czech

    The site as it runs offers every language it has, which is the only way to
    see that Czech is among them.

    @browser
    Scenario: A browser asking for Czech gets it
      Given a viewport 1200 pixels wide
      And a browser that asks for "cs"
      When the home page is opened
      Then the page is in "cs"

    @browser
    Scenario: A regional form of Czech gets Czech
      Given a viewport 1200 pixels wide
      And a browser that asks for "cs-CZ"
      When the home page is opened
      Then the page is in "cs"

    @browser
    Scenario: A browser asking for neither still gets English
      Given a viewport 1200 pixels wide
      And a browser that asks for "ga"
      When the home page is opened
      Then the page is in "en"

    @browser
    Scenario: The site's bars are in Czech
      Given a viewport 1200 pixels wide
      And a browser that asks for "cs"
      When the home page is opened
      Then the link "Nápověda" is visible

    @browser
    Scenario: The footer offers Czech by its own name
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the language "cs" is offered as "Čeština"

    @browser
    Scenario: Choosing Czech
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      And the home page is open
      When the language "cs" is chosen
      Then the page is in "cs"
