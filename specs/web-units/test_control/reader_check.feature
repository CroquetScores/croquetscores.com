@postgres
Feature: A site with the test control never asks reCAPTCHA or Have I Been Pwned

  A site asks two services outside it about its readers: Google's reCAPTCHA,
  whether whoever is registering or asking for a way back in is a person, and
  Have I Been Pwned, whether a password they chose has been breached. A spec
  run has no business asking either. It would send what the scenario made up
  across the internet, and be answered by whatever the service made of it that
  day, which is not what any scenario is about.

  So a site with the test control has a stand-in for both, which judges a
  reader as the scenario says, keeps the tokens it was asked to judge, says no
  password has been breached, and can have either service taken down, so that
  a scenario can say what the site does when it cannot reach one. A site given
  no token has no stand-in, and asks the services themselves.

  This says what it does, since the routes of the control are where a
  scenario tells it, and not where it is asked.

  Rule: Only a site given a token judges readers by the stand-in

    The key a page shows is what tells which judges: reCAPTCHA's own, the
    scenarios' own, or none. A site given no token and not both of reCAPTCHA's
    keys has nothing to judge a reader with, and takes every reader for a
    person: one key alone cannot judge anybody.

    Scenario: A site given a token shows the scenarios' own key
      Given a site given the token "open sesame"
      Then the site shows the scenarios' own reCAPTCHA key

    Scenario: A site given a token shows the scenarios' own key whatever keys it was given
      Given the reCAPTCHA site key "a site key"
      And the reCAPTCHA secret key "a secret key"
      And a site given the token "open sesame"
      Then the site shows the scenarios' own reCAPTCHA key

    Scenario: A site given no token shows reCAPTCHA's key
      Given the reCAPTCHA site key "a site key"
      And the reCAPTCHA secret key "a secret key"
      And a site given no token
      Then the site shows the reCAPTCHA key "a site key"

    Scenario Outline: A site given no token and not both keys takes every reader for a person
      Given the reCAPTCHA <key> "<value>"
      And a site given no token
      When the site judges a form carrying no token
      Then the reader is judged a person
      And the site shows no reCAPTCHA key

      Examples:
        | key        | value        |
        | site key   | a site key   |
        | secret key | a secret key |

    Scenario: A site given no token and no keys takes every reader for a person
      Given a site given no token
      When the site judges a form carrying no token
      Then the reader is judged a person
      And the site shows no reCAPTCHA key

    Scenario: A site given a token is told no password has been breached
      Given a site given the token "open sesame"
      When the site asks whether the password "password" has been breached
      Then the password is told not to have been breached

  Rule: The site asks the stand-in its control tells

    The control's own routes are what a scenario tells the stand-in by, so the
    site has to ask the one the control tells, and put it back as it was when it
    forgets what it kept, as it puts back the rest of what a scenario changed.

    Scenario: reCAPTCHA taken down through the control cannot judge for the site
      Given a site given the token "open sesame"
      And "reCAPTCHA" is taken down through the control
      When the site judges a form carrying the token "a token"
      Then the judging is refused with "RecaptchaReaderCheck.Unreachable"

    Scenario: Have I Been Pwned taken down through the control cannot be asked by the site
      Given a site given the token "open sesame"
      And "Have I Been Pwned" is taken down through the control
      When the site asks whether the password "password" has been breached
      Then the asking is refused with "BreachedPasswords.Unreachable"

    Scenario: reCAPTCHA told through the control judges for the site as it was told
      Given a site given the token "open sesame"
      And reCAPTCHA is told to judge "not a person" through the control
      When the site judges a form carrying the token "a token"
      Then the reader is judged not a person

    Scenario: The control tells the tokens the site was asked to judge
      Given a site given the token "open sesame"
      And the site judges a form carrying the token "a token"
      When the tokens reCAPTCHA has judged are asked for through the control
      Then the first token told is "a token"

    Scenario: A site that forgets what it kept asks reCAPTCHA again
      Given a site given the token "open sesame"
      And "reCAPTCHA" is taken down through the control
      And the site is told to forget what it kept
      When the site judges a form carrying the token "a token"
      Then the reader is judged a person

    Scenario: A site that forgets what it kept asks Have I Been Pwned again
      Given a site given the token "open sesame"
      And "Have I Been Pwned" is taken down through the control
      And the site is told to forget what it kept
      When the site asks whether the password "password" has been breached
      Then the password is told not to have been breached

  Rule: The stand-in judges a person until it is told otherwise

    Scenario: A token is judged a person
      Given the stand-in
      When the token "a token" is judged
      Then the reader is judged a person

    Scenario: A token is judged as the stand-in was told
      Given the stand-in
      And the stand-in is told to judge "not a person"
      When the token "a token" is judged
      Then the reader is judged not a person

    Scenario: A form carrying no token is not judged
      Given the stand-in
      When a form carrying no token is judged
      Then there is no judgement

    Scenario: A form carrying a blank token is not judged
      Given the stand-in
      When the token " " is judged
      Then there is no judgement

  Rule: The stand-in keeps the tokens it was asked to judge

    Scenario: The tokens are kept in the order they were judged
      Given the stand-in
      When the token "the first" is judged
      And the token "the second" is judged
      Then the first token kept is "the first"
      And the second token kept is "the second"

    Scenario: A token is kept while reCAPTCHA is down
      Given the stand-in
      And "reCAPTCHA" is taken down
      When the token "a token" is judged
      Then the first token kept is "a token"

    Scenario Outline: The form a token was judged for is kept with it
      Given the stand-in
      When the token "a token" is judged for <form>
      Then the first token kept was judged for <form>

      Examples:
        | form                     |
        | registering              |
        | asking for a way back in |

  Rule: A service taken down cannot be reached until it is brought back

    A form carrying no token is not judged, and is not refused either, as
    reCAPTCHA's own check never asks Google about one. Were it refused, a
    scenario would see a form with no token let through where the site itself
    turns it away.

    Scenario: A form carrying no token is not judged while reCAPTCHA is down
      Given the stand-in
      And "reCAPTCHA" is taken down
      When a form carrying no token is judged
      Then there is no judgement

    Scenario: reCAPTCHA taken down cannot judge
      Given the stand-in
      And "reCAPTCHA" is taken down
      When the token "a token" is judged
      Then the judging is refused with "RecaptchaReaderCheck.Unreachable"

    Scenario: reCAPTCHA brought back judges again
      Given the stand-in
      And "reCAPTCHA" is taken down
      And "reCAPTCHA" is brought back
      When the token "a token" is judged
      Then the reader is judged a person

    Scenario: Have I Been Pwned taken down cannot be asked
      Given the stand-in
      And "Have I Been Pwned" is taken down
      When the password "password" is asked about
      Then the asking is refused with "BreachedPasswords.Unreachable"

    Scenario: Have I Been Pwned brought back is asked again
      Given the stand-in
      And "Have I Been Pwned" is taken down
      And "Have I Been Pwned" is brought back
      When the password "password" is asked about
      Then the password is told not to have been breached

    Scenario: reCAPTCHA taken down leaves Have I Been Pwned up
      Given the stand-in
      And "reCAPTCHA" is taken down
      When the password "password" is asked about
      Then the password is told not to have been breached

    Scenario: Have I Been Pwned taken down leaves reCAPTCHA up
      Given the stand-in
      And "Have I Been Pwned" is taken down
      When the token "a token" is judged
      Then the reader is judged a person

  Rule: The stand-in can be put back as it was

    Scenario: Put back, the stand-in judges a person again
      Given the stand-in
      And the stand-in is told to judge "not a person"
      When the stand-in is put back
      And the token "a token" is judged
      Then the reader is judged a person

    Scenario: Put back, the stand-in keeps no token
      Given the stand-in
      And the token "a token" is judged
      When the stand-in is put back
      Then no token is kept

    Scenario: Put back, reCAPTCHA is up again
      Given the stand-in
      And "reCAPTCHA" is taken down
      When the stand-in is put back
      And the token "a token" is judged
      Then the reader is judged a person

    Scenario: Put back, Have I Been Pwned is up again
      Given the stand-in
      And "Have I Been Pwned" is taken down
      When the stand-in is put back
      And the password "password" is asked about
      Then the password is told not to have been breached
