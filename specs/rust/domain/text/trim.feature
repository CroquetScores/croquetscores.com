Feature: Taking whitespace off the ends of what was typed

  What somebody types into a box often has a space or a line break at either end,
  which was not meant, so a value is kept without them: a name, a title, a
  description. It is the ends only. A line break or an indent within a text can be
  Markdown, or a gap between two words, and is kept as it was written.

  What counts as whitespace is not the same everywhere. The old site takes off 25
  characters, the spaces and the line breaks, and the port has to take off the same
  25 and no other, since what one keeps is read by the other after a rollback: a
  title kept with one more or one fewer character at its end would not be the title
  the old site kept. Of those, the byte order mark, U+FEFF, is taken off, and the
  next line, U+0085, is not.

  A character is written in these scenarios as \u and four hexadecimal digits, so
  that the text can be seen and the character cannot be mistaken for another that
  looks the same. In a table that backslash is written twice, since one is how a
  table writes the other.

  Rule: Whitespace at either end is taken off

    Scenario Outline: A character that is whitespace is taken off both ends
      When "<before>a b<before>" is trimmed
      Then what is left is "a b"

      Examples:
        | before | because |
        | \\u0020 | space |
        | \\u0009 | tab |
        | \\u000a | line feed |
        | \\u000d | carriage return |
        | \\u000b | vertical tab |
        | \\u000c | form feed |
        | \\u00a0 | no-break space |
        | \\u1680 | ogham space mark |
        | \\u2002 | en space |
        | \\u2009 | thin space |
        | \\u200a | hair space |
        | \\u2028 | line separator |
        | \\u2029 | paragraph separator |
        | \\u202f | narrow no-break space |
        | \\u205f | medium mathematical space |
        | \\u3000 | ideographic space |
        | \\ufeff | byte order mark |

    Scenario: Several at either end are all taken off
      When "\u0020\u0009\u3000a\ufeff\u000a" is trimmed
      Then what is left is "a"

    Scenario: Nothing but whitespace leaves nothing
      When "\u0020\u00a0\ufeff\u2028" is trimmed
      Then what is left is ""

    Scenario: Nothing leaves nothing
      When "" is trimmed
      Then what is left is ""

  Rule: Only whitespace at the ends is taken off

    Scenario: Whitespace within a text is kept
      When "a\u0020\u0020b\u000ac" is trimmed
      Then what is left is "a\u0020\u0020b\u000ac"

    Scenario Outline: A character that is not whitespace is kept at either end
      When "<before>a<before>" is trimmed
      Then what is left is "<before>a<before>"

      Examples:
        | before | because |
        | \\u0085 | next line |
        | \\u200b | zero width space |
        | \\u180e | mongolian vowel separator |
        | \\u2060 | word joiner |
        | \\u00ad | soft hyphen |
        | \\u200d | zero width joiner |

  Rule: Exactly the characters the old site takes off are taken off

    The examples above are the ones that are easy to name. This holds the whole of
    it: of every character there is, the 25 that the old site's language takes off
    are taken off, and no other is.

    Scenario: Of every character, exactly those 25
      Then of every character, exactly the 25 the old site takes off are taken off
