Feature: The site can be read in Egyptian Arabic

  The site is offered in Egyptian Arabic as well as English. How a reader comes
  to be spoken to in a language — the browser's word first, then their own
  choice — is `language.feature`'s, and is proved there with English and a test
  locale. This is about Egyptian itself: that the site offers it, that what it
  says in it is the whole of what it says in English, and that a page in it is
  laid out the way Arabic is read.

  What the catalogue holds is in `specs/rust/web-units/languages`, since it is
  read as a file; what the site does with it is asked of the running site,
  which offers every language it has.

  Rule: The site offers Egyptian

    The site as it runs offers every language it has, which is the only way to
    see that Egyptian is among them.

    @browser
    Scenario: A browser asking for Egyptian gets it
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar-EG"
      When the home page is opened
      Then the page is in "ar-EG"

    @browser
    Scenario: A browser asking for Arabic without a country gets Egyptian
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar"
      When the home page is opened
      Then the page is in "ar-EG"

    @browser
    Scenario: A browser asking for Arabic as another country writes it gets Egyptian
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar-SA"
      When the home page is opened
      Then the page is in "ar-EG"

    @browser
    Scenario: A browser asking for neither still gets English
      Given a viewport 1200 pixels wide
      And a browser that asks for "ga"
      When the home page is opened
      Then the page is in "en"

    @browser
    Scenario: The site's bars are in Egyptian
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar-EG"
      When the home page is opened
      Then the link "المساعدة" is visible

    @browser
    Scenario: The footer offers Egyptian by its own name
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the language "ar-EG" is offered as "العربية (مصر)"

    @browser
    Scenario: Choosing Egyptian
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      And the home page is open
      When the language "ar-EG" is chosen
      Then the page is in "ar-EG"

  Rule: Egyptian is written from right to left

    Arabic reads right to left, so a page in it says so. Without that, the
    browser lays the page out from left to right and sets the punctuation of an
    Arabic sentence on the wrong end of it, so everything on the page comes out
    reversed.

    @browser
    Scenario: A page in Egyptian reads from right to left
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar-EG"
      When the home page is opened
      Then the page reads from right to left

    @browser
    Scenario: The list of languages says which way Egyptian is read
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the language "ar-EG" is offered reading from right to left

    @browser
    Scenario: The list of languages says which way English is read
      Given a viewport 1200 pixels wide
      And a browser that asks for "ar-EG"
      When the home page is opened
      Then the language "en" is offered reading from left to right

    @browser
    Scenario: A page in English reads from left to right
      Given a viewport 1200 pixels wide
      And a browser that asks for "en"
      When the home page is opened
      Then the page reads from left to right
