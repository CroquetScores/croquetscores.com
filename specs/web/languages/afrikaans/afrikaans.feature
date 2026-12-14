Feature: The site can be read in Afrikaans

  The site is offered in Afrikaans as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Afrikaans itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  What the catalogue holds is in `specs/rust/web-units/languages`, since it is
  read as a file; what the site does with it is asked of the running site,
  which offers every language it has.

  Rule: The site offers Afrikaans

    The site as it runs offers every language it has, which is the only way to
    see that Afrikaans is among them.

    @browser
    Scenario: A browser asking for Afrikaans gets it
      Given a viewport 1200 pixels wide
      And a browser that asks for "af"
      When the home page is opened
      Then the page is in "af"

    @browser
    Scenario: A regional form of Afrikaans gets Afrikaans
      Given a viewport 1200 pixels wide
      And a browser that asks for "af-ZA"
      When the home page is opened
      Then the page is in "af"

    @browser
    Scenario: A browser asking for a language the site lacks still gets English
      Given a viewport 1200 pixels wide
      And a browser that asks for "ga"
      When the home page is opened
      Then the page is in "en"

    @browser
    Scenario: The site's bars are in Afrikaans
      Given a viewport 1200 pixels wide
      And a browser that asks for "af"
      When the home page is opened
      Then the link "Hulp" is visible

    @browser
    Scenario: The footer offers Afrikaans by its own name
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the language "af" is offered as "Afrikaans"

    @browser
    Scenario: Choosing Afrikaans
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      And the home page is open
      When the language "af" is chosen
      Then the page is in "af"
