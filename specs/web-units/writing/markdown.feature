Feature: Drawing what the site's writers write in Markdown, with no markup of their own

  A tournament's subtitle is written in Markdown, and so will a commentary's
  comments be, typed on a phone by somebody who has never heard of either
  Markdown or HTML. It is drawn from Markdown alone: markup written in it is
  shown as the characters it is and kept from running, which is the one guard
  a page needs whatever was kept. It is specified here, apart from the
  layout, because it is drawn for more than the layout.

  It reads Markdown as markdown-it reads it, as it always has been read, so
  that what a writer wrote before is drawn the same now.

  Rule: Markdown is drawn

    Scenario: Words made bold are drawn bold
      Given the Markdown "Played **on grass**"
      When it is drawn
      Then it has "on grass" in bold

    Scenario: A link leads where it says
      Given the Markdown "See [the rules](https://example.com/rules)"
      When it is drawn
      Then the link "the rules" leads to "https://example.com/rules"

    Scenario: A line beginning with a number begins a numbered list
      Given the Markdown:
        """
        1. Lawn one
        2. Lawn two
        """
      When it is drawn
      Then it has a numbered list of 2 items

    # What is drawn is typed on a phone by somebody who has never heard that
    # Markdown wants two spaces at the end of a line to break it.
    Scenario: A line break is a line break
      Given the Markdown:
        """
        Saturday
        Sunday
        """
      When it is drawn
      Then it has 1 line break

  Rule: Markup written in it is shown as the characters it is

    Scenario: A tag among words is shown as written
      Given the Markdown "Played <b>on grass</b>"
      When it is drawn
      Then it says "Played <b>on grass</b>"
      And it has nothing in bold

    Scenario: A script is shown and not run
      Given the Markdown "<script>alert(1)</script>"
      When it is drawn
      Then it says "<script>alert(1)</script>"
      And it has no script

    # A line that begins with a tag is not the beginning of a block of markup
    # running on to a blank line: what follows it is still read as Markdown.
    Scenario: Markdown after a tag that begins a line is still drawn
      Given the Markdown:
        """
        <div>
        Played **on grass**
        """
      When it is drawn
      Then it has "on grass" in bold

  Rule: A web address or an email address written out is a link

    # Without the Markdown a link is otherwise written in.
    Scenario: A web address written out with its scheme is a link
      Given the Markdown "Results at https://example.com/results"
      When it is drawn
      Then the link "https://example.com/results" leads to "https://example.com/results"

    Scenario: A full stop after a web address is not part of it
      Given the Markdown "Results at https://example.com/results."
      When it is drawn
      Then the link "https://example.com/results" leads to "https://example.com/results"

    Scenario: An email address written out is a link to write to it
      Given the Markdown "Entries to manager@example.com"
      When it is drawn
      Then the link "manager@example.com" leads to "mailto:manager@example.com"

    Scenario: An email address with an underscore in it is one address
      Given the Markdown "Entries to the_manager@example.com"
      When it is drawn
      Then the link "the_manager@example.com" leads to "mailto:the_manager@example.com"

    # Single tildes strike nothing through, and are part of the address.
    Scenario: A web address with tildes in it is one address
      Given the Markdown "Results at https://example.com/~club~/results"
      When it is drawn
      Then the link "https://example.com/~club~/results" leads to "https://example.com/~club~/results"

    Scenario: A scheme with nothing after it does not keep a later address from being a link
      Given the Markdown "Not https:// but https://example.com"
      When it is drawn
      Then the link "https://example.com" leads to "https://example.com"

    Scenario: A web address with two slashes and no scheme is a link
      Given the Markdown "Draw at //example.com/draw"
      When it is drawn
      Then the link "//example.com/draw" leads to "//example.com/draw"

    # As a closing bracket after an address is no part of it.
    Scenario: A bracket that closes nothing ends a web address
      Given the Markdown "[https://example.com](javascript:alert(1))"
      When it is drawn
      Then the link "https://example.com" leads to "https://example.com"

    # Whatever is written before an address, it is read and not a fault.
    Scenario: Letters of another alphabet before an email address are words
      Given the Markdown "Écrire à ççççjohn@example.com"
      When it is drawn
      Then it says "Écrire à ççççjohn@example.com"

    # So that a word that happens to hold an "@" is not taken for an address.
    Scenario: A name with an "@" and no full stop after it is left as it is
      Given the Markdown "Ask ann@club now"
      When it is drawn
      Then it has no link

    Scenario: An email address written with "mailto:" is a link to write to it
      Given the Markdown "Entries to mailto:manager@example.com"
      When it is drawn
      Then the link "mailto:manager@example.com" leads to "mailto:manager@example.com"

    # The address is found before emphasis is, so what would be italics
    # elsewhere is part of it.
    Scenario: A web address with underscores in it is one address
      Given the Markdown "Draw at https://example.com/_draw_"
      When it is drawn
      Then the link "https://example.com/_draw_" leads to "https://example.com/_draw_"

    Scenario: A bracket that nothing closes ends a web address
      Given the Markdown "Results at https://example.com/results(2026"
      When it is drawn
      Then the link "https://example.com/results" leads to "https://example.com/results"

    # Words in brackets are not a host, though an address of numbers may be
    # written in them.
    Scenario: A host in brackets that is not numbers is no address
      Given the Markdown "Ask at http://[the club house] now"
      When it is drawn
      Then it has no link

    # A table's cells are told apart before an address is looked for, so the
    # bar that ends a cell ends an address in it, written up against it.
    Scenario: A web address ends with its cell of a table
      Given the Markdown:
        """
        | Results | Draw |
        | - | - |
        |https://example.com/results|*Saturday*|
        """
      When it is drawn
      Then the link "https://example.com/results" leads to "https://example.com/results"
      And it has "Saturday" in italics

    # A refused link is words, and an address in them is found as in any.
    Scenario: A web address in a refused link is one address
      Given the Markdown "[https://example.com/_draw_](javascript:alert(1))"
      When it is drawn
      Then the link "https://example.com/_draw_" leads to "https://example.com/_draw_"

    Scenario: A host with an underscore in it is no address
      Given the Markdown "Results at https://example_club.com"
      When it is drawn
      Then it has no link

    # A word with a full stop in it is not always an address.
    Scenario: A name with no scheme is left as it is
      Given the Markdown "Results at example.com"
      When it is drawn
      Then it has no link

    Scenario: A web address written as code is left as code
      Given the Markdown "Write `https://example.com` in the box"
      When it is drawn
      Then it has no link

    # What a picture is described as is the picture's text, and a link in it
    # would be shown as the characters of its markup.
    Scenario: A web address in what a picture is described as is left as words
      Given the Markdown "![Lawns at https://example.com](lawns.png)"
      When it is drawn
      Then it has no link
      And the picture is described as "Lawns at https://example.com"

  Rule: A link is one the site does not vouch for

    # So that a search engine gives it nothing, which is what a link put there
    # to sell something is after, and the page it leads to is told nothing of
    # the one it was followed from.
    Scenario Outline: A link written in Markdown is not vouched for
      Given the Markdown "See [the rules](https://example.com/rules)"
      When it is drawn
      Then the link "the rules" is marked "<mark>"

      Examples:
        | mark       |
        | nofollow   |
        | ugc        |
        | noopener   |
        | noreferrer |

    Scenario Outline: A web address written out is not vouched for
      Given the Markdown "Results at https://example.com/results"
      When it is drawn
      Then the link "https://example.com/results" is marked "<mark>"

      Examples:
        | mark       |
        | nofollow   |
        | ugc        |
        | noopener   |
        | noreferrer |

  Rule: An address that would run something is not a link

    Scenario: A link to a script is shown as written
      Given the Markdown "[Press](javascript:alert(1))"
      When it is drawn
      Then it has no link
      And it says "[Press](javascript:alert(1))"

  Rule: A comment's turn number is shown as written, however the numbers follow one another

    A commentator numbers turns, so a line of a comment that begins with a
    number and a full stop or a bracket begins no numbered list
    (commentary.feature). A number may follow another on the same line, as
    in a turn numbered within a game that is numbered too, and each is still
    shown as it was typed.

    Scenario: A number following a number is shown as written
      Given the Markdown "1. 1. Sam roquets Alex"
      When it is drawn as a comment
      Then it says "1. 1. Sam roquets Alex"

    Scenario: A number with a bracket following one with a full stop is shown as written
      Given the Markdown "1. 2) Sam roquets Alex"
      When it is drawn as a comment
      Then it says "1. 2) Sam roquets Alex"

    Scenario: Three numbers one after another are shown as written
      Given the Markdown "1. 1. 1. Sam roquets Alex"
      When it is drawn as a comment
      Then it says "1. 1. 1. Sam roquets Alex"

    Scenario: A number following a number after a turn on the line before is shown as written
      Given the Markdown:
        """
        1. Sam roquets Alex
        2. 1. Alex hoops
        """
      When it is drawn as a comment
      Then it says "1. Sam roquets Alex 2. 1. Alex hoops"

    Scenario: A number following a number in a bulleted item is shown as written
      Given the Markdown "- 1. 1. Sam roquets Alex"
      When it is drawn as a comment
      Then it says "1. 1. Sam roquets Alex"

    Scenario: A number following a number in a quotation is shown as written
      Given the Markdown "> 1. 1. Sam roquets Alex"
      When it is drawn as a comment
      Then it says "1. 1. Sam roquets Alex"

  Rule: However it is written, Markdown is drawn in a moment

    A comment is drawn each time its commentary is read, and a manager's note
    each time it is read, so how long either takes to draw is paid at every
    read. Each kind of writing below is drawn at the longest it may be written.

    Five seconds is far more than any of them takes, so that a slower machine
    does not fail them.

    Scenario: A comment whose every line begins with a tag is drawn in a moment
      Given the line "<p>" written over and over, to the longest a comment may be
      When it is drawn as a comment
      Then it is drawn within 5 seconds

    Scenario: A note whose every line begins with a tag is drawn in a moment
      Given the line "<p>" written over and over, to the longest a note may be
      When it is drawn
      Then it is drawn within 5 seconds

    Scenario: A note whose every line is a tag alone is drawn in a moment
      Given the line "<a>" written over and over, to the longest a note may be
      When it is drawn
      Then it is drawn within 5 seconds

    Scenario: A note of words with a tag after each is drawn in a moment
      Given the words "Played <b> " written over and over, to the longest a note may be
      When it is drawn
      Then it is drawn within 5 seconds

    Scenario: A note of web addresses is drawn in a moment
      Given the words "https://example.com/rules " written over and over, to the longest a note may be
      When it is drawn
      Then it is drawn within 5 seconds

    Scenario: A note of email addresses is drawn in a moment
      Given the words "sam@example.com " written over and over, to the longest a note may be
      When it is drawn
      Then it is drawn within 5 seconds

    # Past a hundred readings, every tag is shown as written at once, rather
    # than one at a time: what is shown is still the characters written, and
    # none of it runs.
    Scenario: A comment with many tags still shows each as written
      Given the line "<script>alert(1)</script>" written over and over, to the longest a comment may be
      When it is drawn as a comment
      Then it has no script
