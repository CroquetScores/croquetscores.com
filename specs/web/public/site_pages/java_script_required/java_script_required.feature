@browser
Feature: A reader without scripting is told what needs it, before filling anything in

  Registering, and asking for a way back in, are guarded by reCAPTCHA v3, which
  judges the reader by running Google's script in their browser. Without
  scripting there is no judgement to send, and a form without one cannot be let
  through. Rather than let a reader fill in the whole form and be turned away at
  the end, a reader without scripting is sent to /account/java-script-required
  the moment the register page or the forgot password page arrives.

  That needs no scripting itself. Each of the two pages carries a refresh inside
  a noscript element, which a browser acts on only when scripting is off: with
  it on, the reader stays where they are, and with it off, they are taken to
  the page that says why. It says what they were doing needs scripting switched
  on for this site, and offers the way back to the page they came from for when
  it is, and the way home. A reader who has forgotten their password is told
  about that and not about registering, which is not what they were doing and
  would leave them with a second account.

  Which page they came from is carried in the address. An address that names
  neither is one from before there were two, and is about registering.

  Only these two are guarded this way.

  Scenarios that open either page to do anything on it switch scripting on
  first, and say so.

  Rule: A reader without scripting is sent away before filling anything in

    Scenario: The register page sends a reader without scripting to be told why
      Given a viewport 1200 pixels wide
      When the register page is opened
      Then the java script required page is shown

    Scenario: A reader with scripting stays on the register page
      Given a viewport 1200 pixels wide
      When the register page is opened with scripting on
      Then the register page is shown

    Scenario: The forgot password page sends a reader without scripting to be told why
      Given a viewport 1200 pixels wide
      When the forgot password page is opened with scripting off
      Then the java script required page is shown

    Scenario: A reader with scripting stays on the forgot password page
      Given a viewport 1200 pixels wide
      When the forgot password page is opened with scripting on
      Then the forgot password page is shown

  Rule: A reader who forgot their password is told about that, and not about registering

    Scenario: The page says asking for a way back in needs scripting
      Given a viewport 1200 pixels wide
      When the forgot password page is opened with scripting off
      Then the reader is told asking for a way back in needs scripting switched on

    Scenario: The page offers the way back to the forgot password page
      Given a viewport 1200 pixels wide
      When the forgot password page is opened with scripting off
      Then the page offers a way to the forgot password page

    Scenario: The page offers no way to the register page
      Given a viewport 1200 pixels wide
      When the forgot password page is opened with scripting off
      Then the page offers no way to the register page

    Scenario: Choosing a language keeps the page about asking for a way back in
      Given a viewport 1200 pixels wide
      And the reader is sent from the forgot password page to be told why
      When the language "en-XA" is chosen
      Then the page offers a way to the forgot password page

    Scenario: Every word on the page is in the test locale for a reader who forgot their password
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the forgot password page is opened with scripting off
      Then every word in the page's content is in the test locale

  Rule: The page says why, and offers the ways on

    Scenario: The page says registering needs scripting
      Given a viewport 1200 pixels wide
      When the java script required page is opened
      Then the reader is told registering needs scripting switched on

    Scenario: The page offers the way back to the register page
      Given a viewport 1200 pixels wide
      When the java script required page is opened
      Then the page offers a way to the register page

    Scenario: The page offers the way home
      Given a viewport 1200 pixels wide
      When the java script required page is opened
      Then the page offers a way to the home page

    Scenario: Every word on the page is in the test locale
      Given a viewport 1200 pixels wide
      And a browser that asks for "en-XA"
      When the java script required page is opened
      Then every word in the page's content is in the test locale
