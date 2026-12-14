Feature: The site can be read in Portuguese

  The site is offered in Portuguese as well as English. How a reader comes to be
  spoken to in a language — the browser's word first, then their own choice —
  is `language.feature`'s, and is proved there with English and a test locale.
  This is about Portuguese itself: that the site offers it, and that what it says
  in it is the whole of what it says in English.

  Only the catalogue is here, which is read as a file. What the site does with
  it is asked of the running site, in `specs/web/languages/portuguese`.

  Rule: Portuguese has words for everything English has

    A word missing from the Portuguese catalogue is said in English instead, so a
    page with one missing would be half in each language and nothing would
    fail. So the Portuguese catalogue is held to the English one: the same
    entries, and in each, the same things filled in — a site's name, a link,
    an email address — since an entry in Portuguese that dropped one would send a
    reader an email with no link in it.

    Scenario: Every English entry has a Portuguese one
      Given the English catalogue
      And the Portuguese catalogue
      Then every entry in English has one in Portuguese

    Scenario: Portuguese has no entry English does not
      Given the English catalogue
      And the Portuguese catalogue
      Then every entry in Portuguese has one in English

    Scenario: Each Portuguese entry fills in what its English one does
      Given the English catalogue
      And the Portuguese catalogue
      Then every entry in Portuguese fills in the same things as its English one

