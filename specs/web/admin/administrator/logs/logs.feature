@browser @postgres
Feature: The page where an administrator reads the server's log

  The page at /admin/administrator/logs is one of the administrator's pages
  (`administrator.feature`), under their section bar
  (`administrator_sections.feature`). It shows the server's log as the site's
  journal keeps it (`log_entries.feature`), so that an administrator can look
  up what happened without being on the machine, most often from the
  reference a reader was shown on an error page.

  It is headed Logs, and lists an entry for each line, newest first, in
  columns: how severe it was, when it was written, the id of the request it
  was written for, and what it said, the severity first so that the eye can
  run down it for the errors. When is in Sydney's time, AEDT in summer and
  AEST in winter, as the site's people read a clock, and to the second, with
  its date, since the log goes back 90 days. The request's id is the one an
  administrator looks up to see the rest of that request, so it is in the
  list and not only in the details, and is a link to the page narrowed to it
  from Trace, every line of that request and no other; a line written for no
  request leaves its column empty.

  Every column is in the one font, at the one size and weight, a font whose
  characters are all one width, so that the columns line up and none draws
  the eye more than another by its shape. Every column is also in the colour of
  the entry's severity, so that the eye can run down the page for the ones that
  matter. The entries are packed close, a line each with little space
  between, so that a page of them can be read at a glance. On a phone what it
  said is below the rest, as there is no width for it beside them.

  What went wrong is sometimes said over several lines. Each is shown on a
  line of its own, in the list and in the details, since run together, or with
  the line breaks written out as "\n", they are hard to read. Such an entry is
  as many lines tall as what it said, the only one that is taller than the
  rest for a reason other than the width of the screen.

  The page shows 1,000 entries at most (`log_entries.feature`). Where there
  are older ones, a link below the list goes to the next 1,000 before the last
  one shown, and where there are newer ones, a link goes to the 1,000 after
  the first one shown; both are narrowed as the page is. A page that is not
  the newest also has a link back to the newest. The address carries where
  the page starts, so any page can be linked to as the first can. The line's other
  details are not in the list, because there are a great many of them; an
  entry is pressed to open and show them all, and pressed again to close.

  Above the list are the three ways to narrow it: the range of time it was
  written in, From and To; a severity, which shows that severity and every
  more severe one; and a box to look up text in. They are
  a form that is sent with the Show button, so the page works the same
  whether it has been read once or is being returned to, and the address
  carries them
  (`/admin/administrator/logs?from=2026-10-09T08:00&to=2026-10-10T08:00&severity=Warn&text=9f1c`),
  which is how an administrator is sent a link to what to look at. The severity
  starts at Warn, since what an administrator comes to the log for is what
  went wrong, and Trace, which is all of it, is one choice away.

  From and To are each a date and a time to the minute, on Sydney's clock
  wherever the administrator is, as the entries' own times are, so that a
  time read in the list can be entered as it is read. The log keeps its
  times in UTC, and the site works out the moments meant
  (`log_entries.feature`). Both have to be entered. Opened at an address
  that has not both, the page starts at the last 24 hours: To is the minute
  it was opened in and From is 24 hours before. A reference from longer ago
  is found by moving From back. Every link on the page carries its range, so
  that the pages of a list are all of the one list, however long is spent
  reading it; opening Logs again is what brings the range up to now.

  Below Warn are the lines the site writes for every request at Info: the
  address asked for, the address the request came from, and the request's
  id, which every line written for that request carries. An error's entry
  carries the reference the reader was shown and the request's id, so an
  administrator who looks up the reference, then the request's id at Info,
  sees the whole of that request.

  On a screen as wide as a desktop's, From, To, the severity, the box and
  the Show button are in one row, since stacked they leave most of the width
  empty and push the log down the page. On a phone they stay stacked.

  The journal is not there in development, and on a server it can refuse the
  site. The page then says that the log cannot be read, which is not the
  same as there being nothing in it.

  The log can take a while to read, and until it has been the page would show
  nothing below the Show button, which looks the same as a page that has
  failed. So it says "Reading log file" there, beside a wheel that spins, and
  takes both away before it shows what it read.

  A reader who is not an administrator is told the page is not found, as they
  are of every page of the administrator's (`administrator.feature`).

  The admin draws the page itself, so every scenario here runs scripts, and it
  is read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "admin@example.com" has an account, confirmed, with the password "another horse battery staple"
    And "admin@example.com" has been given the role "Administrator"
    And the reader has signed in as "admin@example.com" with the password "another horse battery staple"

  Rule: The page lists the entries of the log

    Scenario: The page is headed by its name
      When the page at "/admin/administrator/logs" is opened
      Then the page's heading is "Logs"

    Scenario: An entry says what it said
      Given the log has an entry "Payment refused"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry says "Payment refused"

    Scenario: An entry says how severe it was
      Given the log has an entry "Broken" at the severity Error
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's severity is "Error"

    Scenario: An entry's columns are its severity, when, its request's id and what it said
      Given the log has an entry "Broken" at the severity Error for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry shows its severity, when it was written, its request's id and what it said, in that order

    Scenario: An entry says when it was written
      Given the log has an entry "Broken" written at "2026-10-09T09:00:00Z"
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is opened
      Then the entry "Broken" was written at "2026-10-09T09:00:00Z"

    Scenario: When an entry was written is shown in Sydney's summer time
      Given the log has an entry "Broken" written at "2026-12-21T06:13:52Z"
      When the page at "/admin/administrator/logs?from=2026-12-21T00:00&to=2026-12-22T00:00" is opened
      Then the entry "Broken" shows it was written at "2026-12-21 17:13:52"

    Scenario: When an entry was written is shown in Sydney's winter time
      Given the log has an entry "Broken" written at "2026-07-01T06:13:52Z"
      When the page at "/admin/administrator/logs?from=2026-07-01T00:00&to=2026-07-02T00:00" is opened
      Then the entry "Broken" shows it was written at "2026-07-01 16:13:52"

    Scenario: An entry shows the id of the request it was written for
      Given the log has an entry "incoming request" at the severity Warn for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's request's id is "req-k3x9p2m7qa"

    Scenario: An entry shows the id of the request a failure carried
      Given the log has an entry "Request failed" whose details name the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's request's id is "req-k3x9p2m7qa"

    Scenario: An entry written for no request shows no request's id
      Given the log has an entry "Server listening" at the severity Warn
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's request's id is empty

    Scenario: An entry's request's id links to the page narrowed to that request
      Given the log has an entry "Broken" written at "2026-10-09T09:00:00Z" for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is opened
      Then the first entry's request's id links to "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00&severity=Trace&text=req-k3x9p2m7qa"

    Scenario: The newest entry is first
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the log has an entry "Later" written at "2026-10-09T09:30:00Z"
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is opened
      Then the entry "Later" comes before the entry "Earlier"

    Scenario: An entry opens to show the rest of what it carried
      Given the log has an entry "Unhandled error" with the reference "9f1c"
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details include "9f1c"

    Scenario: An entry's details are hidden until it is pressed
      Given the log has an entry "Unhandled error" with the reference "9f1c"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's details are hidden

    Scenario: The page says so where there is nothing to show
      When the page at "/admin/administrator/logs" is opened
      Then the page says there are no log entries

    Scenario: The page does not say so where there is something to show
      Given the log has an entry "Payment refused"
      When the page at "/admin/administrator/logs" is opened
      Then the page does not say there are no log entries

    Scenario: The page says so where the log cannot be read
      Given the log cannot be read
      When the page at "/admin/administrator/logs" is opened
      Then the page says the log cannot be read

    Scenario: A log that cannot be read is not said to be empty
      Given the log cannot be read
      When the page at "/admin/administrator/logs" is opened
      Then the page does not say there are no log entries

  Rule: The page says so while the log is being read

    It says so each time it reads the log, and not only the first: a link to
    older entries takes the entries away and reads the log again. What it said
    is gone before the answer is shown, whether that is entries, none, or that
    the log cannot be read, so that the page never says it is still reading
    what it has already shown.

    Scenario: The page says the log is being read
      Given the log is slow to be read
      When the page at "/admin/administrator/logs" is opened
      Then the page says it is "Reading log file"

    Scenario: A wheel spins while the log is being read
      Given the log is slow to be read
      When the page at "/admin/administrator/logs" is opened
      Then the page shows a spinning wheel

    Scenario: The wheel is still for a reader who asked for less motion
      Given a browser that asks for less motion
      And the log is slow to be read
      When the page at "/admin/administrator/logs" is opened
      Then the page shows a wheel that is still

    Scenario: The page does not say there are no entries while the log is being read
      Given the log is slow to be read
      When the page at "/admin/administrator/logs" is opened
      Then the page says it is "Reading log file"
      And the page does not yet say there are no log entries

    Scenario: The words are gone once the entries are shown
      Given the log has an entry "Payment refused"
      And the log is slow to be read
      And the page at "/admin/administrator/logs" is open
      When the log has been read
      Then the first entry says "Payment refused"
      And the page does not say "Reading log file"

    Scenario: The wheel is gone once the entries are shown
      Given the log has an entry "Payment refused"
      And the log is slow to be read
      And the page at "/admin/administrator/logs" is open
      When the log has been read
      Then the first entry says "Payment refused"
      And the page shows no wheel

    Scenario: The words are gone where there is nothing to show
      Given the log is slow to be read
      And the page at "/admin/administrator/logs" is open
      When the log has been read
      Then the page says there are no log entries
      And the page does not say "Reading log file"

    Scenario: The words are gone where the log cannot be read
      Given the log cannot be read
      And the log is slow to be read
      And the page at "/admin/administrator/logs" is open
      When the log has been read
      Then the page says the log cannot be read
      And the page does not say "Reading log file"

    Scenario: The page says the log is being read when older entries are asked for
      Given the log has 1001 entries
      And the page at "/admin/administrator/logs" is open
      And the page shows 1000 entries
      And the log is slow to be read
      When the link to older entries is pressed
      Then the page says it is "Reading log file"

  Rule: The entries can be narrowed

    Scenario: The severity starts at Warn
      When the page at "/admin/administrator/logs" is opened
      Then the severity is "Warn"

    Scenario: An entry less severe than Warn is not shown to start with
      Given the log has an entry "Chatter" at the severity Info
      When the page at "/admin/administrator/logs" is opened
      Then the page says there are no log entries

    Scenario: An entry at Warn is shown to start with
      Given the log has an entry "Careful" at the severity Warn
      When the page at "/admin/administrator/logs" is opened
      Then the first entry says "Careful"

    Scenario: Every entry is shown when Trace is chosen
      Given the log has an entry "Chatter" at the severity Debug
      And the page at "/admin/administrator/logs" is open
      When the severity "Trace" is chosen
      And the Show button is pressed
      Then an entry says "Chatter"

    Scenario: A less severe entry is not shown
      Given the log has an entry "Careful" at the severity Warn
      And the page at "/admin/administrator/logs" is open
      When the severity "Error" is chosen
      And the Show button is pressed
      Then the page says there are no log entries

    Scenario: Text is looked up
      Given the log has an entry "Payment refused"
      And the log has an entry "Server listening"
      And the page at "/admin/administrator/logs" is open
      When "refused" is entered to look up
      And the Show button is pressed
      Then the first entry says "Payment refused"

    Scenario: Text that is looked up is kept in its box
      Given the page at "/admin/administrator/logs" is open
      When "refused" is entered to look up
      And the Show button is pressed
      Then the text to look up is "refused"

    Scenario: Narrowing is in the address
      Given the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      When the severity "Error" is chosen
      And "9f1c" is entered to look up
      And the Show button is pressed
      Then the address is "/admin/administrator/logs"
      And the address's search is "?from=2026-10-09T00:00&to=2026-10-10T00:00&severity=Error&text=9f1c"

    Scenario: An address that narrows is opened narrowed
      Given the log has an entry "Chatter" at the severity Debug
      When the page at "/admin/administrator/logs?severity=Error" is opened
      Then the severity is "Error"

    Scenario: An address that narrows shows only what it narrows to
      Given the log has an entry "Chatter" at the severity Debug
      When the page at "/admin/administrator/logs?severity=Error" is opened
      Then the page says there are no log entries

    Scenario: A severity the log does not write in is opened as Warn
      When the page at "/admin/administrator/logs?severity=Loud" is opened
      Then the severity is "Warn"

  Rule: The entries are those of a range of time

    Scenario: To starts at now, on Sydney's clock
      When the page at "/admin/administrator/logs" is opened
      Then To is the minute it is in Sydney

    Scenario: From starts 24 hours before To
      When the page at "/admin/administrator/logs" is opened
      Then From is 24 hours before To

    Scenario: An entry of the last 24 hours is shown to start with
      Given the log has an entry "Recent" written 23 hours ago
      When the page at "/admin/administrator/logs" is opened
      Then the first entry says "Recent"

    Scenario: An entry from before the last 24 hours is not shown to start with
      Given the log has an entry "Old" written 25 hours ago
      When the page at "/admin/administrator/logs" is opened
      Then the page says there are no log entries

    Scenario: An entry written in the minute the page is opened is shown
      Given the log has an entry "Just now"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry says "Just now"

    Scenario: A range that is entered shows the entries written in it
      Given the log has an entry "Payment refused" written at "2026-10-09T09:00:00Z"
      And the page at "/admin/administrator/logs" is open
      When From is entered as "2026-10-09T20:00"
      And To is entered as "2026-10-09T20:00"
      And the Show button is pressed
      Then the first entry says "Payment refused"

    Scenario: A range that is entered is on Sydney's clock wherever the administrator is
      Given a browser in the time zone "Europe/London"
      And the log has an entry "Payment refused" written at "2026-10-09T09:00:00Z"
      And the page at "/admin/administrator/logs" is open
      When From is entered as "2026-10-09T20:00"
      And To is entered as "2026-10-09T20:00"
      And the Show button is pressed
      Then the first entry says "Payment refused"

    Scenario: To starts on Sydney's clock wherever the administrator is
      Given a browser in the time zone "Europe/London"
      When the page at "/admin/administrator/logs" is opened
      Then To is the minute it is in Sydney

    Scenario: An address with a range is opened with its From
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is opened
      Then From is "2026-10-09T00:00"

    Scenario: An address with a range is opened with its To
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is opened
      Then To is "2026-10-10T00:00"

    Scenario: An address without To is opened at the last 24 hours
      When the page at "/admin/administrator/logs?from=2026-10-09T00:00" is opened
      Then To is the minute it is in Sydney
      And From is 24 hours before To

    Scenario: An address without From is opened at the last 24 hours
      When the page at "/admin/administrator/logs?to=2026-10-10T00:00" is opened
      Then To is the minute it is in Sydney
      And From is 24 hours before To

    Scenario: An address whose range is not a date and a time is opened at the last 24 hours
      When the page at "/admin/administrator/logs?from=yesterday&to=today" is opened
      Then To is the minute it is in Sydney
      And From is 24 hours before To

    Scenario: The form is not sent without From
      Given the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      When From is emptied
      And the Show button is pressed
      Then the address's search is still "?from=2026-10-09T00:00&to=2026-10-10T00:00"

    Scenario: The form is not sent without To
      Given the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      When To is emptied
      And the Show button is pressed
      Then the address's search is still "?from=2026-10-09T00:00&to=2026-10-10T00:00"

    Scenario Outline: The form is not sent with a year of more than four digits
      Given the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      When <end> is entered as "20266-10-09T20:00"
      And the Show button is pressed
      Then the address's search is still "?from=2026-10-09T00:00&to=2026-10-10T00:00"

      Examples:
        | end  |
        | From |
        | To   |

    Scenario: A range that ends before it starts is said to be so
      When the page at "/admin/administrator/logs?from=2026-10-10T00:00&to=2026-10-09T00:00" is opened
      Then the page says the range ends before it starts

    Scenario: The older entries are of the same range
      Given the log has 1001 entries written from "2026-10-09T09:00:00Z"
      And the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      When the link to older entries is pressed
      Then From is "2026-10-09T00:00"
      And To is "2026-10-10T00:00"

    Scenario: The newer entries are of the same range
      Given the log has 1001 entries written from "2026-10-09T09:00:00Z"
      And the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00" is open
      And the link to older entries has been pressed
      When the link to newer entries is pressed
      Then From is "2026-10-09T00:00"
      And To is "2026-10-10T00:00"

  Rule: The lines of a request can be shown whole

    Scenario: A request's line at Info is not shown to start with
      Given the home page has been asked for
      When the page at "/admin/administrator/logs" is opened
      Then no entry says "incoming request"

    Scenario: A request's line at Info is shown when Info is chosen
      Given the home page has been asked for
      And the page at "/admin/administrator/logs" is open
      When the severity "Info" is chosen
      And the Show button is pressed
      Then an entry says "incoming request"

    Scenario: A request's line says the address it asked for
      Given the home page has been asked for
      And the page at "/admin/administrator/logs?severity=Info&text=incoming" is open
      When the entry "incoming request" for the address "/" is pressed
      Then its details include the address "/"

    Scenario: A request's line says where the request came from
      Given the home page has been asked for
      And the page at "/admin/administrator/logs?severity=Info&text=incoming" is open
      When the entry "incoming request" for the address "/" is pressed
      Then its details include where the request came from

    Scenario: Looking up a request's id at Info shows the line the request was logged with
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is entered to look up
      And the severity "Info" is chosen
      And the Show button is pressed
      Then an entry says "incoming request"

    Scenario: Looking up a request's id at Info shows what went wrong in it
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is entered to look up
      And the severity "Info" is chosen
      And the Show button is pressed
      Then an entry says "Request failed"

    Scenario: Looking up a request's id at Info shows the line the request was completed with
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is entered to look up
      And the severity "Info" is chosen
      And the Show button is pressed
      Then an entry says "request completed"

    Scenario: Pressing a request's id shows the line the request was logged with
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is pressed
      Then an entry says "incoming request"

    Scenario: Pressing a request's id shows the line the request was completed with
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is pressed
      Then an entry says "request completed"

    Scenario: Pressing a request's id narrows the address to it
      Given the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is pressed
      Then the address's search is the request's id of the entry "Request failed" from Trace

    Scenario: Pressing a request's id shows no line of another request
      Given the home page has been asked for
      And the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is pressed
      Then no entry is for the address "/"

    Scenario: Looking up a request's id shows no line of another request
      Given the home page has been asked for
      And the register page has been sent a form from another site
      And the page at "/admin/administrator/logs" is open
      When the request's id of the entry "Request failed" is entered to look up
      And the severity "Info" is chosen
      And the Show button is pressed
      Then no entry is for the address "/"

  Rule: The entries are packed close

    Scenario: Every column of an entry is in the same font, size and weight
      Given the log has an entry "Payment refused" at the severity Error for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's columns are all in the same font, size and weight

    Scenario: On a desktop an entry is one line
      Given a viewport 1200 pixels wide
      And the log has an entry "Payment refused" at the severity Warn for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry is one line tall

    Scenario: On a phone what an entry said is below the rest
      Given the log has an entry "Payment refused" at the severity Warn for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's message is below its severity

    Scenario: On a phone an entry is two lines
      Given the log has an entry "Payment refused" at the severity Warn for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry is two lines tall

  Rule: A line break in what was said is shown as one

    Scenario: What an entry said over two lines is shown on two lines
      Given a log message whose first line is "Payment refused"
      And its second line is "The card has expired"
      And the log has an entry that says the message
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's message shows "The card has expired" on the line below "Payment refused"

    Scenario: What a failure said over two lines is shown on two lines in the details
      Given a log message whose first line is "Payment refused"
      And its second line is "The card has expired"
      And the log has an entry "Request failed" whose failure says the message
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details show "The card has expired" on the line below "Payment refused"

    Scenario: A line break is not written out in the details
      Given a log message whose first line is "Payment refused"
      And its second line is "The card has expired"
      And the log has an entry "Request failed" whose failure says the message
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details do not write out a line break

    Scenario: A mail server's line break is not written out in the details
      Given a log message whose first line is "Payment refused"
      And its second line is "The card has expired"
      And the log has an entry "Request failed" whose failure says the message as a mail server ends its lines
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details do not write out a line break

    Scenario: A backslash before an n is not taken for a line break
      Given the log has an entry "Request failed" whose failure names the file "C:\names.csv"
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details show the file "C:\names.csv" on one line

  Rule: An entry is in the colour of its severity

    The whole line is coloured and not only the severity's name, so that an
    error is seen from any part of it. Trace is gray, Debug black, Info green,
    Warn orange, Error red and Fatal purple: the colours of a log viewer
    administrators already read, so there is nothing new to learn. In light
    they are those colours exactly, though orange on white is fainter than the
    site asks of its text; the severity's name is there to be read as well, so
    nothing is said by colour alone.

    In dark, black and purple would be lost on the dark panel, so Debug is
    white and the others but orange are lighter shades of the same colours.

    The request's id is in the entry's colour too, and is underlined, so that
    it is still seen to be a link. The details an entry opens to show are in
    the page's ordinary ink, since they are read at length.

    Scenario Outline: In light every column of an entry is in its severity's colour
      Given a machine that prefers light
      And the log has an entry "Payment refused" at the severity <severity> for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs?severity=Trace" is opened
      Then the columns of the entry "Payment refused" are all in the colour "<colour>"

      Examples:
        | severity | colour             |
        | Trace    | rgb(128, 128, 128) |
        | Debug    | rgb(0, 0, 0)       |
        | Info     | rgb(0, 128, 0)     |
        | Warn     | rgb(255, 165, 0)   |
        | Error    | rgb(255, 0, 0)     |
        | Fatal    | rgb(128, 0, 128)   |

    Scenario Outline: In dark every column of an entry is in its severity's colour
      Given a machine that prefers dark
      And the log has an entry "Payment refused" at the severity <severity> for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs?severity=Trace" is opened
      Then the columns of the entry "Payment refused" are all in the colour "<colour>"

      Examples:
        | severity | colour             |
        | Trace    | rgb(160, 160, 160) |
        | Debug    | rgb(255, 255, 255) |
        | Info     | rgb(76, 192, 76)   |
        | Warn     | rgb(255, 165, 0)   |
        | Error    | rgb(255, 107, 107) |
        | Fatal    | rgb(214, 140, 214) |

    Scenario: An entry's request's id is underlined
      Given the log has an entry "Payment refused" at the severity Error for the request "req-k3x9p2m7qa"
      When the page at "/admin/administrator/logs" is opened
      Then the first entry's request's id is underlined

    Scenario: An entry's details are in the page's ordinary ink
      Given a machine that prefers light
      And the log has an entry "Payment refused" at the severity Error
      And the page at "/admin/administrator/logs" is open
      When the first entry is pressed
      Then the first entry's details are in the colour "rgb(22, 24, 28)"

  Rule: The entries are shown 1,000 to a page

    Scenario: A page shows no more than 1000 entries
      Given the log has 1001 entries
      When the page at "/admin/administrator/logs" is opened
      Then the page shows 1000 entries

    Scenario: Where there are older entries, the page links to them
      Given the log has 1001 entries
      When the page at "/admin/administrator/logs" is opened
      Then the page has a link to older entries

    Scenario: Where there are no older entries, the page has no link to them
      Given the log has an entry "Payment refused"
      When the page at "/admin/administrator/logs" is opened
      Then the page has no link to older entries

    Scenario: The link to older entries shows the entries before the last one shown
      Given the log has an entry "Oldest" written 1 hour ago
      And the log has 1000 entries
      And the page at "/admin/administrator/logs" is open
      When the link to older entries is pressed
      Then the first entry says "Oldest"

    Scenario: The older entries are narrowed as the page was
      Given the log has 1001 entries at the severity Error
      And the page at "/admin/administrator/logs?severity=Error" is open
      When the link to older entries is pressed
      Then the severity is "Error"

    Scenario: The newest entries have no link back to the newest
      Given the log has an entry "Payment refused"
      When the page at "/admin/administrator/logs" is opened
      Then the page has no link to the newest entries

    Scenario: Older entries link back to the newest, narrowed as they are
      Given the log has 1001 entries at the severity Error written from "2026-10-09T09:00:00Z"
      And the page at "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00&severity=Error" is open
      When the link to older entries is pressed
      Then the link to the newest entries goes to "/admin/administrator/logs?from=2026-10-09T00:00&to=2026-10-10T00:00&severity=Error&text="

    Scenario: The newest entries have no link to newer entries
      Given the log has an entry "Payment refused"
      When the page at "/admin/administrator/logs" is opened
      Then the page has no link to newer entries

    Scenario: Older entries link to newer entries
      Given the log has 1001 entries
      And the page at "/admin/administrator/logs" is open
      When the link to older entries is pressed
      Then the page has a link to newer entries

    Scenario: The link to newer entries shows the entries after the first one shown
      Given the log has an entry "Oldest" written 1 hour ago
      And the log has 1000 entries
      And the page at "/admin/administrator/logs" is open
      And the link to older entries has been pressed
      When the link to newer entries is pressed
      Then the page shows 1000 entries
      And no entry says "Oldest"

    Scenario: The newer entries are narrowed as the page was
      Given the log has 1001 entries at the severity Error
      And the page at "/admin/administrator/logs?severity=Error" is open
      And the link to older entries has been pressed
      When the link to newer entries is pressed
      Then the severity is "Error"

  Rule: The controls share a row where there is width for it

    Scenario: On a desktop From is in the severity's row
      Given a viewport 1200 pixels wide
      When the page at "/admin/administrator/logs" is opened
      Then From is in the severity's row

    Scenario: On a desktop To is in the severity's row
      Given a viewport 1200 pixels wide
      When the page at "/admin/administrator/logs" is opened
      Then To is in the severity's row

    Scenario: On a desktop the text box is in the severity's row
      Given a viewport 1200 pixels wide
      When the page at "/admin/administrator/logs" is opened
      Then the text box is in the severity's row

    Scenario: On a desktop the Show button is in the severity's row
      Given a viewport 1200 pixels wide
      When the page at "/admin/administrator/logs" is opened
      Then the Show button is in the severity's row

    Scenario: On a phone the Show button is below the severity
      When the page at "/admin/administrator/logs" is opened
      Then the Show button is below the severity

  Rule: There is nothing to prune

    The journal keeps what it keeps, and the site cannot remove a line from
    it, so the page offers no way to.

    Scenario: The page has no Prune button
      When the page at "/admin/administrator/logs" is opened
      Then the page has no Prune button

  Rule: The page is in the reader's language

    Scenario: The heading is in the reader's language
      Given a browser that asks for "en-XA"
      When the page at "/admin/administrator/logs" is opened
      Then the page's heading is in the test locale

    Scenario: From's label is in the reader's language
      Given a browser that asks for "en-XA"
      When the page at "/admin/administrator/logs" is opened
      Then From's label is in the test locale

    Scenario: To's label is in the reader's language
      Given a browser that asks for "en-XA"
      When the page at "/admin/administrator/logs" is opened
      Then To's label is in the test locale

    Scenario: The words shown while the log is being read are in the reader's language
      Given a browser that asks for "en-XA"
      And the log is slow to be read
      When the page at "/admin/administrator/logs" is opened
      Then the words shown while the log is being read are in the test locale

    Scenario: The link to newer entries is in the reader's language
      Given a browser that asks for "en-XA"
      And the log has 1001 entries
      And the page at "/admin/administrator/logs" is open
      When the link to older entries is pressed
      Then the link to newer entries is in the test locale

    Scenario: The link to older entries is in the reader's language
      Given a browser that asks for "en-XA"
      And the log has 1001 entries
      When the page at "/admin/administrator/logs" is opened
      Then the link to older entries is in the test locale
