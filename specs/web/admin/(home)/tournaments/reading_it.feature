@browser @postgres
Feature: The admin's list speaks the reader's language, is laid out for a phone, and leads to its help

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_list.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: Every word the list says is in the reader's language

    The test locale shows it (`language.feature`): every phrase from a
    catalogue is marked, so a word that is not came from somewhere else. What
    is nobody's language is left out: a tournament's name, which is what its
    manager called it, its dates, whose months the browser names, and the
    years, which are numbers. Each row is looked at for each part a reader can
    have in it, since each offers different things, and a year with nothing in
    it says so in words of its own.

    Scenario: A tournament the reader manages is listed in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then every word in the list but the tournaments' own is in the test locale

    Scenario: A tournament the reader scores is listed in the reader's language
      Given a browser that asks for "en-XA"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then every word in the list but the tournaments' own is in the test locale

    Scenario: An archived tournament is listed in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then every word in the list but the tournaments' own is in the test locale

    Scenario: A year with no tournaments says so in the reader's language
      Given a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the list but the tournaments' own is in the test locale

    Scenario: The years are named in the reader's language
      Given a browser that asks for "en-XA"
      When the admin is opened
      Then the years are named in the test locale

    Scenario: The drop-down list of years is named in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then the drop-down list of years is named in the test locale

    Scenario: The drop-down list of years says what it holds in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" manages a tournament in each year from 2015 to 2026
      When the admin is opened
      Then every word in the years but the years themselves is in the test locale

    Scenario: The list is in Spanish for a reader of Spanish
      Given a browser that asks for "es"
      When the admin is opened
      Then the list offers "Nuevo torneo"

  Rule: The list is laid out for a phone first

    A tournament's name is the thing a reader is looking for, so it wraps onto
    as many lines as it needs rather than being cut short (`docs/LAYOUT.md`), and
    nothing in a row pushes the page wider than the phone it is read on. Its
    dates are beside it rather than above it, as they are on a wider screen,
    so that a row is read as when and what at a glance, and what can be done
    with it is beneath them both.

    Scenario: A tournament's dates are beside its name on a phone
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the dates of "Spring Open" are on the same row as its name

    Scenario: A tournament's dates come before its name on a phone
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the dates of "Spring Open" are to the left of its name

    Scenario: A long name wraps rather than widening the page
      Given "organiser@example.com" has created the tournament "The Northern Counties Invitation Golf Croquet Championship"
      When the admin is opened
      Then the page is no wider than the window

    Scenario: A long name is not cut short
      Given "organiser@example.com" has created the tournament "The Northern Counties Invitation Golf Croquet Championship"
      When the admin is opened
      Then the name "The Northern Counties Invitation Golf Croquet Championship" is shown whole

    Scenario Outline: What a tournament offers can be pressed with a thumb
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then "<option>" for the tournament "Spring Open" is at least 44 pixels tall
      And "<option>" for the tournament "Spring Open" is at least 44 pixels wide

      Examples:
        | option  |
        | Manage  |
        | Edit    |
        | Archive |

    Scenario: The name of a tournament can be pressed with a thumb
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the name "Spring Open" is at least 44 pixels tall

  Rule: A help icon beside New Tournament leads to the help for the list

    The icon is the round "?" a dialog's title bar has (`players.feature`), and
    opens the help in another tab so that the list is kept. It is there in
    every year, and the list's help is the same for all of them.

    Scenario: The help icon leads to the help for the list of tournaments
      When the admin is opened
      Then the list's help icon leads to "/help/tournament-managers/standard-tournament/changing-and-archiving"

    Scenario: The help icon is there in a year of its own
      When the admin for 2025 is opened
      Then the list's help icon leads to "/help/tournament-managers/standard-tournament/changing-and-archiving"

    Scenario: The help icon opens another tab
      When the admin is opened
      Then the list's help icon opens another tab

    Scenario: The help icon is called Help
      When the admin is opened
      Then the list has a help icon called "Help"

    Scenario: The help icon is on the row of New Tournament
      When the admin is opened
      Then the list's help icon is level with "New Tournament"
