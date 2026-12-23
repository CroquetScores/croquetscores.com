Feature: Moments as a request writes them, and moved by a length of time

  The application never reads a clock. It works out every moment it needs from
  when a request was asked for, moved by an hour, a day or however long a link
  or a limit lasts. And a request that names a moment of its own, such as when
  a tournament starts, writes it as the web writes dates, which the
  application reads into a moment of its own.

  Rule: A moment written as the web writes dates is read

    A day alone, which is its first moment, or a day and a time: to the
    minute, the second or any fraction of one, read to the millisecond, at `Z`
    or at an offset from UTC. It is read as JavaScript's `Date` reads that
    form, which is the form every moment kept so far was written in, and its
    `T` and its `Z` may be in either case.

    Scenario Outline: <written> is read
      When the moment written "<written>" is read
      Then it is the moment "<moment>"

      Examples:
        | written                       | moment                   |
        | 2026-10-03                    | 2026-10-03T00:00:00.000Z |
        | 2026-10-03T09:30Z             | 2026-10-03T09:30:00.000Z |
        | 2026-10-03T09:30:15Z          | 2026-10-03T09:30:15.000Z |
        | 2026-10-03T09:30:15.5Z        | 2026-10-03T09:30:15.500Z |
        | 2026-10-03T09:30:15.250Z      | 2026-10-03T09:30:15.250Z |
        | 2026-10-03t09:30z             | 2026-10-03T09:30:00.000Z |
        | 2026-10-03T09:30+10:00        | 2026-10-02T23:30:00.000Z |
        | 2026-10-03T09:30-02:30        | 2026-10-03T12:00:00.000Z |
        | 2026-10-03T09:30:15.250+00:00 | 2026-10-03T09:30:15.250Z |

    Scenario: A fraction of a second finer than a millisecond is cut, not rounded
      When the moment written "2026-10-03T09:30:15.1239Z" is read
      Then it is the moment "2026-10-03T09:30:15.123Z"

  Rule: Anything else is refused

    That language reads other forms as well, by guesses its engine makes and
    by the clock of the server it runs on, for a time with no offset. A request
    does not mean whatever those make of it. A day that is not in its month is
    refused rather than carried into the next, and so is the hour 24, which
    that language reads as the next day's first moment: a request names that
    moment by that day. A year is written in four digits, as a form's date is.

    Scenario Outline: <written> is refused
      When the moment written "<written>" is read
      Then it is refused as unreadable

      Examples:
        | written                   |
        |                           |
        | 3 October 2026            |
        | 2026-02-30                |
        | 2026-10-03T24:00Z         |
        | 2026-10-03T09:30          |
        | 2026-10-03T09:30:15       |
        | 2026-10-03T9:30Z          |
        | 2026-10-03T09:30+24:00    |
        | 2026-10-03T09:30+10:60    |
        | 2026-10-03T09:30+1000     |
        | 2026-10-03T09:30:15.Z     |
        | 2026-10-03T09:30:15.5aZ   |
        | +012026-10-03             |
        | 2026-10-03T09:30Ｚ        |

  Rule: A moment is moved by a length of time

    Forward where the length is more than none, and back where it is less.

    Scenario: A moment moved an hour on
      Given the moment "2026-10-03T09:30:00.000Z"
      When it is moved by 1 hour
      Then it is the moment "2026-10-03T10:30:00.000Z"

    Scenario: A moment moved two hours back
      Given the moment "2026-10-03T09:30:00.000Z"
      When it is moved by -2 hours
      Then it is the moment "2026-10-03T07:30:00.000Z"

    Scenario: A moment moved a day on
      Given the moment "2026-10-03T09:30:00.000Z"
      When it is moved by 1 day
      Then it is the moment "2026-10-04T09:30:00.000Z"

    Scenario: A moment moved into the next month
      Given the moment "2026-10-31T23:30:00.000Z"
      When it is moved by 1 hour
      Then it is the moment "2026-11-01T00:30:00.000Z"
