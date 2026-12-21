Feature: The server's log, read from the site's own journal for an administrator

  The server writes its log to its standard output, a line at a time, and
  that is the log. On the server the service's standard output is kept by
  the journal, in a namespace of the site's own (`croquetscores`), and this
  reads it back from there, so that an administrator can read the log at
  /admin/administrator/logs, and the morning summary can read the last day of
  it, without being on the machine. Nothing else keeps a copy: the journal
  keeps what it keeps, for 90 days or 500 MB (server-setup.md §7), and the
  site cannot remove a line from it.

  The journal is read by running `journalctl` on the site's namespace, which
  answers an entry to a line, as JSON, newest first. The program run is the
  one the settings name, so that these scenarios, and a site in development,
  can name a stand-in that answers as the journal does. Here it is a
  stand-in, given the entries the scenario says the journal holds.

  An entry of the journal carries what was written, as `MESSAGE`, and the
  moment the journal took it. What the site wrote is a line of its logger
  (`log_lines.rs`): an object with a number for how severe it is, the moment
  it was written, what it says, and whatever else it was given to carry. The
  severities are the ones the log writes in: Trace, Debug, Info, Warn, Error
  and Fatal, in that order, each more severe than the one before. The logger
  writes nothing at Fatal; a line written at it is read as any other.

  An entry is read with the journal's own name for it, which is how it is
  told apart from every other, and with when the site wrote it, which is not
  always when the journal took it.

  Background:
    Given the site's journal

  Rule: A line the server logs is read back

    Scenario: What the line said is read
      When the server logs "Server listening" at the severity Info
      And the entries are read
      Then the first entry read says "Server listening"

    Scenario: How severe the line was is read
      When the server logs "Disk nearly full" at the severity Warn
      And the entries are read
      Then the first entry read has the severity Warn

    Scenario: When the line was written is read
      Given the moment "2026-10-09T10:00:00Z"
      When the server logs "Server listening" at the severity Info
      And the entries are read
      Then the first entry read was written at "2026-10-09T10:00:00Z"

    Scenario: The rest of what the line carried is read
      When the server logs "Unhandled error" at the severity Error with the reference "9f1c"
      And the entries are read
      Then the first entry read carries the reference "9f1c"

  Rule: The logger writes only the lines it is told to

    The site is told how much to log (`config.feature`). A line less severe
    than that is not written at all, so the journal never has it to give.

    Scenario: A line less severe than the logger is told to write is not read
      Given a logger told to write from the severity Warn
      When the server logs "Server listening" at the severity Info
      And the entries are read
      Then no entry is read

    Scenario: A line of exactly the severity the logger is told to write is read
      Given a logger told to write from the severity Warn
      When the server logs "Slow" at the severity Warn
      And the entries are read
      Then 1 entry is read

  Rule: An entry is read with the journal's name for it

    Scenario: An entry's id is the journal's name for it
      Given an entry written at "2026-10-09T09:00:00Z" saying "Line" that the journal names "s=1;i=2a"
      When the entries are read
      Then the first entry read has the id "s=1;i=2a"

  Rule: An entry is read with when the site wrote it

    The journal takes a line a little after the site writes it, and the
    moment the line itself carries is the one the rest of the site's log was
    written by. The journal's moment is used only where the line has none.

    Scenario: The moment the line carries is read, not the journal's
      Given an entry written at "2026-10-09T09:00:00Z" saying "Line" that the journal took at "2026-10-09T09:00:05Z"
      When the entries are read
      Then the first entry read was written at "2026-10-09T09:00:00Z"

    Scenario: The journal's moment is read where the line carries none
      Given an entry with no moment saying "Line" that the journal took at "2026-10-09T09:00:05Z"
      When the entries are read
      Then the first entry read was written at "2026-10-09T09:00:05Z"

  Rule: Entries are read back newest first

    Scenario: The newest entry is first
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      And an entry written at "2026-10-09T09:30:00Z" saying "Later"
      When the entries are read
      Then the first entry read says "Later"

    Scenario: Entries written at the same moment are read newest first, as the journal took them
      Given an entry written at "2026-10-09T09:00:00Z" saying "Taken first"
      And an entry written at "2026-10-09T09:00:00Z" saying "Taken second"
      When the entries are read
      Then the first entry read says "Taken second"

    Scenario: No more than the number asked for are read
      Given 5 entries written at "2026-10-09T09:00:00Z"
      When at most 3 entries are read
      Then 3 entries are read

    Scenario: The journal is not read to its end once enough entries are found
      Given 10000 entries written at "2026-10-09T09:00:00Z"
      When at most 3 entries are read
      Then the journal was not read to its end

  Rule: Entries are read from before an entry

    So that the log can be read a page at a time, the entries older than one
    already read are read, newest first, as the journal took them, by the
    journal's name for that entry.

    Scenario: Only the entries before the one named are read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      And an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      And an entry written at "2026-10-09T09:02:00Z" saying "Later"
      When the entries before "s=stand-in;i=named" are read
      Then 1 entry is read
      And the first entry read says "Earlier"

    Scenario: Entries before an entry are read newest first
      Given an entry written at "2026-10-09T08:00:00Z" saying "Oldest"
      And an entry written at "2026-10-09T08:30:00Z" saying "Older"
      And an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      When the entries before "s=stand-in;i=named" are read
      Then the first entry read says "Older"

    Scenario: The journal was asked for what it took before the entry named
      Given an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      When the entries before "s=stand-in;i=named" are read
      Then the journal was asked for what it took before "s=stand-in;i=named"

  Rule: Entries are read from after an entry

    So that a page newer than one read can be read again, the entries newer
    than one already read are read by the journal's name for it: the ones
    nearest it, as many as are asked for, and read back newest first, as every
    page is.

    Scenario: Only the entries after the one named are read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Earlier"
      And an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      And an entry written at "2026-10-09T09:02:00Z" saying "Later"
      When the entries after "s=stand-in;i=named" are read
      Then 1 entry is read
      And the first entry read says "Later"

    Scenario: The entries after an entry are the ones nearest it
      Given an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      And an entry written at "2026-10-09T09:02:00Z" saying "Nearer"
      And an entry written at "2026-10-09T09:03:00Z" saying "Further"
      When at most 1 entry after "s=stand-in;i=named" is read
      Then the first entry read says "Nearer"

    Scenario: Entries after an entry are read newest first
      Given an entry written at "2026-10-09T09:01:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      And an entry written at "2026-10-09T09:02:00Z" saying "Nearer"
      And an entry written at "2026-10-09T09:03:00Z" saying "Further"
      When the entries after "s=stand-in;i=named" are read
      Then the first entry read says "Further"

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

    Scenario: Entries less severe than asked for do not count towards the number asked for
      Given an entry written at "2026-10-09T09:00:00Z" saying "Broken" at the severity Error
      And an entry written at "2026-10-09T09:01:00Z" saying "Chatter" at the severity Info
      When at most 1 entry is read from the severity Warn
      Then the first entry read says "Broken"

  Rule: Entries are read from a moment

    The morning summary reads the last day, and nothing before it. Asked for
    entries from a moment, the journal is asked only for what it took from
    then, so that a quiet day does not mean reading every day before it.

    `journalctl` refuses to be asked for both an entry to start from and a
    moment to start from. So where an entry is named the journal is not
    asked for the moment, and the reading stops at the first entry the
    journal took before it.

    Scenario: An entry written before the moment is not read
      Given an entry written at "2026-10-08T04:59:00Z" saying "Old" that the journal took at "2026-10-08T04:59:00Z"
      When the entries written since "2026-10-08T05:00:00Z" are read
      Then no entry is read

    Scenario: An entry written at the moment is read
      Given an entry written at "2026-10-08T05:00:00Z" saying "Edge" that the journal took at "2026-10-08T05:00:00Z"
      When the entries written since "2026-10-08T05:00:00Z" are read
      Then the first entry read says "Edge"

    Scenario: An entry written after the moment is read
      Given an entry written at "2026-10-08T06:00:00Z" saying "Recent" that the journal took at "2026-10-08T06:00:00Z"
      When the entries written since "2026-10-08T05:00:00Z" are read
      Then the first entry read says "Recent"

    Scenario: The journal is asked only for what it took from the moment
      When the entries written since "2026-10-08T05:00:00Z" are read
      Then the journal was asked for what it took since "2026-10-08T05:00:00Z"

    Scenario: A moment from before there were any is read from
      Given an entry written at "2026-10-08T06:00:00Z" saying "Recent" that the journal took at "2026-10-08T06:00:00Z"
      When the entries written since "0206-10-08T05:00:00Z" are read
      Then the first entry read says "Recent"

    Scenario: Entries before an entry are read only from the moment
      Given an entry written at "2026-10-08T04:59:00Z" saying "Old" that the journal took at "2026-10-08T04:59:00Z"
      And an entry written at "2026-10-08T06:00:00Z" saying "Recent" that the journal took at "2026-10-08T06:00:00Z"
      And an entry written at "2026-10-08T07:00:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      When the entries before "s=stand-in;i=named" written since "2026-10-08T05:00:00Z" are read
      Then 1 entry is read
      And the first entry read says "Recent"

    Scenario: The journal is not asked for a moment to start from as well as an entry
      Given an entry written at "2026-10-08T07:00:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      When the entries before "s=stand-in;i=named" written since "2026-10-08T05:00:00Z" are read
      Then the journal was not asked for a moment to start from

    Scenario: The journal is not read to its end once the moment is passed
      Given 10000 entries written at "2026-10-08T04:00:00Z"
      And an entry written at "2026-10-08T07:00:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      When the entries before "s=stand-in;i=named" written since "2026-10-08T05:00:00Z" are read
      Then the journal was not read to its end

  Rule: Entries are read up to a moment

    An administrator reads the entries of a range of time, which ends as
    well as starts. The moment is the first that is not in the range. The
    journal takes a line a little after it is written, so it is asked for
    what it took up to a minute after the moment, and what was written at the
    moment or later is left out by when the line says it was written.

    Scenario: An entry written before the moment is read, up to it
      Given an entry written at "2026-10-08T04:59:59Z" saying "In time" that the journal took at "2026-10-08T04:59:59Z"
      When the entries written before "2026-10-08T05:00:00Z" are read
      Then the first entry read says "In time"

    Scenario: An entry written at the moment is not read, up to it
      Given an entry written at "2026-10-08T05:00:00Z" saying "Edge" that the journal took at "2026-10-08T05:00:00Z"
      When the entries written before "2026-10-08T05:00:00Z" are read
      Then no entry is read

    Scenario: An entry written before the moment that the journal took after it is read
      Given an entry written at "2026-10-08T04:59:59Z" saying "Taken late" that the journal took at "2026-10-08T05:00:04Z"
      When the entries written before "2026-10-08T05:00:00Z" are read
      Then the first entry read says "Taken late"

    Scenario: The journal is asked only for what it took up to a minute after the moment
      When the entries written before "2026-10-08T05:00:00Z" are read
      Then the journal was asked for what it took until "2026-10-08T05:01:00Z"

    Scenario: Up to a moment from before there were any, nothing is read
      Given an entry written at "2026-10-08T06:00:00Z" saying "Recent" that the journal took at "2026-10-08T06:00:00Z"
      When the entries written before "0206-10-08T05:00:00Z" are read
      Then no entry is read

    Scenario: Entries after an entry are read only up to the moment
      Given an entry written at "2026-10-08T03:00:00Z" saying "Named" that the journal names "s=stand-in;i=named"
      And an entry written at "2026-10-08T04:00:00Z" saying "In time" that the journal took at "2026-10-08T04:00:00Z"
      And an entry written at "2026-10-08T06:00:00Z" saying "Too late" that the journal took at "2026-10-08T06:00:00Z"
      When the entries after "s=stand-in;i=named" written before "2026-10-08T05:00:00Z" are read
      Then 1 entry is read
      And the first entry read says "In time"

  Rule: Entries are looked up by text

    The text is looked for in what the entry says and in everything else it
    carried, which is where a reference from an error page is, and the
    request's id that every line of a request carries. The case it is written
    in does not matter.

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

    Scenario: An entry is found by what it says where that has a quotation mark
      Given an entry written at "2026-10-09T09:00:00Z" saying "No tournament called "Spring""
      When the entries are looked up for "called "spring""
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

  Rule: The details the site wrote as text are read as what they hold

    The site writes what a failure carried under `details`, as JSON in a
    string, since what a failure carries is known only when it fails. They are
    read as the JSON they hold, so that they are shown as it and so that the
    request's id among them is found as it is written in the request's other
    lines. Details that are not JSON are read as the text they are.

    Scenario: A request's id in the details is found as it is written
      When the server logs "Request failed" at the severity Warn with the details "{"reqId":"req-7"}"
      And the entries are looked up for ""reqId":"req-7""
      Then 1 entry is read

    Scenario: Details that are not JSON are still looked up
      When the server logs "Request failed" at the severity Warn with the details "nothing like JSON"
      And the entries are looked up for "nothing like JSON"
      Then 1 entry is read

  Rule: A link a reader was sent is not shown

    A link in an email carries a signature that lets whoever holds it set a
    password or confirm an email address. The line each request is logged
    with leaves it out already. What is read here is shown on a page, so it
    is left out wherever else in a line a web address is written, such as in
    what an error says. The rest of the web address is kept, so that a
    request is still found by what else it carried.

    Scenario: The link in an address is left out
      When the server logs "incoming request" at the severity Info for the address "/set-new-password?link=abc.def&request=r1"
      And the entries are read
      Then the first entry read's address is "/set-new-password?link=[removed]&request=r1"

    Scenario: The link is left out when it is the last thing in the address
      When the server logs "incoming request" at the severity Info for the address "/confirm?request=r1&link=abc.def"
      And the entries are read
      Then the first entry read's address is "/confirm?request=r1&link=[removed]"

    Scenario: An address with no link is read as it is
      When the server logs "incoming request" at the severity Info for the address "/search?q=croquet"
      And the entries are read
      Then the first entry read's address is "/search?q=croquet"

    Scenario: A link in what an entry says is left out
      Given an entry written at "2026-10-09T09:00:00Z" saying "Could not answer /confirm?link=abc.def"
      When the entries are read
      Then the first entry read says "Could not answer /confirm?link=[removed]"

    Scenario: A link is not found by looking it up
      Given an entry written at "2026-10-09T09:00:00Z" saying "Could not answer /confirm?link=abc.def"
      When the entries are looked up for "abc.def"
      Then no entry is read

  Rule: What the journal holds that is not a line of the site's is passed over

    The journal of the site's namespace holds the service's standard output
    and standard error, and systemd's own lines about starting and stopping
    it. A line the journal split, because it was longer than the journal
    takes as one (48K, journald's `LineMax`), is in parts that are each not
    a line of the site's. None of them is read as an entry, and none of them
    stops the rest from being read.

    Scenario: A line that is not JSON is passed over
      Given the journal holds "Started croquetscores.service - Croquet Scores."
      When the entries are read
      Then no entry is read

    Scenario: A line that is JSON but not a line of the site's is passed over
      Given the journal holds "{"unit":"croquetscores.service"}"
      When the entries are read
      Then no entry is read

    Scenario: A line the journal split is passed over
      Given a line of 60000 characters saying "Long" that the journal split
      When the entries are read
      Then no entry is read

    Scenario: Entries after a line passed over are still read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Before"
      And the journal holds "Stopping croquetscores.service - Croquet Scores..."
      And an entry written at "2026-10-09T09:01:00Z" saying "After"
      When the entries are read
      Then 2 entries are read

    Scenario: A line passed over does not count towards the number asked for
      Given an entry written at "2026-10-09T09:00:00Z" saying "Kept"
      And the journal holds "Started croquetscores.service - Croquet Scores."
      When at most 1 entry is read
      Then the first entry read says "Kept"

  Rule: A line the journal holds as bytes is read

    The journal gives what was written as bytes, rather than as text, where
    it holds a character that is not printable. It is read as the text those
    bytes are.

    Scenario: A line held as bytes is read
      Given an entry written at "2026-10-09T09:00:00Z" saying "Bell \u0007 rang" that the journal holds as bytes
      When the entries are read
      Then the first entry read says "Bell \u0007 rang"

    Scenario: A line held as bytes that are not text is passed over
      Given the journal holds bytes that are not text
      When the entries are read
      Then no entry is read

  Rule: A journal that cannot be read is a failure

    The journal is not there in development, where the site writes to a
    terminal, and on a server it may refuse an account that has not been let
    read the site's namespace. Either is said as a failure, which the page
    and the summary each say in their own way, and nothing stops the site.

    Scenario: A journal that cannot be run fails
      Given a journal that cannot be run
      When the entries are read
      Then the reading fails

    Scenario: A journal that ends in failure fails
      Given a journal that ends in failure
      When the entries are read
      Then the reading fails
