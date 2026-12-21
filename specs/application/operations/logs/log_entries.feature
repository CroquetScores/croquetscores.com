@postgres
Feature: The server's log, as an administrator reads it

  An administrator reads the server's log (`logs.feature`) to find out what
  went wrong, usually for a reader who was shown a reference on an error
  page. The application answers with the entries of the site's journal
  (`journal_server_log.feature`), newest first, a page of 1,000 at most, so
  that a log of a busy week is not sent whole to a phone. Where there are
  more, the answer says so, and the next page is asked for as the entries
  before the last one answered, narrowed as the first page was. A page that
  is not the newest says there are newer entries, and the page newer than it
  is asked for as the entries after the first one answered: the 1,000 nearest
  it, newest first, as every page is. A thousand is
  about what a page packed a line to an entry can be read down before
  narrowing is the quicker way to what is wanted.

  The entries can be narrowed in two ways, which apply together: to those at
  a severity or more severe, and to those that mention some text, wherever
  they do, in what they say or in what else they carried. Asked for no
  severity, every entry is answered, and asked for no text, none is left
  out for lacking it.

  A severity that is not one the log writes in is refused as
  `LogEntries.UnknownSeverity`, rather than answered as though nothing had
  been asked for, which would quietly show more than was meant.

  Only an administrator can ask: anybody else is refused with
  `Account.NotAnAdministrator`.

  These scenarios run against Postgres, with the application's event store,
  and against a stand-in for the site's journal.

  Background:
    Given the application's server log
    And the moment "2026-10-09T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And the account for "admin@example.com" is called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "someone@example.com" has an account, confirmed
    And the account for "someone@example.com" is called "Sam Someone"

  Rule: The entries are answered newest first

    Scenario: The newest entry is answered first
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      And an entry written at "2026-10-09T09:30:00Z" saying "Later"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the first entry answered says "Later"

    Scenario: An entry is answered with when it was written
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the first entry answered was written at "2026-10-09T09:00:00Z"

    Scenario: An entry is answered with how severe it was
      Given an entry written at "2026-10-09T09:00:00Z" saying "Broken" at the severity Error
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the first entry answered has the severity Error

    Scenario: Nothing kept answers no entries
      When the reader signed in to the account for "admin@example.com" reads the log
      Then 0 entries are answered

  Rule: The entries are answered a page of 1,000 at a time

    Scenario: No more than 1000 entries are answered
      Given 1001 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then 1000 entries are answered

    Scenario: Where there are more, the answer says there are older entries
      Given 1001 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the answer says there are older entries

    Scenario: Where there are no more, the answer says there are no older entries
      Given 1000 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the answer says there are no older entries

    Scenario: The next page is the entries before the last one answered
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And 1000 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log
      And the reader reads the log before the last entry answered
      Then 1 entry is answered
      And the first entry answered says "Oldest"

    Scenario: The newest entries say there are no newer entries
      Given an entry written at "2026-10-09T09:00:00Z" saying "Newest"
      When the reader signed in to the account for "admin@example.com" reads the log
      Then the answer says there are no newer entries

    Scenario: The entries before an entry say there are newer entries
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And 1000 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log
      And the reader reads the log before the last entry answered
      Then the answer says there are newer entries

    Scenario: The page newer than another is the entries after the first one answered
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And an entry written at "2026-10-09T08:30:00Z" saying "Middle"
      And an entry written at "2026-10-09T09:00:00Z" saying "Newest"
      When the reader signed in to the account for "admin@example.com" reads the log before the entry "Newest"
      And the reader reads the log after the first entry answered
      Then 1 entry is answered
      And the first entry answered says "Newest"

    Scenario: The page newer than another says there are older entries
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And an entry written at "2026-10-09T09:00:00Z" saying "Newest"
      When the reader signed in to the account for "admin@example.com" reads the log before the entry "Newest"
      And the reader reads the log after the first entry answered
      Then the answer says there are older entries

    Scenario: The page newer than another says there are newer entries where it is not the newest
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And 1001 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log after the entry "Oldest"
      Then 1000 entries are answered
      And the answer says there are newer entries

    Scenario: The page newer than another says there are no newer entries where it is the newest
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And 1000 entries written at "2026-10-09T09:00:00Z"
      When the reader signed in to the account for "admin@example.com" reads the log after the entry "Oldest"
      Then 1000 entries are answered
      And the answer says there are no newer entries

    Scenario: The next page is narrowed as the first was
      Given an entry written at "2026-10-09T08:00:00Z" saying "Old failure" at the severity Error
      And an entry written at "2026-10-09T08:30:00Z" saying "Chatter" at the severity Info
      And 1000 entries written at "2026-10-09T09:00:00Z" at the severity Error
      When the reader signed in to the account for "admin@example.com" reads the log from the severity Error
      And the reader reads the log from the severity Error before the last entry answered
      Then 1 entry is answered
      And the first entry answered says "Old failure"

  Rule: The entries can be narrowed to a severity and more severe

    Scenario: An entry less severe is left out
      Given an entry written at "2026-10-09T09:00:00Z" saying "Chatter" at the severity Debug
      When the reader signed in to the account for "admin@example.com" reads the log from the severity Info
      Then 0 entries are answered

    Scenario: An entry of that severity is answered
      Given an entry written at "2026-10-09T09:00:00Z" saying "Notice" at the severity Info
      When the reader signed in to the account for "admin@example.com" reads the log from the severity Info
      Then 1 entry is answered

    Scenario: An entry more severe is answered
      Given an entry written at "2026-10-09T09:00:00Z" saying "Broken" at the severity Fatal
      When the reader signed in to the account for "admin@example.com" reads the log from the severity Error
      Then 1 entry is answered

    Scenario: Asked for no severity, every entry is answered
      Given an entry written at "2026-10-09T09:00:00Z" saying "Chatter" at the severity Trace
      When the reader signed in to the account for "admin@example.com" reads the log
      Then 1 entry is answered

    Scenario: A severity the log does not write in is refused
      When the reader signed in to the account for "admin@example.com" reads the log from the severity "Loud"
      Then it is refused with "LogEntries.UnknownSeverity"

  Rule: The entries can be narrowed to those that mention some text

    Scenario: An entry that mentions the text is answered
      Given an entry written at "2026-10-09T09:00:00Z" saying "Payment refused"
      And an entry written at "2026-10-09T09:01:00Z" saying "Server listening"
      When the reader signed in to the account for "admin@example.com" reads the log mentioning "refused"
      Then 1 entry is answered

    Scenario: An entry that carried a reference is answered for it
      Given an entry written at "2026-10-09T09:00:00Z" saying "Unhandled error" with the reference "9f1c"
      When the reader signed in to the account for "admin@example.com" reads the log mentioning "9f1c"
      Then 1 entry is answered

    Scenario: Asked for no text, every entry is answered
      Given an entry written at "2026-10-09T09:00:00Z" saying "Server listening"
      When the reader signed in to the account for "admin@example.com" reads the log mentioning ""
      Then 1 entry is answered

    Scenario: Text of only spaces asks for none
      Given an entry written at "2026-10-09T09:00:00Z" saying "Server listening"
      When the reader signed in to the account for "admin@example.com" reads the log mentioning "   "
      Then 1 entry is answered

    Scenario: Spaces round the text are not looked for
      Given an entry written at "2026-10-09T09:00:00Z" saying "Payment refused"
      When the reader signed in to the account for "admin@example.com" reads the log mentioning "  refused  "
      Then 1 entry is answered

  Rule: A log that cannot be read is said to be so

    The journal is not there in development, and on a server it may refuse
    the site's account. That is not the site failing, and is answered as
    `LogEntries.Unreadable`, so that the page can say the log cannot be read
    rather than that something went wrong.

    Scenario: A log that cannot be read is refused as unreadable
      Given the server log cannot be read
      When the reader signed in to the account for "admin@example.com" reads the log
      Then it is refused with "LogEntries.Unreadable"

  Rule: Only an administrator can ask

    Scenario: A reader who is not an administrator is refused
      When the reader signed in to the account for "someone@example.com" reads the log
      Then it is refused with "Account.NotAnAdministrator"
