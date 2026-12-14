Feature: The site can be read in Spanish

  The site is offered in Spanish as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Spanish itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  Only the catalogue is here, which is read as a file. What the site does with
  it is asked of the running site, in `specs/web/languages/spanish`.

  Rule: Spanish has words for everything English has

    A word missing from the Spanish catalogue is said in English instead, so a
    page with one missing would be half in each language and nothing would
    fail. So the Spanish catalogue is held to the English one: the same
    entries, and in each, the same things filled in — a site's name, a link,
    an email address — since a Spanish entry that dropped one would send a
    reader an email with no link in it.

    Scenario: Every English entry has a Spanish one
      Given the English catalogue
      And the Spanish catalogue
      Then every entry in English has one in Spanish

    Scenario: Spanish has no entry English does not
      Given the English catalogue
      And the Spanish catalogue
      Then every entry in Spanish has one in English

    Scenario: Each Spanish entry fills in what its English one does
      Given the English catalogue
      And the Spanish catalogue
      Then every entry in Spanish fills in the same things as its English one

