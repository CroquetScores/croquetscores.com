@postgres
Feature: The server's log, read and removed from the database by an administrator

  The server writes a log, and a copy of it is kept in the database so that an
  administrator can read it at /admin/administrator/logs (`logs.feature`)
  without being on the machine. An entry is kept with when it was written, how
  severe it is, what it says, and everything else the line carried, such as the
  request it was written for and the reference a reader was shown on an error
  page. The severities are the ones the log writes in: Trace, Debug, Info,
  Warn, Error and Fatal, in that order, each more severe than the one before.

  This holds the Rust port's reading of the log, and its removal of entries on
  request (`prune_log.feature`), to what the TypeScript site's do
  (`PostgresServerLog.feature`). What writes the log, and the removal of
  what is seven days old as lines are written, is not here: the server's logger
  does it, and the Rust port has no logger yet.

  Background:
    Given a server log kept in the database

  Rule: Entries are read back newest first

    Scenario: The newest entry is first
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      And an entry written at "2026-10-09T09:30:00Z" saying "Later"
      When the entries are read
      Then the first entry read says "Later"

    Scenario: Entries written at the same moment are read in the order they were kept, newest first
      Given an entry written at "2026-10-09T09:00:00Z" saying "Kept first"
      And an entry written at "2026-10-09T09:00:00Z" saying "Kept second"
      When the entries are read
      Then the first entry read says "Kept second"

    Scenario: No more than the number asked for are read
      Given 5 entries written at "2026-10-09T09:00:00Z"
      When at most 3 entries are read
      Then 3 entries are read

  Rule: Entries are read with the severity they were written at

    Scenario Outline: An entry is read with its severity
      Given an entry written at "2026-10-09T09:00:00Z" saying "Line" at the severity <severity>
      When the entries are read
      Then the first entry read has the severity <severity>

      Examples:
        | severity |
        | Trace    |
        | Debug    |
        | Info     |
        | Warn     |
        | Error    |
        | Fatal    |

  Rule: Entries are read from a severity upwards

    Scenario: An entry less severe than asked for is not read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Chatter" at the severity Debug
      When the entries are read from the severity Info
      Then no entry is read

    Scenario: An entry of exactly the severity asked for is read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Notice" at the severity Info
      When the entries are read from the severity Info
      Then the first entry read says "Notice"

    Scenario Outline: An entry of exactly the severity asked for is read, whichever it is
      Given an entry written at "2026-10-09T09:00:00Z" saying "Line" at the severity <severity>
      When the entries are read from the severity <severity>
      Then 1 entry is read

      Examples:
        | severity |
        | Trace    |
        | Debug    |
        | Info     |
        | Warn     |
        | Error    |
        | Fatal    |

    Scenario: An entry more severe than asked for is read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Broken" at the severity Error
      When the entries are read from the severity Warn
      Then the first entry read says "Broken"

  Rule: Entries are looked up by text

    The text is looked for in what the entry says and in everything else it
    carried, which is where a reference from an error page is, and the case it
    is written in does not matter.

    Scenario: An entry is found by what it says
      Given an entry written at "2026-10-09T09:00:00Z" saying "Payment refused"
      And an entry written at "2026-10-09T09:01:00Z" saying "Server listening"
      When the entries are looked up for "refused"
      Then 1 entry is read

    Scenario: An entry is found by a reference it carried
      Given an entry written at "2026-10-09T09:00:00Z" saying "Unhandled error" with the reference "9f1c"
      And an entry written at "2026-10-09T09:01:00Z" saying "Unhandled error" with the reference "77aa"
      When the entries are looked up for "9f1c"
      Then 1 entry is read

    Scenario: An entry is found by what it says where that has a backslash
      Given an entry written at "2026-10-09T09:00:00Z" saying "Cannot open C:\temp"
      When the entries are looked up for "c:\temp"
      Then 1 entry is read

    Scenario: The case of the text does not matter
      Given an entry written at "2026-10-09T09:00:00Z" saying "Payment Refused"
      When the entries are looked up for "payment refused"
      Then 1 entry is read

    Scenario: Text that finds nothing reads nothing
      Given an entry written at "2026-10-09T09:00:00Z" saying "Server listening"
      When the entries are looked up for "nothing like this"
      Then no entry is read

    Scenario: A percent sign or an underscore in the text is looked for as itself
      Given an entry written at "2026-10-09T09:00:00Z" saying "Disk 90% full"
      And an entry written at "2026-10-09T09:01:00Z" saying "Disk 905 full"
      When the entries are looked up for "90%"
      Then 1 entry is read

    Scenario: Looking up and a severity apply together
      Given an entry written at "2026-10-09T09:00:00Z" saying "Payment refused" at the severity Debug
      And an entry written at "2026-10-09T09:01:00Z" saying "Payment refused" at the severity Error
      When the entries are looked up for "refused" from the severity Warn
      Then 1 entry is read

  Rule: Entries older than a moment are removed on request

    Scenario: An entry older than the moment is removed
      Given an entry written at "2026-10-09T08:00:00Z" saying "Old"
      When the entries older than "2026-10-09T09:00:00Z" are removed
      Then no entry says "Old"

    Scenario: An entry newer than the moment is kept
      Given an entry written at "2026-10-09T09:30:00Z" saying "Recent"
      When the entries older than "2026-10-09T09:00:00Z" are removed
      Then an entry says "Recent"

    Scenario: The number removed is counted
      Given an entry written at "2026-10-09T08:00:00Z" saying "Old"
      And an entry written at "2026-10-09T08:30:00Z" saying "Older"
      And an entry written at "2026-10-09T09:30:00Z" saying "Recent"
      When the entries older than "2026-10-09T09:00:00Z" are removed
      Then 2 entries were removed
