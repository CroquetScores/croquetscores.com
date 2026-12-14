Feature: Counting characters as a reader counts them

  A name, a password or a tournament's subtitle is held to a length, and the
  length is counted in characters as whoever typed it sees them, not in the
  code points a computer keeps them as. A letter with its accent typed after
  it is two code points and one character; a flag, or a thumb with a skin
  tone, is several and one. Counted any other way, what somebody typed would
  be refused, or let through, for how their keyboard spelled it rather than
  for what they wrote.

  It is counted one way everywhere, so that a rule on one thing's length and
  a rule on another's mean the same by a character.

  This is the old site's behaviour, held to the same scenarios, and the port has
  to count the same text the same way: a limit on a length would otherwise let
  through, or refuse, what the old site refused or let through, and a kept
  description that the old site accepts could not be read back. What counts as
  one character is Unicode's rule for it, which changes between versions of
  Unicode, and production counts by version 17.0, as does the port.

  Rule: Each character counts once, however it is kept

    Scenario Outline: Characters counted in text
      When the characters in "<text>" are counted
      Then there are <count> characters

      Examples:
        | text | count |
        | Ann  | 3     |
        | Zoë  | 3     |
        | 👍🏽   | 1     |
        | 🇳🇿   | 1     |
        | 李小龍  | 3     |
        | 👨‍👩‍👧‍👦  | 1     |
        | 🇳🇿🇦🇺  | 2     |
        | क्षि  | 1     |
        | 한  | 1     |
        | Spring Open 2026  | 16     |

    Scenario: A letter with its accent typed after it counts once
      When the characters in "Zoë" with its accent typed after the letter are counted
      Then there are 3 characters

    Scenario: Nothing has no characters
      When the characters in "" are counted
      Then there are 0 characters

    Scenario Outline: A joined consonant that only the newest rules join counts once
      When the characters in "<text>" are counted
      Then there are 1 characters

      Examples:
        | text | script   |
        | က္က  | Myanmar  |
        | ក្ក  | Khmer    |
        | ᬓ᭄ᬓ  | Balinese |
        | ꦏ꧀ꦏ  | Javanese |

  Rule: What counts as one character is by one version of Unicode

    The rule for it changes between versions, so a count by another version would
    refuse what the old site lets through, or let through what it refuses. The
    examples above are ones that a version before 17.0 counts as two, and a version
    after it is not known to count alike, so the version counted by is said, and a
    change of it is a reason to compare the two again before the scenarios are made
    to pass.

    Scenario: Production counts by Unicode 17.0
      Then the version of Unicode it counts by is "17.0.0"
