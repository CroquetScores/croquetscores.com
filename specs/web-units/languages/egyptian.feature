Feature: The site can be read in Egyptian Arabic

  The site is offered in Egyptian Arabic as well as English. How a reader comes
  to be spoken to in a language — the browser's word first, then their own
  choice — is `language.feature`'s, and is proved there with English and a test
  locale. This is about Egyptian itself: that the site offers it, that what it
  says in it is the whole of what it says in English, and that a page in it is
  laid out the way Arabic is read.

  Only the catalogue is here, which is read as a file. What the site does with
  it is asked of the running site, in `specs/web/languages/egyptian`.

  Rule: Egyptian has words for everything English has

    A word missing from the Egyptian catalogue is said in English instead, so a
    page with one missing would be half in each language and nothing would
    fail. So the Egyptian catalogue is held to the English one: the same
    entries, and in each, the same things filled in — a site's name, a link, an
    email address — since an Egyptian entry that dropped one would send a
    reader an email with no link in it.

    Scenario: Every English entry has an Egyptian one
      Given the English catalogue
      And the Egyptian catalogue
      Then every entry in English has one in Egyptian

    Scenario: Egyptian has no entry English does not
      Given the English catalogue
      And the Egyptian catalogue
      Then every entry in Egyptian has one in English

    Scenario: Each Egyptian entry fills in what its English one does
      Given the English catalogue
      And the Egyptian catalogue
      Then every entry in Egyptian fills in the same things as its English one

