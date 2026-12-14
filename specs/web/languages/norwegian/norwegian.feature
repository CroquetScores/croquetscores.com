Feature: The site can be read in Norwegian

  The site is offered in Norwegian as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Norwegian itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  What the catalogue holds is in `specs/rust/web-units/languages`, since it is
  read as a file; what the site does with it is asked of the running site,
  which offers every language it has.

  Rule: The site offers Norwegian

    The site as it runs offers every language it has, which is the only way to
    see that Norwegian is among them.

    @browser
    Scenario: A browser asking for Norwegian gets it
      Given a viewport 1200 pixels wide
      And a browser that asks for "nb"
      When the home page is opened
      Then the page is in "nb"

    @browser
    Scenario: A regional form of Norwegian gets Norwegian
      Given a viewport 1200 pixels wide
      And a browser that asks for "nb-NO"
      When the home page is opened
      Then the page is in "nb"

    @browser
    Scenario: A browser asking for neither still gets English
      Given a viewport 1200 pixels wide
      And a browser that asks for "ga"
      When the home page is opened
      Then the page is in "en"

    @browser
    Scenario: The site's bars are in Norwegian
      Given a viewport 1200 pixels wide
      And a browser that asks for "nb"
      When the home page is opened
      Then the link "Hjelp" is visible

    @browser
    Scenario: The footer offers Norwegian by its own name
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the language "nb" is offered as "Norsk bokmål"

    @browser
    Scenario: Choosing Norwegian
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      And the home page is open
      When the language "nb" is chosen
      Then the page is in "nb"
