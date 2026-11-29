Feature: The site can be read in Czech

  The site is offered in Czech as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Czech itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  Only the catalogue is here, which is read as a file. What the site does with
  it is asked of the running site, in `specs/web/languages/czech`.

  Rule: Czech has words for everything English has

    A word missing from the Czech catalogue is said in English instead, so a
    page with one missing would be half in each language and nothing would
    fail. So the Czech catalogue is held to the English one: the same
    entries, and in each, the same things filled in — a site's name, a link,
    an email address — since a Czech entry that dropped one would send a
    reader an email with no link in it.

    Scenario: Every English entry has a Czech one
      Given the English catalogue
      And the Czech catalogue
      Then every entry in English has one in Czech

    Scenario: Czech has no entry English does not
      Given the English catalogue
      And the Czech catalogue
      Then every entry in Czech has one in English

    Scenario: Each Czech entry fills in what its English one does
      Given the English catalogue
      And the Czech catalogue
      Then every entry in Czech fills in the same things as its English one

