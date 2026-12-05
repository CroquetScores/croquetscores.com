Feature: The language and the theme a request is answered in

  Every page is drawn in a language and a theme, and a page that has gone
  wrong is drawn in them too. Both are read from the request as it arrives,
  rather than by each page that asks, so that a page and whatever answers its
  failure cannot come to disagree about them.

  Which language is the browser's to say until the reader says otherwise. A
  browser lists the languages its reader reads, best first, and the reader
  gets the first of them the site offers, or the site's first language where
  it offers none of them. A language chosen in the footer is kept in a cookie
  and outranks the browser, as the theme's choice does. Choosing, and keeping
  the choice, are asked elsewhere; what is asked here is what a request is
  read as.

  These scenarios offer languages of their own choosing, from the tags of the
  site's catalogues, so that what is asked does not hang on which languages
  the site happens to offer today.

  The two are here together, rather than the theme beside what
  `theme.feature` says of where a reader is sent back to, because both are read
  from the request the same way and asked of it by the same pages.

  The browser's own end to end, a page in the language it asked for, is asked
  of the running site in `language.feature`.

  Background:
    Given the site offers "en"
    And the site offers "de"
    And the site offers "cy"
    And the site offers "ar-EG"

  Rule: A language the reader chose outranks the browser

    Scenario: A reader who chose a language is spoken to in it
      Given the reader has chosen the language "de"
      And the browser asks for "cy"
      When a reader asks for a page
      Then the page is in "de"

    Scenario: A choice of a language the site does not offer is passed over
      Given the reader has chosen the language "fr"
      And the browser asks for "cy"
      When a reader asks for a page
      Then the page is in "cy"

    # The site writes the cookie only with the tag of a language it offers, so
    # a cookie naming a form of one was not chosen here, and is not read as
    # though it were.
    Scenario: A choice is read by the language's own tag and not by a form of it
      Given the reader has chosen the language "de-AT"
      When a reader asks for a page
      Then the page is in "en"

  Rule: Otherwise the browser decides, among the languages the site offers

    Scenario: A browser asking for a language the site offers gets it
      Given the browser asks for "de"
      When a reader asks for a page
      Then the page is in "de"

    Scenario: A browser asking for a language the site does not offer gets the site's first
      Given the browser asks for "fr"
      When a reader asks for a page
      Then the page is in "en"

    Scenario: A browser asking for no language gets the site's first
      When a reader asks for a page
      Then the page is in "en"

    # A browser that will take anything has asked for nothing in particular.
    Scenario: A browser that will take any language gets the site's first
      Given the browser asks for any language
      When a reader asks for a page
      Then the page is in "en"

    Scenario: The most wanted language the site offers is the one given
      Given the browser asks for "fr"
      And the browser asks for "en" with a weight of 0.5
      And the browser asks for "cy" with a weight of 0.8
      When a reader asks for a page
      Then the page is in "cy"

    Scenario: Among languages wanted as much as each other, the browser's order is kept
      Given the browser asks for "cy" with a weight of 0.5
      And the browser asks for "de" with a weight of 0.5
      When a reader asks for a page
      Then the page is in "cy"

    Scenario: A language the browser gives no weight is not wanted at all
      Given the browser asks for "de" with a weight of 0
      And the browser asks for "cy" with a weight of 0.1
      When a reader asks for a page
      Then the page is in "cy"

    # A weight nobody can read says nothing for the language, so it is given
    # none rather than guessed at.
    Scenario Outline: A language whose weight reads "<weight>" is not wanted
      Given the browser asks for "de" with the weight "<weight>"
      And the browser asks for "cy" with a weight of 0.1
      When a reader asks for a page
      Then the page is in "cy"

      Examples:
        | weight |
        | lots   |
        | inf    |
        | NaN    |
        | -1     |

    Scenario: A language asked for beside one written beyond plain ASCII is found
      Given the browser asks for "x-café"
      And the browser asks for "de" with a weight of 0.5
      When a reader asks for a page
      Then the page is in "de"

    Scenario: A tag is read whatever its case
      Given the browser asks for "DE"
      When a reader asks for a page
      Then the page is in "de"

    Scenario: A regional form of a language the site offers gets that language
      Given the browser asks for "de-AT"
      And the browser asks for "cy" with a weight of 0.5
      When a reader asks for a page
      Then the page is in "de"

    # The reader asked for the language, and one country's form of it is
    # nearer than the site's first.
    Scenario: A language the site offers only in one country's form gets that form
      Given the browser asks for "ar"
      When a reader asks for a page
      Then the page is in "ar-EG"

    Scenario: Another country's form of a language gets the form the site offers
      Given the browser asks for "ar-SA"
      And the browser asks for "en" with a weight of 0.5
      When a reader asks for a page
      Then the page is in "ar-EG"

  Rule: The reader's choices are found among their other cookies

    A browser sends every cookie a reader has for the site together, and one
    the site did not write may be written in letters beyond plain ASCII. That
    is no reason to lose the ones the site did write.

    Scenario: A language chosen beside a cookie of another's is found
      Given the reader carries a cookie "note" saying "café"
      And the reader has chosen the language "de"
      When a reader asks for a page
      Then the page is in "de"

    Scenario: A theme chosen beside a cookie of another's is found
      Given the reader carries a cookie "note" saying "café"
      And the reader has chosen the theme "dark"
      When a reader asks for a page
      Then the page is in the theme "dark"

  Rule: The theme is the one the reader chose, or the reader's machine's

    A theme that has not been chosen is left to the reader's machine, and so
    is one nobody can make sense of: a preference nobody can read is not a
    preference.

    Scenario Outline: A reader who chose "<chosen>" is shown "<shown>"
      Given the reader has chosen the theme "<chosen>"
      When a reader asks for a page
      Then the page is in the theme "<shown>"

      Examples:
        | chosen | shown  |
        | light  | light  |
        | dark   | dark   |
        | system | system |
        | purple | system |

    Scenario: A reader who chose no theme is left to their machine's
      When a reader asks for a page
      Then the page is in the theme "system"

  Rule: The answer says what the request was read as

    What answers a failure with a page is laid outside the pages, and sees the
    answer rather than the request, yet draws its page in the reader's
    language and theme.

    Scenario: The answer says the language the request was answered in
      Given the browser asks for "cy"
      When a reader asks for a page
      Then the answer says it is in "cy"

    Scenario: The answer says the theme the request was answered in
      Given the reader has chosen the theme "dark"
      When a reader asks for a page
      Then the answer says it is in the theme "dark"
