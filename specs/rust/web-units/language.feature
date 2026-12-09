@browser
Feature: A reader is spoken to in their own language

  The site is written to be read in more than one language. Every word a page
  shows comes from a catalogue for the reader's language, looked up by what the
  word is for, rather than being written into the page; so a page can be put
  into another language by adding a catalogue, and by nothing else.

  Which language is the browser's to say, until the reader says otherwise. A
  browser says which languages its reader reads, best first, and the reader
  gets the first of them the site has — a regional form such as Australian
  English counting as the language it is a form of. Where the site has none of
  them, the reader gets English. A reader can also choose a language from a
  list in the footer, and is taken at their word on every page afterwards and
  on every visit after that, as with the theme. The list opens on the language
  in force. The choice is a form that gets posted, by a button beside the list,
  and a cookie that comes back, and needs no scripting: a list that sent itself
  the moment it changed would need scripting to do it, and would leave a
  keyboard reader choosing whatever they passed on the way down.

  A page says which language it is in, so that a screen reader reads it in the
  right voice and a browser offers to translate only what it should.

  To prove that every word comes from a catalogue, the scenarios have a test
  locale as well as English. It is English with every phrase marked where it
  begins and ends, made from the English catalogue rather than written by hand,
  so a word with no English entry cannot be in it either. A word on a page in
  the test locale that is not marked came from somewhere other than a
  catalogue. The test locale exists only where the scenarios run; nobody else
  is offered it.

  Only what needs a form or a failure made for the purpose is here; the rest is
  asked of the running site in `specs/web/common/language`.

  Forms, pages saying something went wrong, and the site's own bars are all
  in the reader's language. What is left in English on a page is what that page
  brought with it, and what is left is stand-ins: the home page's prose and the
  sections it names, which go with the features that replace them.

  These scenarios are carried out in a browser, against the example form that
  form.feature uses and two example pages that fail, served by a site put
  together from the web tier's own parts. The site offers English and the test
  locale and nothing else, since what is asked is whether a word came from a
  catalogue, and not which catalogues the site has.

  Rule: Every word a form shows is in the reader's language

    The rest of this rule is in `specs/web/common/language`.

    Scenario: A form opened fresh
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the example form is opened
      Then every word in the dialog is in the test locale

    Scenario: A form shown again once refused
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      And the example form is open
      And "-1" is typed into the start field
      When the dialog is submitted
      Then every word in the dialog is in the test locale

    Scenario: A rule about more than one field
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      And the example form is open
      And "5" is typed into the start field
      And "1" is typed into the end field
      When the dialog is submitted
      Then every word in the dialog is in the test locale

  Rule: A page saying something went wrong is in the reader's language

    The rest of this rule is in `specs/web/common/language`.

    Scenario: A page whose request broke a rule
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When a page whose request breaks a rule is opened
      Then the page says the words for "errors.refused"
      And every word in the page's content is in the test locale

    Scenario: A page where the site failed
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When a page that fails is opened
      Then the page says the words for "errors.failed"
      And every word in the page's content is in the test locale

