Feature: A moment that cannot be moved once it is known

  The language's own date can be moved after it is made: anything holding one
  can set it to another time, and everything else holding the same one sees
  the change. An event stamped with such a date could be re-stamped by
  whatever happened to hold it, and there would be nothing to say it had been.

  A read-only date is a moment and nothing more. It is made from a count of
  milliseconds since the start of 1970 in UTC, and from then on nothing can
  move it.

  It is written in UTC and to the millisecond, as 2026-09-17T09:00:00.000Z, so
  the same moment is written the same way wherever it was made and whatever the
  machine's clock is set to.

  This is the old site's behaviour, held to the same scenarios, and the port has
  to write the same moment the same way, since what it writes is read by the old
  site after a rollback. Three things are not here because the language does
  them: nothing outside can move a value that is handed about by copying, so the
  scenarios that move the date it was made from or the date it hands back have
  nothing to say; a moment is given as a count and not as text with an offset, so
  that reading text is not what is being specified; and a count is a whole number,
  so a fraction of a millisecond, which the old site cuts off, is not given.

  Rule: A read-only date is the moment it was made from

    A moment is written to the millisecond in UTC, with a four-digit year from 0
    to 9999 and a sign and six digits for any other, as the old site's date
    writes it.

    Scenario Outline: It says the moment it was made from
      Given the moment <count> milliseconds after the start of 1970
      When a read-only date is made from it
      Then the read-only date says "<written>"

      Examples:
        | count             | written                     | because                                    |
        | 1789635600000     | 2026-09-17T09:00:00.000Z    | the moment of the examples                 |
        | 0                 | 1970-01-01T00:00:00.000Z    | the start of 1970                          |
        | 1                 | 1970-01-01T00:00:00.001Z    | a millisecond after it                     |
        | 999               | 1970-01-01T00:00:00.999Z    | the last millisecond of a second           |
        | 1000              | 1970-01-01T00:00:01.000Z    | the next second                            |
        | -1                | 1969-12-31T23:59:59.999Z    | a millisecond before it                    |
        | 951782400000      | 2000-02-29T00:00:00.000Z    | a leap day                                 |
        | 253402300799999   | 9999-12-31T23:59:59.999Z    | the last moment of the year 9999           |
        | 253402300800000   | +010000-01-01T00:00:00.000Z | a year of more than four digits has a sign |
        | -62167219200000   | 0000-01-01T00:00:00.000Z    | the year 0                                 |
        | -62167219200001   | -000001-12-31T23:59:59.999Z | a year before it has a sign and six digits |
        | 8640000000000000  | +275760-09-13T00:00:00.000Z | the last moment that can be had            |
        | -8640000000000000 | -271821-04-20T00:00:00.000Z | the first moment that can be had           |

    Scenario Outline: A moment that cannot be read is refused
      Given the moment <count> milliseconds after the start of 1970
      When a read-only date is made from it
      Then it is refused for breaking "ReadOnlyDate.Unreadable"

      Examples:
        | count               | because                                  |
        | 8640000000000001    | one past the last moment that can be had |
        | -8640000000000001   | one before the first                     |
        | 9223372036854775807 | the greatest count there is              |

  Rule: A moment written out as data is still the moment

    The instant is held where nothing outside can reach it, which is what stops
    it being moved and would also stop it being written: anything writing one
    out as data would keep an empty object where a moment was, and nothing
    would say so until something tried to read it back. So it says what to
    write, as the language's own date does.

    Scenario: A moment written as data is the moment in UTC
      Given the moment 1789635600000 milliseconds after the start of 1970
      And a read-only date made from it
      When the read-only date is written down as data
      Then what was written as data is "2026-09-17T09:00:00.000Z"

  Rule: Two read-only dates of the same moment are the same

    Scenario: Two read-only dates of one moment are the same
      Given the moment 1789635600000 milliseconds after the start of 1970
      And a read-only date made from it
      And another read-only date made from it
      Then the two read-only dates are the same

    Scenario: Two read-only dates of different moments differ
      Given the moment 1789635600000 milliseconds after the start of 1970
      And a read-only date made from it
      And another moment 1789635601000 milliseconds after the start of 1970
      And another read-only date made from it
      Then the two read-only dates differ

  Rule: Of two moments the earlier is the first

    The old site's date is only asked whether two moments are the same, and its
    callers take the count when they need more. A moment is something that is
    sorted and compared, so the port can be asked which is first, and the answer
    is the order they happened in, before and after the start of 1970 alike.

    Scenario: A later moment is after an earlier one
      Given the moment 1789635600000 milliseconds after the start of 1970
      And a read-only date made from it
      And another moment 1789635601000 milliseconds after the start of 1970
      And another read-only date made from it
      Then the first read-only date is before the other

    Scenario: A moment before 1970 is before one after it
      Given the moment -1 milliseconds after the start of 1970
      And a read-only date made from it
      And another moment 0 milliseconds after the start of 1970
      And another read-only date made from it
      Then the first read-only date is before the other

  Rule: A moment written out is read back as the same moment

    What a read-only date writes is what it reads: the form it writes, and no other.
    The old site reads any text its language can make a date of, and nothing was ever
    kept in another form (every event kept in production was read, by the strict
    reader, in the form written here), so another form is not a moment of the site's. A moment that
    is read back is the one that was written, whichever way it is written to the
    millisecond.

    Scenario Outline: A moment is read from what it was written as
      When a read-only date is read from "<written>"
      Then the read-only date is the moment <count> milliseconds after the start of 1970

      Examples:
        | written                     | count             |
        | 2026-09-17T09:00:00.000Z    | 1789635600000     |
        | 1970-01-01T00:00:00.000Z    | 0                 |
        | 1969-12-31T23:59:59.999Z    | -1                |
        | 2024-02-29T12:30:45.678Z    | 1709209845678     |
        | 9999-12-31T23:59:59.999Z    | 253402300799999   |
        | 0000-01-01T00:00:00.000Z    | -62167219200000   |
        | +010000-01-01T00:00:00.000Z | 253402300800000   |
        | -000001-12-31T23:59:59.999Z | -62167219200001   |
        | +275760-09-13T00:00:00.000Z | 8640000000000000  |
        | -271821-04-20T00:00:00.000Z | -8640000000000000 |

    Scenario Outline: A writing that is not how a moment is written is refused
      When a read-only date is read from "<written>"
      Then it is refused for breaking "ReadOnlyDate.Unreadable"

      Examples:
        | written                       | because                                                       |
        | 2026-09-17T09:00:00Z          | there is no fraction                                          |
        | 2026-09-17T09:00:00.000+10:00 | it is not in UTC                                              |
        | 2026-09-17T09:00:00.000z      | the z is lower case                                           |
        | 2026-09-17 09:00:00.000Z      | there is a space for the T                                    |
        | 2026-02-30T00:00:00.000Z      | there is no such day                                          |
        | +10000-01-01T00:00:00.000Z    | a year of more than four digits has six                       |
        | -000000-01-01T00:00:00.000Z   | a year before 0 is not minus nothing                          |
        | 2026-13-01T00:00:00.000Z      | there is no thirteenth month                                  |
        | 2026-00-10T00:00:00.000Z      | there is no month 0                                           |
        | 2026-09-00T00:00:00.000Z      | there is no day 0                                             |
        | 2026-09-17T24:00:00.000Z      | there is no hour 24                                           |
        | 2026-09-17T09:60:00.000Z      | there is no minute 60                                         |
        | 2026-09-17T09:00:60.000Z      | there is no second 60                                         |
        | +275760-09-13T00:00:00.001Z   | it is a millisecond past the last moment                      |
        | -271821-04-19T23:59:59.999Z   | it is a millisecond before the first moment                   |
        | 2026-09-17T09:00:00.00éZ      | a letter that is more than one byte stands where a digit does |
        | é026-09-17T09:00:00.000Z      | a letter that is more than one byte begins the year           |
        | +0é0000-01-01T00:00:00.000Z   | a letter that is more than one byte is in a signed year       |
        | yesterday                     | it is not a moment                                            |
        |                               | it is nothing                                                 |

  Rule: The year of a moment is the year it falls in, in UTC

    The year in the address of a tournament is the year it starts in as it is written in
    UTC, so that the same tournament is found at the same address wherever it was made from.

    Scenario Outline: A moment falls in a year
      Given the moment <count> milliseconds after the start of 1970
      And a read-only date made from it
      When the year of the read-only date is found
      Then the year is <year>

      Examples:
        | count           | year |
        | 1790416800000   | 2026 |
        | 1798761599999   | 2026 |
        | 1798761600000   | 2027 |
        | 0               | 1970 |
        | -1              | 1969 |
        | -62167219200001 | -1   |
