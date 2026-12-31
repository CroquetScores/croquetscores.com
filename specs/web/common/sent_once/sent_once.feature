@browser @postgres
Feature: A form of the public pages is sent once, however often its button is pressed

  The forms of the public pages are sent by the browser itself, and the page
  stays as it is until the site has answered. A browser that is told to send a
  form again in that time sends it again, and the site is asked twice for what
  was wanted once: two API keys are made, and only the second is ever shown, or
  a commentary is started and its writer is told that another has its title.

  So where there is scripting a form is sent once, and a press that would send
  the same again is passed over until the page is answered. Nothing is said of it and the button
  looks as it did, as in the admin (`competitions_tab.feature`). It holds for
  every form that changes something, on every page drawn with the site's
  layout, rather than form by form, so that a form added later cannot be the
  one that forgot. Without scripting a form is sent as the browser sends it.

  A form that is sent by a script of its own is left to that script, as a
  comment is (`commentary.feature`), and as registering and asking for a way
  back in are, which carry an id that has the site count the same form sent
  twice once (`register.feature`).

  Where the site never answers, the same form is not sent again until the page
  is loaded again: what was asked for may have been done, and the page cannot
  tell.

  Rule: A press is passed over while the form is being answered

    Scenario: A key is made once though its button is pressed twice
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the answer to the next change is held back
      And the dialog's button is pressed twice before the site has answered
      And the answer held back is let through
      When the API keys page is opened
      Then the page lists 1 key

    Scenario: A key is made once though the page finishes loading between two presses
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the answer to the next change is held back
      And the dialog's button is pressed as the page loads and again once it has
      And the answer held back is let through
      When the API keys page is opened
      Then the page lists 1 key

    Scenario: A key is made once though its form is sent from the keyboard and then the button
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the answer to the next change is held back
      And the dialog is sent from the keyboard and its button pressed before the site has answered
      And the answer held back is let through
      When the API keys page is opened
      Then the page lists 1 key

    Scenario: A writer whose button is pressed twice is taken to the commentary
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And a site served as "croquetscores.com"
      And the server's clock reads "2026-10-03T10:00:00Z"
      And "organiser@example.com" has an account, confirmed
      And "organiser@example.com" has created the tournament "Spring Open"
      And "writer@example.com" has an account, confirmed, called "Wren Writer", with the password "correct horse battery staple"
      And the reader has signed in as "writer@example.com" with the password "correct horse battery staple"
      And the page at "/2026/ac/spring-open/commentaries/create" is open
      And the title "Day one" is typed
      And the terms of use are agreed to
      And the answer to the next change is held back
      And the dialog's button is pressed twice before the site has answered
      When the answer held back is let through
      Then the content has the heading "Day one"

  Rule: Another form can be sent while one has not been answered

    Scenario: The theme is changed after a key was asked for and not answered
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the answer to the next change is held back
      And the dialog's button is pressed and the browser gives up on the answer
      When the theme "Dark" is chosen
      Then the theme "Dark" is the one in force

  Rule: Something else asked for with the same form is sent

    A form can ask for more than one thing. The buttons of the theme are one
    form, and the question about revoking a key is one form for every key in the
    list, filled in as it is opened. A press that asks for something else is
    not the last one pressed again, and passing it over would leave a reader
    with what they had changed their mind about.

    Scenario: Another theme is chosen after the first was not answered
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And the page at "/privacy" is open
      And the answer to the next change is held back
      And the theme "Light" is pressed and the browser gives up on the answer
      When the theme "Dark" is chosen
      Then the theme "Dark" is the one in force

    Scenario: A second key is revoked after the first was not answered
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the dialog is submitted
      And the Add Key page is open
      And the label "Inter-Counties" is typed
      And the dialog is submitted
      And the API keys page is open
      And the trash can of the first key is pressed
      And the answer to the next change is held back
      And the dialog's button is pressed and the browser gives up on the answer
      And Cancel is pressed in the dialog over the list
      And the trash can of the second key is pressed
      When the revoke is confirmed in the dialog over the list
      Then the page says there are no keys

  Rule: A form can be sent again by a reader who comes back to it

    A browser can keep a page as it was left and show it again when the reader
    goes back, with its scripts where they had got to. A form still held as
    sent would then do nothing for ever.

    Scenario: The button works on a page the reader has come back to
      Given a viewport 1200 pixels wide
      And scripting is switched on
      And "someone@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And the reader has signed in as "someone@example.com" with the password "correct horse battery staple"
      And the Add Key page is open
      And the label "CroquetUniverse" is typed
      And the answer to the next change is held back
      And the dialog's button is pressed and the browser gives up on the answer
      And the reader comes back to the page as it was left
      When the dialog is submitted
      Then the page shows a new key
