Feature: The subtitle a tournament has

  A tournament can have a subtitle: whatever its organisers want a reader to know that has no
  field of its own, such as where to park or when lunch is. A subtitle is written in Markdown,
  so that an organiser can make a list or a link or put a word in bold without anything more
  than the keyboard.

  A subtitle is shown on a page, and a page shows HTML as HTML, so a subtitle is kept with every
  piece of HTML taken out, and every link that runs a script (`without_html.feature`, which
  holds what is taken out and what is kept, and is not the subtitle's alone). The subtitle
  measures itself first, so that a subtitle too long is refused without first being cleaned up,
  which is the slow part and would be slowest for exactly the subtitles that are then refused.

  A subtitle is at most 2000 characters, counted as a reader counts them, so that an accented
  letter is one character however it was typed. The subtitle is measured as it was given, less
  the whitespace at either end, and before anything is taken out of it. So HTML counts toward
  the 2000.

  Whitespace at either end is taken off, and the lines in between are kept as they were
  written, since Markdown reads meaning into them. A subtitle is optional, so a subtitle that is
  nothing once its HTML and the whitespace around it are gone is no subtitle at all, rather than
  refused.

  This is the old site's behaviour, held to the same scenarios in the same words, and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, a line
  break \n and a backslash \\.

  Rule: A subtitle has no HTML in it, and no link that runs a script

    Scenario: A subtitle in Markdown is kept as it was written
      When the subtitle "Parking is **behind** the clubhouse." is made
      Then the subtitle is "Parking is **behind** the clubhouse."

    Scenario: A tag is taken out, and what it held is kept
      When the subtitle "Play starts <b>early</b>." is made
      Then the subtitle is "Play starts early."

    Scenario: A script is taken out with what it holds
      When the subtitle "Welcome.<script>alert(1)</script>" is made
      Then the subtitle is "Welcome."

    Scenario: A link to a script is left pointing at nothing that runs
      When the subtitle "See [the draw](javascript:alert(1))." is made
      Then the subtitle is "See [the draw](alert(1))."

    Scenario: The lines of a subtitle are kept as they were written
      When the subtitle is made from:
        """
        Bring:

        - a hat
        - sunscreen
        """
      Then the subtitle reads:
        """
        Bring:

        - a hat
        - sunscreen
        """

  Rule: A subtitle is at most 2000 characters

    Scenario: A subtitle of 2000 characters is accepted
      Given a subtitle of 2000 characters
      When the subtitle is made
      Then it is not refused

    Scenario: A subtitle of more than 2000 characters is refused
      Given a subtitle of 2001 characters
      When the subtitle is made
      Then it is refused for breaking "TournamentSubtitle.TooLong"

    Scenario: A subtitle of 2000 accented letters, each with its accent typed after it, is accepted
      Given a subtitle of 2000 letters, each with an accent
      And each accent is typed after its letter
      When the subtitle is made
      Then it is not refused

    Scenario: The spaces around a subtitle do not count toward its length
      Given a subtitle of 2000 characters
      And it has spaces around it
      When the subtitle is made
      Then it is not refused

    Scenario: HTML counts toward the length of a subtitle
      Given a subtitle of 1995 characters
      And "<b></b>" follows it
      When the subtitle is made
      Then it is refused for breaking "TournamentSubtitle.TooLong"

  Rule: Whitespace at either end is taken off

    Scenario: A subtitle with spaces around it is kept without them
      When the subtitle "  Bring a hat.  " is made
      Then the subtitle is "Bring a hat."

    Scenario: Whitespace left at an end once HTML is taken out is taken off
      When the subtitle "Bring a hat. <b></b>" is made
      Then the subtitle is "Bring a hat."

  Rule: A subtitle that is nothing is no subtitle

    Scenario: No subtitle at all is no subtitle
      When the subtitle "" is made
      Then there is no subtitle

    Scenario: A subtitle that is nothing but whitespace is no subtitle
      When the subtitle "   " is made
      Then there is no subtitle

    Scenario: A subtitle that is nothing but HTML is no subtitle
      When the subtitle "<script>alert(1)</script>" is made
      Then there is no subtitle
