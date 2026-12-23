@postgres
Feature: Deleting a test tournament, and telling its managers

  Somebody learning the site sometimes makes a tournament that was only ever
  a test, on the real website where they should have used the try website.
  The administrator removes it, and tells the tournament's managers why and
  where to practise instead, in words the administrator writes each time.

  A tournament is never deleted from what the site keeps: its events are
  read-only (`AI.md`, section 9), so removing one is archiving it, which takes
  it out of every list and can be put back (`archive_tournament.feature`). The
  administrator may also tell the managers without archiving, for a
  tournament that is to be left where it is, so there are two things asked:
  to email the managers, and to email them and archive the tournament.

  Only an administrator can ask: anybody else, a manager of the tournament
  among them, is refused with `Account.NotAnAdministrator`. The tournament is
  named by its id, which is the web layer's to say; one there is not is
  refused as `DeleteTournament.NoSuchTournament`.

  Every manager is emailed, in English only, as the administrator's own voice,
  with what the administrator wrote, without the space round it. A manager
  whose account is forgotten is not emailed, since there is nobody to read it.
  A try website is where such tournaments are made, so its managers are
  emailed there too.

  What an email says in words, and that what the administrator wrote is shown
  as text rather than read as markup, is the email writer's, and is specified
  in `specs/web-units/email/email_writer.feature`. What is checked here is what each
  email is filled with, which is everything the writer has to go on.

  The emails are queued in the transaction that keeps the change, so that they
  are queued if and only if it is kept.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-10-09T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Its managers are emailed

    Scenario: The manager is emailed
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "organiser@example.com"

    Scenario: Every manager is emailed
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "someone@example.com"

    Scenario: The first manager is emailed when there are others
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "organiser@example.com"

    Scenario: A scorer is not emailed
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is not queued for "scorer@example.com"

    Scenario: A manager whose account is forgotten is not emailed
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has been made a manager of the tournament
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then 1 email is queued to be sent

    Scenario: The manager of a tournament on a try website is emailed
      Given the request came to "try.croquetscores.com"
      And "organiser@example.com" has created the tournament "Try Open"
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "organiser@example.com"

    Scenario: The email for a tournament on a try website is sent for the try website
      Given the request came to "try.croquetscores.com"
      And "organiser@example.com" has created the tournament "Try Open"
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is sent for the website "try.croquetscores.com"

    Scenario: The email is written in English
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is written in English

  Rule: The email says what the administrator wrote

    Scenario: The email is filled with what was written
      Given the message to the managers is "Please practise on the try website."
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is filled with the message "Please practise on the try website."

    Scenario: The email is filled with what was written without the space round it
      Given the message to the managers is "  Please practise on the try website.  "
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is filled with the message "Please practise on the try website."

    Scenario: The email keeps the lines apart
      Given the message to the managers is "Hi,\n\nRegards"
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is filled with the message "Hi,\n\nRegards"

    Scenario: Markup in what is written is filled as it was written, for the writer to show as text
      Given the message to the managers is "<b>Hello</b>"
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" is filled with the message "<b>Hello</b>"

    Scenario: The email names the tournament
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email queued for "organiser@example.com" names the tournament "Spring Open"

  Rule: Something has to be said

    An email with nothing in it would only puzzle its readers, and sending
    one means the box was cleared by accident.

    Scenario: A message with nothing in it is refused
      Given the message to the managers is "   "
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then it is refused with "DeleteTournament.MessageMissing"

    Scenario: Nobody is emailed for a message with nothing in it
      Given the message to the managers is "   "
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then nothing is queued to be sent

    Scenario: The tournament is not archived for a message with nothing in it
      Given the message to the managers is "   "
      And archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the tournament is not archived

  Rule: The tournament is archived only when that is asked

    Scenario: Emailing the managers leaves the tournament as it was
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the tournament is not archived

    Scenario: Emailing the managers and archiving archives the tournament
      Given archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the tournament is archived

    Scenario: Emailing the managers and archiving emails them
      Given archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "organiser@example.com"

    Scenario: Archiving is recorded as done by the administrator
      Given archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the last thing the tournament recorded was caused by the account for "admin@example.com"

    Scenario: A tournament already archived is emailed about
      Given the tournament has been archived
      And archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then the email "Email.TournamentDeleted" is queued for "organiser@example.com"

    Scenario: A tournament already archived is recorded no more of
      Given the tournament has been archived
      And archiving the tournament is asked for as well
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then nothing more is recorded of the tournament

  Rule: Only an administrator can ask for this

    Scenario: A manager of the tournament is refused
      When the reader signed in to the account for "organiser@example.com" emails the managers of the tournament that it is deleted
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: Nobody is emailed for a reader who is refused
      When the reader signed in to the account for "organiser@example.com" emails the managers of the tournament that it is deleted
      Then nothing is queued to be sent

    Scenario: The tournament is not archived for a reader who is refused
      Given archiving the tournament is asked for as well
      When the reader signed in to the account for "organiser@example.com" emails the managers of the tournament that it is deleted
      Then the tournament is not archived

    Scenario: A reader who is refused is told nothing of which tournaments there are
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" emails the managers of the tournament that it is deleted
      Then it is refused with "Account.NotAnAdministrator"

  Rule: Only a tournament there is can be deleted

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then it is refused with "DeleteTournament.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "admin@example.com" emails the managers of the tournament that it is deleted
      Then it is refused with "Id.Malformed"
