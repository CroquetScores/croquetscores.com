@postgres
Feature: Asking the people who hold the site's passwords to hand them over

  If the person who runs the site cannot, somebody technical may take it over.
  What they need is kept in a LastPass account that two people Tim chose know
  the password of, and the site is how they are asked: someone says who they
  are and why they are taking this on, and the two people are emailed what was
  said. Nothing is decided here. The two people read it, make up their own
  minds and answer the sender themselves.

  Whoever asks has an account, so that the two people are told who is asking
  and the page cannot be used by anybody who merely knows its address. The two
  addresses are a setting of the site and are written nowhere in the code,
  because the code is public and the addresses are not meant to be.

  What an email says in words, and where it tells the two people to look for
  what they need, is the email writer's, which the Rust port does not have
  yet. What is checked here is what each email is filled with, which is
  everything the writer has to go on.

  These scenarios run against Postgres, with the application's event store and
  read models, and read what was sent out of the email queue.

  Background:
    Given the application's asking for emergency access
    And the moment "2026-11-14T10:00:00Z"
    And an account "Sam Jones" at "sam@example.com"

  Rule: Both people are emailed what was said

    Scenario: The first person is emailed
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email "Email.EmergencyAccessAsked" is queued for "first@example.com"

    Scenario: The second person is emailed
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email "Email.EmergencyAccessAsked" is queued for "second@example.com"

    Scenario: The email carries what was said
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" is filled with the message "I run a croquet club and Tim asked me to look after the site"

    Scenario: The message is sent without the space round it
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "  I run a croquet club and Tim asked me to look after the site  "
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" is filled with the message "I run a croquet club and Tim asked me to look after the site"

    Scenario: The email names who asked
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" names the sender "Sam Jones"

    Scenario: The email gives the address the sender can be answered at
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" gives the sender's address "sam@example.com"

    Scenario: A reply goes to the sender
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then a reply to the email queued for "first@example.com" goes to "sam@example.com"

    Scenario: The email gives when it was asked
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" gives the moment "2026-11-14T10:00:00Z"

    Scenario: An email goes with its sender when the sender is forgotten before it is sent
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      When "Sam Jones" is forgotten
      Then nothing is queued to be sent

  Rule: The email says how old the sender's account is

    The people asked judge from it whether the account is new, so it is given
    as days for the first month, then months, then years.

    Scenario: An account begun today
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "less than a day ago"

    Scenario: An account begun a day ago
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 1 day ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "1 day ago"

    Scenario: An account begun three days ago
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 3 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "3 days ago"

    Scenario: An account begun over a month ago is given in months
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 65 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "2 months ago"

    Scenario: An account begun over a year ago is given in years
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 800 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "2 years ago"

    Scenario: An account begun thirty days ago is still given in days
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 30 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "30 days ago"

    Scenario: An account begun thirty-one days ago is given in months
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 31 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "1 month ago"

    Scenario: An account begun the day before a year is not given as twelve months
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 364 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "11 months ago"

    Scenario: An account begun a year ago is given in years
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" begun 365 days ago
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "1 year ago"

    Scenario: An account from the old site does not say how long ago it began
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com" brought over from the old site
      When "Alex Lee" asks for emergency access
      Then the email queued for "first@example.com" gives the age of the account as "on the old site, and how long ago is not known"

  Rule: A message has to be there, and short enough to read

    It is trimmed first, so that what is counted is what the people asked read.

    Scenario: A message with nothing in it is refused
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "   "
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.MessageMissing"

    Scenario: Nothing is emailed for a message with nothing in it
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "   "
      When "Sam Jones" asks for emergency access
      Then nothing is queued to be sent

    Scenario: A message of two thousand characters is let through
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And a message of 2000 characters
      When "Sam Jones" asks for emergency access
      Then the email "Email.EmergencyAccessAsked" is queued for "first@example.com"

    Scenario: A message of more than two thousand characters is refused
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And a message of 2001 characters
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.MessageTooLong"

    Scenario: A message is counted in characters and not in bytes
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And a message of 2000 characters
      And each character of the message takes more than one byte
      When "Sam Jones" asks for emergency access
      Then the email "Email.EmergencyAccessAsked" is queued for "first@example.com"

    Scenario: Space round a message is not counted
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And a message of 2000 characters
      And the message has spaces round it
      When "Sam Jones" asks for emergency access
      Then the email "Email.EmergencyAccessAsked" is queued for "first@example.com"

  Rule: Nobody is asked until the site knows who to ask

    Scenario: With no contacts set the request is refused
      Given no emergency contacts are set
      And the message "I run a croquet club and Tim asked me to look after the site"
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.NoContacts"

  Rule: One account may ask once in 48 hours

    The two people are people, and one account asking over and over is either
    a mistake or a nuisance. They may be slow to answer, away, or grieving, and
    asking again before they have had time only doubles what they have to read.
    Two days is long enough that they can answer, and a message sent with a slip
    in it is put right by answering the one already sent. What is counted is
    what the site has written to the contacts for that account, the same way
    every other email is counted.

    Scenario: A second request within 48 hours is refused
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.TooSoon"

    Scenario: A second request a minute short of 48 hours is refused
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      And 47 hours and 59 minutes have passed
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.TooSoon"

    Scenario: A second request exactly 48 hours later is let through
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      And 48 hours have passed
      When "Sam Jones" asks for emergency access
      Then 4 emails are queued

    Scenario: A second request 48 hours later is let through
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      And 48 hours and a minute have passed
      When "Sam Jones" asks for emergency access
      Then 4 emails are queued

    Scenario: Another account is not held to the first one's 48 hours
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And an account "Alex Lee" at "alex@example.com"
      And "Sam Jones" has asked for emergency access
      When "Alex Lee" asks for emergency access
      Then 4 emails are queued

  Rule: An account that cannot ask is told so before it is told to wait

    Scenario: A forgotten account that asked lately is not told to wait
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      And "Sam Jones" has asked for emergency access
      And "Sam Jones" is forgotten
      When "Sam Jones" asks for emergency access
      Then it is refused with "EmergencyAccess.NoSuchAccount"

  Rule: Somebody who is not signed in cannot ask

    Scenario: A request with no account behind it is refused
      Given the emergency contacts are at "first@example.com" and "second@example.com"
      And the message "I run a croquet club and Tim asked me to look after the site"
      When somebody signed in as no one asks for emergency access
      Then it is refused with "Command.RequestedByMissing"
