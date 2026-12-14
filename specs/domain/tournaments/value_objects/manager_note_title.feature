Feature: What a manager's note is called

  A note a tournament's managers write has a title, as an issue on GitHub
  has: what a reader sees of it in the tournament's list of notes, and the
  heading it is read under. It is plain text, kept as it was typed, HTML and
  Markdown among it if any was typed; wherever it is shown it is shown as the
  characters it is.

  A title is between 1 and 100 characters, counted as a reader counts them,
  as a commentary's title is (`CommentaryTitle.feature`), so that it fits a
  line of the list on a phone. A note is found at a slug made from its title
  (`add.feature`), and a title with no letter or digit in it, as "???",
  makes none (`Slug.feature`), so such a title is refused, as a commentary's
  is. It is asked of the slug itself rather than of the title, since a slug
  takes accents off.

  Whitespace at either end is taken off, and the title kept without it, so
  that a title of nothing but spaces is missing.

  This is the old site's behaviour, held to the same scenarios in the same words,
  and the port has to keep the same text and refuse the same, since what it keeps is
  read by the old site after a rollback. What is taken off at either end is what the
  old site takes off (`trim.feature`), and the length is counted as the old site
  counts it (`characters_in.feature`). A character that cannot be seen is written \u
  and four hexadecimal digits, and a line break \n.

  Rule: A title is kept as it was typed

    Scenario: A title is kept as it was written
      When the manager note title "Lunch is at noon" is made
      Then the manager note title is written "Lunch is at noon"

    Scenario: HTML in a title is kept as the characters it is
      When the manager note title "Lunch <b>moved</b>" is made
      Then the manager note title is written "Lunch <b>moved</b>"

  Rule: A title is between 1 and 100 characters

    Scenario Outline: A title of an allowed length is accepted
      When a manager note title of <length> characters is made
      Then it is not refused

      Examples:
        | length |
        | 1      |
        | 100    |

    Scenario: A title longer than 100 characters is refused
      When a manager note title of 101 characters is made
      Then it is refused for breaking "ManagerNoteTitle.TooLong"

    Scenario: No title at all is refused
      When the manager note title "" is made
      Then it is refused for breaking "ManagerNoteTitle.Missing"

  Rule: A title has a letter or a digit in it

    Scenario: A title with no letter or digit is refused
      When the manager note title "???" is made
      Then it is refused for breaking "ManagerNoteTitle.NoLetterOrDigit"

    Scenario: A title of a letter with an accent is accepted
      When the manager note title "É" is made
      Then it is not refused

  Rule: Characters are counted as a reader counts them

    Scenario: A title of 100 letters, each with its accent typed after it, is accepted
      When a manager note title of 100 accented letters is made with each accent typed after its letter
      Then it is not refused

  Rule: Whitespace at either end is not part of the title

    Scenario: A title with spaces around it is kept without them
      When the manager note title "  Lunch is at noon  " is made
      Then the manager note title is written "Lunch is at noon"

    Scenario: A title of 100 characters with spaces around it is accepted
      When a manager note title of 100 characters with spaces around it is made
      Then it is not refused

    Scenario: A title that is nothing but whitespace is missing
      When the manager note title "   " is made
      Then it is refused for breaking "ManagerNoteTitle.Missing"

    Scenario: A title of nothing but the byte order mark is missing
      When the manager note title "\ufeff" is made
      Then it is refused for breaking "ManagerNoteTitle.Missing"

    Scenario: A title of nothing but the next line character is kept, and so has no letter or digit
      When the manager note title "\u0085" is made
      Then it is refused for breaking "ManagerNoteTitle.NoLetterOrDigit"

    Scenario: Whitespace that is only whitespace to the old site's language is taken off too
      When the manager note title "\ufeffLunch is at noon\ufeff" is made
      Then the manager note title is written "Lunch is at noon"
