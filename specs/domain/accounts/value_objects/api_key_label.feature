Feature: What a key's maker calls it

  An account's key has a label, which is whatever its maker finds useful to tell their keys
  apart by, such as the app it is for. Only its length is asked, as of a name: a rule about its
  shape would turn somebody away for a reason they cannot see. It is between 1 and 60
  characters, counted as a reader counts them, so that an accented letter is one character
  however it was typed.

  Whitespace at either end is taken off, and the label kept without it, as the old site takes
  it off (`trim.feature`). A label that is nothing but whitespace is missing.

  This is the old site's behaviour. The old site has no scenarios of its own for it, so these are
  written against its code, which was asked each of them, and the port has to keep the same and
  refuse the same, since what it keeps is read by the old site after a rollback.
  A character that cannot be seen is written \u and four hexadecimal digits.

  Rule: A label is between 1 and 60 characters

    Scenario Outline: A label of an allowed length is accepted
      When an api key label of <length> characters is made
      Then it is not refused

      Examples:
        | length |
        | 1      |
        | 60     |

    Scenario: A label longer than 60 characters is refused
      When an api key label of 61 characters is made
      Then it is refused for breaking "ApiKeyLabel.TooLong"

    Scenario: No label at all is refused
      When the api key label "" is made
      Then it is refused for breaking "ApiKeyLabel.Missing"

    Scenario: A label is kept as it was written
      When the api key label "CroquetUniverse" is made
      Then the api key label is written "CroquetUniverse"

  Rule: Characters are counted as a reader counts them

    Scenario: A label of 60 letters, each with its accent typed after it, is accepted
      When an api key label of 60 accented letters is made with each accent typed after its letter
      Then it is not refused

  Rule: Whitespace at either end is not part of the label

    Scenario: A label with spaces around it is kept without them
      When the api key label "  CroquetUniverse  " is made
      Then the api key label is written "CroquetUniverse"

    Scenario: A label that is nothing but whitespace is missing
      When the api key label "   " is made
      Then it is refused for breaking "ApiKeyLabel.Missing"

    Scenario: A label of nothing but the byte order mark is missing
      When the api key label "\ufeff" is made
      Then it is refused for breaking "ApiKeyLabel.Missing"

    Scenario: A label of 60 characters with spaces around it is accepted
      When an api key label of 60 characters with spaces around it is made
      Then it is not refused
