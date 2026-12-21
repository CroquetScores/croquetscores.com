@postgres
Feature: What an administrator reads and sets through the website's own interface

  An administrator reads the keys apps act with and changes their limits,
  reads the server's log, reads which tournaments are
  played in countries the world rankings do not list, and turns the site's
  database access off and on. The website's admin pages ask for each of these.

  Each is the administrator's alone, and is known by the session their browser
  holds and by nothing else: a key does not stand in for the session. A reader
  who is not signed in is told so, and a reader who is signed in and is no
  administrator is refused with `Account.NotAnAdministrator`. What is refused
  changes nothing.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "admin@example.com" has an account, confirmed, called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "someone@example.com" has an account, confirmed, called "Sam Someone"

  Rule: An administrator reads every key that works

    The list is of every account's keys, so that an administrator can choose
    the one whose limits are to change. It says whose each is and what it may
    do, and not the key itself, which only its owner was ever shown.

    Scenario: A key is listed with its label
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the list of keys holds a key labelled "An app"

    Scenario: A key is listed under the name of its account
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the key labelled "An app" is Sam Someone's

    Scenario: A key that may only read says so
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the key labelled "An app" may read
      And the key labelled "An app" may not write

    Scenario: A key that may write says so
      Given "someone@example.com" has made a key that may read and write
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the key labelled "An app" may write

    Scenario: A key says how many requests it may make
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the key labelled "An app" may make 60 requests a minute
      And the key labelled "An app" may make 10000 requests a day

    Scenario: The key itself is not in the list
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the list of keys does not hold the key itself

    Scenario: Where there are no keys the list is empty
      Given the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the list of keys is empty

    Scenario: The list is not to be kept
      Given the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in may not read it
      When the website's list of keys is asked for
      Then the website says the reader is not signed in

    Scenario: A reader who is no administrator may not read it
      Given the caller is signed in as "organiser@example.com"
      When the website's list of keys is asked for
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the website's list of keys is asked for
      Then the website says the reader is not signed in

  Rule: An administrator changes the limits of one key

    Both limits are changed together, and each is a whole number above none.
    A key that is not there, or was revoked, is refused as not found.

    Scenario: The limits are changed
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website accepts it

    Scenario: The new limits are the ones listed afterwards
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      And the limits of the key labelled "An app" are changed
      When the website's list of keys is asked for
      Then the key labelled "An app" may make 120 requests a minute
      And the key labelled "An app" may make 20000 requests a day

    Scenario: No requests a minute is refused
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      And the limits to set are 0 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website names the broken rule "ApiKeyLimits.NoneAMinute"

    Scenario: No requests a day is refused
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 0 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website names the broken rule "ApiKeyLimits.NoneADay"

    Scenario: A refused change leaves the limits as they were
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "admin@example.com"
      And the limits to set are 0 requests a minute
      And the limits to set are 20000 requests a day
      And the limits of the key labelled "An app" are changed
      When the website's list of keys is asked for
      Then the key labelled "An app" may make 60 requests a minute

    Scenario: A key nobody made is refused
      Given the caller is signed in as "admin@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of a key nobody made are changed
      Then the website refuses it with "ChangeApiKeyLimits.NoSuchApiKey"

    Scenario: A reader who is not signed in may not change them
      Given "someone@example.com" has made a key that may only read
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website says the reader is not signed in

    Scenario: A reader who is no administrator may not change them
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "organiser@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A refusal for want of being an administrator leaves the limits as they were
      Given "someone@example.com" has made a key that may only read
      And the caller is signed in as "organiser@example.com"
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      And the limits of the key labelled "An app" are changed
      And the caller is signed in as "admin@example.com"
      When the website's list of keys is asked for
      Then the key labelled "An app" may make 60 requests a minute

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      And the limits to set are 120 requests a minute
      And the limits to set are 20000 requests a day
      When the limits of the key labelled "An app" are changed
      Then the website says the reader is not signed in

  Rule: An administrator reads the server's log

    The log is the newest first, a page of no more than a thousand at a time,
    which says whether there are older entries and newer ones; the next page
    is asked for as the entries before the last one listed, and the page newer
    than it as the entries after the first. It is asked for between two times
    on Sydney's clock, and refused without both. A severity is that one and
    every more severe. The log is the site's journal,
    which keeps what it keeps: there is nothing here to clear it with.

    Scenario: An entry is listed with what it said
      Given the log has an entry "Payment refused"
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log lists the entry "Payment refused"

    Scenario: An entry says how severe it was
      Given the log has an entry "Broken" at the severity Error
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log says the entry "Broken" was at the severity "Error"

    Scenario: An entry says when it was written
      Given the log has an entry "Broken" written at "2026-10-09T09:00:00Z"
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log says the entry "Broken" was written at "2026-10-09T09:00:00Z"

    Scenario: The newest entry comes first
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the log has an entry "Later" written at "2026-10-09T09:30:00Z"
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log lists the entry "Later" before the entry "Earlier"

    Scenario: A less severe entry is left out of what is asked for at a severity
      Given the log has an entry "Chatter" at the severity Info
      And the log has an entry "Broken" at the severity Error
      And the caller is signed in as "admin@example.com"
      And the log is to be read at the severity "Error"
      When the website's log is read
      Then the log lists the entry "Broken"
      And the log does not list the entry "Chatter"

    Scenario: An entry at the severity asked for is listed
      Given the log has an entry "Careful" at the severity Warn
      And the caller is signed in as "admin@example.com"
      And the log is to be read at the severity "Warn"
      When the website's log is read
      Then the log lists the entry "Careful"

    Scenario: A more severe entry is listed too
      Given the log has an entry "Broken" at the severity Error
      And the caller is signed in as "admin@example.com"
      And the log is to be read at the severity "Warn"
      When the website's log is read
      Then the log lists the entry "Broken"

    Scenario: The log says where there are no older entries
      Given the log has an entry "Payment refused"
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log says there are no older entries

    Scenario: The log says where there are older entries
      Given the log has 1001 entries
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log lists 1000 entries
      And the log says there are older entries

    Scenario: The log is read from before an entry
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the log has an entry "Later" written at "2026-10-09T09:30:00Z"
      And the caller is signed in as "admin@example.com"
      And the log is to be read before the entry "Later"
      When the website's log is read
      Then the log lists the entry "Earlier"
      And the log does not list the entry "Later"

    Scenario: The log is read from after an entry
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the log has an entry "Later" written at "2026-10-09T09:30:00Z"
      And the caller is signed in as "admin@example.com"
      And the log is to be read after the entry "Earlier"
      When the website's log is read
      Then the log lists the entry "Later"
      And the log does not list the entry "Earlier"

    Scenario: The newest of the log says there are no newer entries
      Given the log has an entry "Payment refused"
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the log says there are no newer entries

    Scenario: The log before an entry says there are newer entries
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the log has an entry "Later" written at "2026-10-09T09:30:00Z"
      And the caller is signed in as "admin@example.com"
      And the log is to be read before the entry "Later"
      When the website's log is read
      Then the log says there are newer entries

    Scenario: An entry written before the range asked for is not listed
      Given the log has an entry "Earlier" written at "2026-10-09T09:00:00Z"
      And the caller is signed in as "admin@example.com"
      And the log is to be read from "2026-10-09T20:01" in Sydney
      When the website's log is read
      Then the log does not list the entry "Earlier"

    Scenario: An entry written after the range asked for is not listed
      Given the log has an entry "Later" written at "2026-10-09T09:00:00Z"
      And the caller is signed in as "admin@example.com"
      And the log is to be read to "2026-10-09T19:59" in Sydney
      When the website's log is read
      Then the log does not list the entry "Later"

    Scenario: A log asked for without where the range starts is refused
      Given the caller is signed in as "admin@example.com"
      And the log is to be read from no time
      When the website's log is read
      Then the website refuses it with "LogEntries.FromMissing"

    Scenario: A log asked for without where the range ends is refused
      Given the caller is signed in as "admin@example.com"
      And the log is to be read to no time
      When the website's log is read
      Then the website refuses it with "LogEntries.ToMissing"

    Scenario: A severity the log does not write in is refused
      Given the caller is signed in as "admin@example.com"
      And the log is to be read at the severity "Loud"
      When the website's log is read
      Then the website refuses it with "LogEntries.UnknownSeverity"

    Scenario: Only the entries that mention some text are listed
      Given the log has an entry "Payment refused"
      And the log has an entry "Mail sent"
      And the caller is signed in as "admin@example.com"
      And the log is to be read for entries mentioning "Payment"
      When the website's log is read
      Then the log lists the entry "Payment refused"
      And the log does not list the entry "Mail sent"

    Scenario: A log that cannot be read is refused as unreadable
      Given the log cannot be read
      And the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the website refuses it with "LogEntries.Unreadable"

    Scenario: The log is not to be kept
      Given the caller is signed in as "admin@example.com"
      When the website's log is read
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in may not read it
      When the website's log is read
      Then the website says the reader is not signed in

    Scenario: A reader who is no administrator may not read it
      Given the caller is signed in as "organiser@example.com"
      When the website's log is read
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the website's log is read
      Then the website says the reader is not signed in

  Rule: An administrator reads the tournaments played in countries the world rankings do not list

    Each sport has its own list, and a sport with no list is left out, since
    there is nothing to judge it by.

    Scenario: A tournament in a country no list names is listed
      Given the tournament is to be for the sport "ac"
      And the tournament is to be played in the country "fj"
      And "organiser@example.com" has created the tournament "Fiji Open"
      And the caller is signed in as "admin@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then that list holds the tournament "Fiji Open"

    Scenario: A tournament is listed with its country's name
      Given the tournament is to be for the sport "ac"
      And the tournament is to be played in the country "fj"
      And "organiser@example.com" has created the tournament "Fiji Open"
      And the caller is signed in as "admin@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then the country of the tournament "Fiji Open" is said to be "Fiji"

    Scenario: A tournament in a country its sport's list names is not listed
      Given the Association Croquet world rankings list names the country "Australia"
      And the tournament is to be for the sport "ac"
      And the tournament is to be played in the country "au"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the caller is signed in as "admin@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then that list does not hold the tournament "Spring Open"

    Scenario: A tournament in a country only the other sport's list names is listed
      Given the Golf Croquet world rankings list names the country "Mauritius"
      And the tournament is to be for the sport "ac"
      And the tournament is to be played in the country "mu"
      And "organiser@example.com" has created the tournament "Mauritius Open"
      And the caller is signed in as "admin@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then that list holds the tournament "Mauritius Open"

    Scenario: The list is not to be kept
      Given the caller is signed in as "admin@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in may not read it
      When the website's list of tournaments in unlisted countries is asked for
      Then the website says the reader is not signed in

    Scenario: A reader who is no administrator may not read it
      Given the caller is signed in as "organiser@example.com"
      When the website's list of tournaments in unlisted countries is asked for
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the website's list of tournaments in unlisted countries is asked for
      Then the website says the reader is not signed in

  Rule: An administrator reads whether database access is on

    The switch is kept outside the database, so that it can be asked about and
    turned back on while the database is being worked on.

    Scenario: Access that is on is said to be on
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      When the status of database access is asked of the website
      Then the website says database access is on

    Scenario: Access that is off is said to be off
      Given database access is turned off for 30 minutes
      And the caller is signed in as "admin@example.com"
      When the status of database access is asked of the website
      Then the website says database access is off

    Scenario: Access that is off says how many minutes are expected
      Given database access is turned off for 30 minutes
      And the caller is signed in as "admin@example.com"
      When the status of database access is asked of the website
      Then the website says 30 minutes are expected

    Scenario: Access that is off says the words readers are told
      Given database access is turned off for 30 minutes with the words "Back after the move to the new server"
      And the caller is signed in as "admin@example.com"
      When the status of database access is asked of the website
      Then the website says the words readers are told are "Back after the move to the new server"

    Scenario: The status is not to be kept
      Given the caller is signed in as "admin@example.com"
      When the status of database access is asked of the website
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in may not read it
      When the status of database access is asked of the website
      Then the website says the reader is not signed in

    Scenario: A reader who is no administrator may not read it
      Given the caller is signed in as "organiser@example.com"
      When the status of database access is asked of the website
      Then the website refuses it with "Account.NotAnAdministrator"

  Rule: An administrator turns database access off, moves when it is expected back, and turns it on

    Access is turned off for whole minutes, from one to the most, with words
    for readers if wanted. The answer to each of these is the status after.
    While access is off, the site answers anybody but an administrator that it
    is down for maintenance, before it asks who they are.

    Scenario: Access is turned off
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 30
      When database access is turned off through the website
      Then the website says database access is off
      And database access is off

    Scenario: Access is turned off with words for readers
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 30
      And the words to say are "Back after the move"
      When database access is turned off through the website
      Then the website says the words readers are told are "Back after the move"

    Scenario: Minutes that are not whole are refused
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 2.5
      When database access is turned off through the website
      Then the website refuses it with "DatabaseAccess.MinutesNotWhole"

    Scenario: Minutes beyond the most are refused
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 1441
      When database access is turned off through the website
      Then the website refuses it with "DatabaseAccess.MinutesOutOfRange"

    Scenario: No minutes are refused
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 0
      When database access is turned off through the website
      Then the website refuses it with "DatabaseAccess.MinutesOutOfRange"

    Scenario: Words that are too long are refused
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 30
      And the words to say are 501 characters long
      When database access is turned off through the website
      Then the website refuses it with "DatabaseAccess.WordsTooLong"

    Scenario: A refusal leaves access on
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 1441
      When database access is turned off through the website
      Then database access is on

    Scenario: Access that is off already is turned off again for the new minutes
      Given database access is turned off for 30 minutes
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 60
      When database access is turned off through the website
      Then the website says 60 minutes are expected

    Scenario: The expected return is moved
      Given database access is turned off for 30 minutes
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 90
      When the expected return is moved through the website
      Then the website says 90 minutes are expected

    Scenario: Words that are not sent are kept as they were
      Given database access is turned off for 30 minutes with the words "Back after the move"
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 90
      When the expected return is moved through the website
      Then the website says the words readers are told are "Back after the move"

    Scenario: Words that are sent take the place of the old
      Given database access is turned off for 30 minutes with the words "Back after the move"
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 90
      And the words to say are "Taking longer than we thought"
      When the expected return is moved through the website
      Then the website says the words readers are told are "Taking longer than we thought"

    Scenario: Words that are sent empty take the words away
      Given database access is turned off for 30 minutes with the words "Back after the move"
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 90
      And the words to say are ""
      When the expected return is moved through the website
      Then the website says no words are told to readers

    Scenario: The expected return of access that is on cannot be moved
      Given database access is turned on
      And the caller is signed in as "admin@example.com"
      And the minutes to say are 90
      When the expected return is moved through the website
      Then the website refuses it with "DatabaseAccess.NotOff"

    Scenario: Access is turned on
      Given database access is turned off for 30 minutes
      And the caller is signed in as "admin@example.com"
      When database access is turned on through the website
      Then the website says database access is on
      And database access is on

    Scenario Outline: A reader who is not signed in may not change database access
      Given database access is turned on
      And the minutes to say are 30
      When database access is <change> through the website
      Then the website says the reader is not signed in
      And database access is on

      Examples:
        | change      |
        | turned off  |
        | turned on   |

    Scenario Outline: A reader who is no administrator may not change database access
      Given database access is turned on
      And the caller is signed in as "organiser@example.com"
      And the minutes to say are 30
      When database access is <change> through the website
      Then the website refuses it with "Account.NotAnAdministrator"
      And database access is on

      Examples:
        | change      |
        | turned off  |
        | turned on   |

    Scenario: A reader who is no administrator is told the site is down while access is off
      Given database access is turned off for 30 minutes
      And the caller is signed in as "organiser@example.com"
      And the minutes to say are 90
      When the expected return is moved through the website
      Then the website says the site is down for maintenance

    Scenario: A reader who is not signed in is told the site is down while access is off
      Given database access is turned off for 30 minutes
      And the minutes to say are 90
      When the expected return is moved through the website
      Then the website says the site is down for maintenance

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      And the minutes to say are 30
      When database access is turned off through the website
      Then the website says the reader is not signed in
