Feature: How many requests a key may make

  A key may make a number of requests a minute and a number a day, held with the key so that
  one can be raised without any other changing. A limit is a whole number of requests above
  none: a key that may make none is a key that does nothing, which revoking says better, and
  one that could make a fraction of a request is a mistake in whoever typed it.

  A key is given the usual limits when it is made, 60 requests a minute and 10,000 a day, until
  an administrator changes them. The numbers are the old site's kind of number, so that one
  that is not a number at all, or is infinite, is refused as it is there.

  This is the old site's behaviour. The old site has no scenarios of its own for it, so these are
  written against its code, which was asked each of them, and the port has to keep the same and
  refuse the same, since what it keeps is read by the old site after a rollback.

  Rule: A key is given the usual limits

    Scenario: The usual limits are 60 requests a minute
      When the usual limits are asked for
      Then the limits are 60 requests a minute

    Scenario: The usual limits are 10000 requests a day
      When the usual limits are asked for
      Then the limits are 10000 requests a day

  Rule: A limit is a whole number of requests above none

    Scenario Outline: Limits that are whole numbers above none are accepted
      Given the limit of <minute> requests a minute
      And the limit of <day> requests a day
      When the limits are made
      Then it is not refused
      And the limits are <minute> requests a minute
      And the limits are <day> requests a day

      Examples:
        | minute | day    |
        | 1      | 1      |
        | 60     | 10000  |
        | 120    | 20000  |

    Scenario Outline: A limit of no requests a minute is refused
      Given the limit of <minute> requests a minute
      And the limit of 10000 requests a day
      When the limits are made
      Then it is refused for breaking "ApiKeyLimits.NoneAMinute"

      Examples:
        | minute   | because                  |
        | 0        | it is none               |
        | -1       | it is below none         |
        | 1.5      | it is a fraction         |
        | NaN      | it is not a number       |
        | Infinity | it is not a whole number |

    Scenario Outline: A limit of no requests a day is refused
      Given the limit of 60 requests a minute
      And the limit of <day> requests a day
      When the limits are made
      Then it is refused for breaking "ApiKeyLimits.NoneADay"

      Examples:
        | day      | because                  |
        | 0        | it is none               |
        | -1       | it is below none         |
        | 2.5      | it is a fraction         |
        | NaN      | it is not a number       |
        | Infinity | it is not a whole number |

    Scenario: Both limits refused are refused for the minute first
      Given the limit of 0 requests a minute
      And the limit of 0 requests a day
      When the limits are made
      Then it is refused for breaking "ApiKeyLimits.NoneAMinute"

  Rule: Limits are the same when both are

    Scenario: Limits of the same numbers are the same
      Given the limit of 60 requests a minute
      And the limit of 10000 requests a day
      When the limits are made
      And they are compared with the usual limits
      Then they are the same limits

    Scenario: Limits that differ in one are different
      Given the limit of 120 requests a minute
      And the limit of 10000 requests a day
      When the limits are made
      And they are compared with the usual limits
      Then they are different limits
