@postgres
Feature: The tournaments added in the last day, emailed to the administrator each morning

  The administrator is told of a tournament as it is created only where it is
  national or international, or looks like a test (`create_tournament.feature`),
  so an ordinary tournament is seen only by going looking for it. This script
  says what is new on the site once a day, so that the administrator learns of
  it from an email and not from a search. Cron runs it on the server at the
  same time as the summary of the log (`cli/summarise_log.feature`), so that
  the two arrive together.

  It is told nothing. It reads the tournaments created in the 24 hours before
  it runs, from the moment each was created (`tournaments.feature`), and emails
  the list to `ADMINISTRATOR_EMAIL_ADDRESS`. It is an email of its own and not
  a part of the summary of the log, since that one depends on Claude being
  there and this one does not, and either can then fail, or be switched off,
  without the other.

  Only croquetscores.com and gateballscores.com are listed. What is entered on
  a try website is practice and may be gone tomorrow, and the email of a
  notable tournament leaves it out for the same reason. A tournament that was
  created and archived within the day is still listed, since it was added, and
  it is said to be archived, so that the administrator is not sent to look at
  something its managers have already put away.

  The email is written by the script, in English, and is not one of the kinds
  in the language catalogues: the administrator reads English
  (`written_in_english_only.rs`), and the email writer fills in an email with
  text and cannot fill one in with a list. A tournament's name is what its
  managers typed, so it is shown as text and never read as part of the page.
  Who created a tournament is not said, since its admin page says who manages
  it, and an email address in an email is one more copy of it to keep safe.

  An email is sent on a day with nothing added too, for the reason the summary
  of the log gives: a day with no email should mean that the script did not
  run, and never that there was nothing to say. A run that did not happen is
  not made up the next morning.

  Where a scenario names no website, the tournament is on croquetscores.com,
  is for the sport "ac", is played in the country "au", and starts on
  "2026-12-20".

  Background:
    Given the tournaments read model
    And the script runs at the moment "2026-12-11T17:00:00Z"
    And the administrator is "croquetscores@gmail.com"

  Rule: The tournaments created in the 24 hours before the script runs are listed

    The 24 hours include their first moment and not their last, so that a
    tournament created at the moment one morning's run begins is listed by the
    next morning's, and by that one alone.

    Scenario: A tournament created in the last day is listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open"

    Scenario: A tournament created exactly a day before is listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-10T17:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open"

    Scenario: A tournament created before the last day is not listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-10T16:59:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open"

    Scenario: A tournament created at the moment the script runs is not listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T17:00:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open"

    Scenario: Tournaments are listed in the order they were created
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      And a tournament "Autumn Open" to start on "2026-12-20"
      And "Autumn Open" is created by the account for "organiser@example.com" at "2026-12-11T08:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Autumn Open" first
      And the email lists "Spring Open" second

    Scenario: A tournament created and archived within the day is listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      And "Spring Open" is archived
      When the tournaments added are emailed
      Then the email lists "Spring Open"

    Scenario: A tournament created and archived within the day is listed as archived
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      And "Spring Open" is archived
      When the tournaments added are emailed
      Then the email lists "Spring Open" as archived

    Scenario: A tournament not archived is not listed as archived
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open" as archived

  Rule: Each of the two websites has a section of its own, and no other website is listed

    Scenario: A tournament on croquetscores.com is listed under croquetscores.com
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" under "croquetscores.com"

    Scenario: A tournament on gateballscores.com is listed under gateballscores.com
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" under "gateballscores.com"

    Scenario: The section of croquetscores.com comes first
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      And a tournament "Autumn Open" to start on "2026-12-20"
      And "Autumn Open" is created by the account for "organiser@example.com" at "2026-12-11T10:00:00Z"
      When the tournaments added are emailed
      Then the email's first section is "croquetscores.com"
      And the email's second section is "gateballscores.com"

    Scenario: A website with no tournament added says so
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email says that no tournaments were added on "gateballscores.com"

    Scenario: A tournament on try.croquetscores.com is not listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "try.croquetscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open"

    Scenario: A tournament on try.gateballscores.com is not listed
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "try.gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open"

  Rule: Each tournament is linked to its admin page and described

    Scenario: A tournament is linked to its admin page
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email links "Spring Open" to its admin page

    Scenario: A tournament on gateballscores.com is linked to its admin page there
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email links "Spring Open" to its admin page

    Scenario: The sport is said
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be for the sport "gc"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" as for the sport "gc"

    Scenario: The days are said
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to finish on "2026-12-22"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" as starting on "2026-12-20"
      And the email lists "Spring Open" as finishing on "2026-12-22"

    Scenario: The country is said
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be played in the country "nz"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" as played in the country "nz"

    Scenario: A tournament that is national is said to be
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be national
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" as national

    Scenario: A tournament that is international is said to be
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be international
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email lists "Spring Open" as international

    Scenario: A tournament that is neither is said to be neither
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not list "Spring Open" as national
      And the email does not list "Spring Open" as international

    Scenario: Who created a tournament is not said
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not contain "organiser@example.com"

    Scenario: A tournament's name is shown as text and not read as a page
      Given a tournament "<script>alert(1)</script>" to start on "2026-12-20"
      And "<script>alert(1)</script>" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email does not contain "<script"

  Rule: The list is emailed to the administrator

    Scenario: The email is to the administrator
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then an email was sent to "croquetscores@gmail.com"

    Scenario: The email's subject says how many tournaments were added
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email's subject says 1 tournament

    Scenario: The count in the subject is of both websites
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" to be on the website "gateballscores.com"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      And a tournament "Autumn Open" to start on "2026-12-20"
      And "Autumn Open" is created by the account for "organiser@example.com" at "2026-12-11T10:00:00Z"
      When the tournaments added are emailed
      Then the email's subject says 2 tournaments

    Scenario: The email's subject says when it is for
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the email's subject says "2026-12-11"

    Scenario: The script ends well
      Given a tournament "Spring Open" to start on "2026-12-20"
      And "Spring Open" is created by the account for "organiser@example.com" at "2026-12-11T09:00:00Z"
      When the tournaments added are emailed
      Then the tournaments added script exits with success

  Rule: A day with nothing added is emailed too

    Scenario: An email is sent where no tournament was added
      When the tournaments added are emailed
      Then an email was sent to "croquetscores@gmail.com"

    Scenario: The email says that no tournament was added on croquetscores.com
      When the tournaments added are emailed
      Then the email says that no tournaments were added on "croquetscores.com"

    Scenario: The email says that no tournament was added on gateballscores.com
      When the tournaments added are emailed
      Then the email says that no tournaments were added on "gateballscores.com"

    Scenario: The email's subject says that none were added
      When the tournaments added are emailed
      Then the email's subject says 0 tournaments

    Scenario: The script ends well where no tournament was added
      When the tournaments added are emailed
      Then the tournaments added script exits with success

  Rule: A failure to send is a failure of the script

    Cron records what the script says in the log of its last run, which is
    where the administrator looks when an email does not come.

    Scenario: The script ends in failure where the email cannot be sent
      Given email cannot be sent
      When the tournaments added are emailed
      Then the tournaments added script exits with failure

    Scenario: The script says why where the email cannot be sent
      Given email cannot be sent
      When the tournaments added are emailed
      Then the tournaments added script says the administrator could not be told

  Rule: Tournaments that cannot be read are told to the administrator

    Scenario: The administrator is emailed where the tournaments cannot be read
      Given the tournaments cannot be read
      When the tournaments added are emailed
      Then an email was sent to "croquetscores@gmail.com"

    Scenario: The email says the tournaments could not be read
      Given the tournaments cannot be read
      When the tournaments added are emailed
      Then the email says that the tournaments could not be read

    Scenario: The script ends in failure where the tournaments cannot be read
      Given the tournaments cannot be read
      When the tournaments added are emailed
      Then the tournaments added script exits with failure
