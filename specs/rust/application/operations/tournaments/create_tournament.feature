@postgres
Feature: Creating a tournament

  Any reader signed in can create a tournament. They are signed in to a
  confirmed account, since nothing else can be signed in to, and that account
  is who created it: which account that is, is the web layer's to say, from
  the session, and nothing a reader types can name another. Whoever creates a
  tournament is its first manager, and only its managers can do anything to it
  afterwards (`domain/tournaments/tournament/only_managers.feature`), so that
  nobody can change a tournament somebody else is running.

  A tournament is created on the website the request came to, which is the
  web layer's to say as well: a reader on Gateball Scores creates a Gateball
  Scores tournament. The tournament is given a new id, and the answer is the
  tournament's id and the address it is found at, so that the reader can be
  taken to it.

  Each value the request carries is asked its own rules on the way in, as
  every command's are, and a request that breaks one is refused with
  `Request.Invalid` and the first rule it breaks, before anything else is
  done. The country is found among the countries there are, and one there is
  not is refused as `CreateTournament.NoSuchCountry`. What the tournament asks
  of the values together — a sport its site offers, a finish no earlier than
  the start, a region of its country, and the rest — is the tournament's to
  refuse, with its own codes, and is specified with it
  (`domain/tournaments/tournament/create`).

  Whether an address is taken is not the tournament's to know. The
  application knows every address any tournament has been found at, not only
  where each is found now, since an old address still leads to its tournament
  and must not be given to another. An address that is taken is followed by
  "-01" and on, as the tournament says.

  An account that has been forgotten creates nothing, and is refused with
  `Account.Forgotten`: a session is ended when its account is forgotten, so
  this is a request that raced the forgetting. The account is named by the
  session, so one that is no account's id is a mistake in whatever asked, and
  is refused.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: A sound request creates a tournament

    Scenario: The tournament is created as it was asked for
      Given the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament is called "Spring Open"

    Scenario: The tournament is kept
      Given the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament it answered with is kept

    Scenario: The answer says where the tournament is found
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the sport "ac"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2026/ac/spring-open"

    Scenario: Whoever creates the tournament manages it
      Given the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the account for "organiser@example.com" manages the tournament

    Scenario: Creating the tournament is recorded as done by whoever asked
      Given the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament's creation was caused by the account for "organiser@example.com"

    Scenario: Creating the tournament is recorded as done at the moment it was asked
      Given the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament's creation happened at "2026-09-26T10:00:00.000Z"

    Scenario: Each tournament created is given an id of its own
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament name "Autumn Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the two tournaments have different ids

  Rule: The tournament is what the request says it is

    Scenario: The tournament finishes when the request says
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-04T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament finishes at "2026-10-04T00:00:00.000Z"

    Scenario: The tournament is played in the format the request says
      Given the tournament is to be played as "Teams"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament is played as "Teams"

    Scenario: The tournament draws level tests where the request says
      Given the tournament is to be played as "Teams"
      And the tournament is to draw level tests
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament draws level tests

    Scenario: The tournament is played in the country the request says
      Given the tournament is to be played in the country "nz"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament is played in the country "nz"

    Scenario: The tournament is played in the region the request says
      Given the tournament is to be played in the region "nsw"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament is played in the region "nsw"

    Scenario: The tournament has the subtitle the request says
      Given the request says the subtitle is "Held at Kooyong"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament's subtitle is "Held at Kooyong"

  Rule: A tournament is created on the website the request came to

    Scenario Outline: The tournament is on the website the request came to
      Given the request came to "<website>"
      And the sport "<sport>"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament is on the website "<website>"

      Examples:
        | website            | sport |
        | croquetscores.com  | ac    |
        | gateballscores.com | gb    |

    Scenario: A sport the website's site does not offer is refused as the tournament refuses it
      Given the request came to "croquetscores.com"
      And the sport "gb"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Tournament.SportNotOffered"

  Rule: Each value must break none of its own rules

    Scenario Outline: A value that breaks a rule is refused for it
      Given the request says the <field> is "<value>"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | field    | value       | code                           |
        | name     |             | TournamentName.Missing         |
        | name     | spring open | TournamentName.AllLowerCase    |
        | name     | ?????       | TournamentName.NoLetterOrDigit |
        | starts   | soon        | ReadOnlyDate.Unreadable        |
        | finishes | later       | ReadOnlyDate.Unreadable        |
        | format   | Doubles     | TournamentFormat.Unknown       |
        | sport    | xx          | Sport.Unknown                  |
        | country  | zz          | CreateTournament.NoSuchCountry |

    Scenario: A subtitle longer than a subtitle may be is refused for it
      Given the request says the subtitle is 2001 characters long
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TournamentSubtitle.TooLong"

    Scenario: A request that breaks a rule creates nothing
      Given the request says the name is "spring open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then no tournament is kept

  Rule: A moment is read in the one form the web's dates share

    A form sends a day alone, and an app may send a moment to the minute, the
    second or a fraction of one, at any offset: each is the web's standard form
    of a date, and is read as the language the site was first written in reads
    it, a day alone as its first moment and a fraction to the millisecond.

    Anything else is refused. That language also reads other forms, but by
    guesses its engine makes, such as a month's 30 February being its 2 March
    and 03/10/2026 being in March, or by the clock of the server it runs on,
    for a moment without an offset, and a request does not mean whatever those
    guesses make of it.

    Scenario Outline: A start written as <written> is read as the moment it is
      Given the request says the starts is "<written>"
      And the request says the finishes is "2026-10-05T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the tournament starts at "<moment>"

      Examples:
        | written                       | moment                   |
        | 2026-10-03                    | 2026-10-03T00:00:00.000Z |
        | 2024-02-29                    | 2024-02-29T00:00:00.000Z |
        | 2026-10-03T09:30Z             | 2026-10-03T09:30:00.000Z |
        | 2026-10-03T09:30:15Z          | 2026-10-03T09:30:15.000Z |
        | 2026-10-03T23:59:59Z          | 2026-10-03T23:59:59.000Z |
        | 2026-10-03T09:30:15.250Z      | 2026-10-03T09:30:15.250Z |
        | 2026-10-03T09:30:15.1Z        | 2026-10-03T09:30:15.100Z |
        | 2026-10-03T09:30:15.12399Z    | 2026-10-03T09:30:15.123Z |
        | 2026-10-03T09:30:15.250+10:00 | 2026-10-02T23:30:15.250Z |
        | 2026-10-03T09:30:15-02:30     | 2026-10-03T12:00:15.000Z |
        | 2026-10-03t09:30z             | 2026-10-03T09:30:00.000Z |

    Scenario Outline: A start written as <written> is refused for it
      Given the request says the starts is "<written>"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Request.Invalid"
      And the first rule broken is "ReadOnlyDate.Unreadable"

      Examples:
        | written                   |
        | 2026-13-03                |
        | 2026-00-03                |
        | 2026-10-00                |
        | 2026-02-30                |
        | 2025-02-29                |
        | 2026-04-31                |
        | 2026-10-03T24:00Z         |
        | 2026-10-03T09:60Z         |
        | 2026-10-03T09:30:60Z      |
        | 2026-10-03T09:30:15.Z     |
        | 2026-10-03T09:30+10:60    |
        | 2026-10-03T09:30+24:00    |
        | 2026-10-03 09:30Z         |
        | 2026-10-03T09:30+1        |
        | 2026-10-03T09:30          |
        | 2026-10-3                 |
        | 2026-10                   |
        | 03/10/2026                |
        | 2026-10-03T09:30.5Z       |
        | 2026-10-03T09:30-15Z      |
        | 2026-10-03T09:30:15.123xZ |
        | 2026-10-03T09:30+10x00    |
        | 2026-10-03T09:30+1a:00    |
        | 2026-10-03T09:30++5:00    |
        | 2026-10-03T24:00:00Z      |
        | +002026-10-03             |
        | 2026-10-03T09:3é:1.0Z     |
        | ２026-10-03                |

  Rule: What the tournament asks of the values together is the tournament's to refuse

    Scenario: A finish before the start is refused as the tournament refuses it
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-02T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Tournament.FinishesBeforeStarts"

    Scenario: A start in the year after next is refused as the tournament refuses it
      Given the tournament is to start at "2028-01-01T00:00:00Z"
      And the tournament is to finish at "2028-01-02T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Tournament.StartsAfterNextYear"

    Scenario: A finish in the year after next is refused as the tournament refuses it
      Given the tournament is to start at "2027-12-31T00:00:00Z"
      And the tournament is to finish at "2028-01-01T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is refused with "Tournament.FinishesAfterNextYear"

    Scenario: A tournament the tournament refuses is not kept
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-02T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then no tournament is kept

  Rule: A tournament is not found at an address any tournament has had

    Scenario: An address another tournament is found at is followed by "-01"
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2026-11-07T00:00:00Z"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2026/ac/spring-open-01"

    Scenario: An address another tournament was once found at is taken too
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament has been moved to the sport "gc"
      And the tournament is to start at "2026-11-07T00:00:00Z"
      And the sport "ac"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2026/ac/spring-open-01"

    Scenario: An address another tournament was moved to is taken
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament has been moved to the sport "gc"
      And the tournament is to start at "2026-11-07T00:00:00Z"
      And the sport "gc"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2026/gc/spring-open-01"

    Scenario: An address taken in another year does not count
      Given the tournament is to start at "2025-10-04T00:00:00Z"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2026/ac/spring-open"

    Scenario: An address taken in the year the tournament starts in counts, whichever year that is
      Given the tournament is to start at "2025-10-04T00:00:00Z"
      And the sport "ac"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament is to start at "2025-11-08T00:00:00Z"
      And the tournament name "Spring Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then it is answered with the address "2025/ac/spring-open-01"

  Rule: The administrator is told of a national or an international tournament

    A national or an international tournament is the more notable, and the
    administrator is the one who would want to know of it. They are told by
    email, in English only: it is the one language the administrator is held to
    read, whichever language the reader who created the tournament was using.
    The email is queued in the transaction that keeps the tournament, so that
    it is queued if and only if the tournament is kept.

    How the email is worded, and the link to the administrator's page for the
    tournament it is written with, are the writer's, which is not yet ported:
    what these scenarios read is what the email is filled with.

    These scenarios have the administrator at "administrator@example.com".

    Scenario: A national tournament is told to the administrator
      Given the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is queued for "administrator@example.com"

    Scenario: An international tournament is told to the administrator
      Given the tournament is to be international
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is queued for "administrator@example.com"

    Scenario: A tournament that is neither is not told to the administrator
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is not queued for "administrator@example.com"

    Scenario: The email is written in English
      Given the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" is written in English

    Scenario: The email names the tournament
      Given the tournament name "Spring Open"
      And the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" names the tournament "Spring Open"

    Scenario: The email is about the tournament at its address
      Given the tournament is to start at "2026-10-03T00:00:00Z"
      And the sport "ac"
      And the tournament name "Spring Open"
      And the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" is about the tournament at "2026/ac/spring-open"

    Scenario: The email says the tournament was added
      Given the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" says the tournament was added

    Scenario: The email says the tournament is national
      Given the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" says the tournament is national

    Scenario: The email says the tournament is international
      Given the tournament is to be international
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" says the tournament is international

    Scenario: A tournament that is refused is not told to the administrator
      Given the tournament is to be national
      And the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-02T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is not queued for "administrator@example.com"

  Rule: The administrator is not told of a tournament on a try website

    A try website is where a reader learns the system, and what is entered
    there may be removed at any time. A national or an international
    tournament made there is practice rather than something the
    administrator would want to know of, and the emails would only bury the
    ones that are real.

    These scenarios have the administrator at "administrator@example.com".

    Scenario Outline: A national tournament on a try website is not told to the administrator
      Given the request came to "<website>"
      And the sport "<sport>"
      And the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is not queued for "administrator@example.com"

      Examples:
        | website                | sport |
        | try.croquetscores.com  | ac    |
        | try.gateballscores.com | gb    |

    Scenario: An international tournament on a try website is not told to the administrator
      Given the request came to "try.croquetscores.com"
      And the tournament is to be international
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is not queued for "administrator@example.com"

    Scenario: A national tournament on a website that is not a try website is still told to the administrator
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is queued for "administrator@example.com"

    Scenario: A national tournament on the development website is still told to the administrator
      Given the request came to "localhost:3000"
      And the tournament is to be national
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.NotableTournament" is queued for "administrator@example.com"

  Rule: The administrator is told of a tournament that looks like a test

    Somebody learning the site often makes a tournament on the real website
    that was only ever a test, and the administrator would want to look at it
    and, where it is one, remove it. A name with the word "test", "fake" or
    "dummy" in it is the sign, as a whole word in any capitals, so "Contest
    Open" is not one. The email names the tournament and is about its address,
    which the writer links to its page in the admin. It is in English only and
    is queued in the transaction that keeps the tournament, as the email about
    a notable tournament is.

    Only these three words are looked for. The issue spelled the third
    "dumy", which is taken as a slip; a name spelled that way is not told of.
    Only creating is looked at: a tournament renamed to one of them is not.

    A word ends where a letter or digit of the English alphabet, or an
    underscore, is followed by anything else, as the old site finds the end of
    one: so "Testé Open" holds the word "Test", and "Test_Open" holds none.

    These scenarios have the administrator at "administrator@example.com".

    Scenario Outline: A tournament named with <name> is told to the administrator
      Given the tournament name "<name>"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.PossibleTestTournament" is queued for "administrator@example.com"

      Examples:
        | name              |
        | Test Open         |
        | Fake Open         |
        | Dummy Open        |
        | Spring TEST Open  |
        | My fake event     |
        | Open (dummy)      |
        | Test              |
        | Open-Test         |
        | Testé Open        |

    Scenario Outline: A tournament named <name> is not told to the administrator
      Given the tournament name "<name>"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.PossibleTestTournament" is not queued for "administrator@example.com"

      Examples:
        | name         |
        | Spring Open  |
        | Contest Open |
        | Fakeland Cup |
        | Attest Cup   |
        | Dumy Open    |
        | Test2 Open   |
        | Test_Open    |

    Scenario: The email is written in English
      Given the tournament name "Test Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" is written in English

    Scenario: The email names the tournament
      Given the tournament name "Test Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" names the tournament "Test Open"

    Scenario: The email is about the tournament at its address
      Given the tournament name "Test Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email queued for "administrator@example.com" is about the tournament at "2026/ac/test-open"

    Scenario: A tournament that is refused is not told to the administrator
      Given the tournament name "Test Open"
      And the tournament is to start at "2026-10-03T00:00:00Z"
      And the tournament is to finish at "2026-10-02T00:00:00Z"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.PossibleTestTournament" is not queued for "administrator@example.com"

  Rule: The administrator is not told of a test tournament on a try website

    A try website is where a reader is sent to make test tournaments, so
    telling the administrator of each would bury the ones that matter.

    These scenarios have the administrator at "administrator@example.com".

    Scenario Outline: A tournament that looks like a test on a try website is not told to the administrator
      Given the request came to "<website>"
      And the sport "<sport>"
      And the tournament name "Test Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.PossibleTestTournament" is not queued for "administrator@example.com"

      Examples:
        | website                | sport |
        | try.croquetscores.com  | ac    |
        | try.gateballscores.com | gb    |

    Scenario: A tournament that looks like a test on a website that is not a try website is told to the administrator
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And the tournament name "Test Open"
      When the reader signed in to the account for "organiser@example.com" creates the tournament
      Then the email "Email.PossibleTestTournament" is queued for "administrator@example.com"

  Rule: Only an account in use creates a tournament

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account creates the tournament
      Then it is refused with "Account.Forgotten"

    Scenario: A forgotten account creates nothing
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account creates the tournament
      Then no tournament is kept

    Scenario: An account written as something that is not an account's id is refused
      When the reader signed in to the account written as "account/nothing" creates the tournament
      Then it is refused with "Id.Malformed"
