Feature: Taking HTML out of what was written in Markdown

  A subtitle, and whatever else is written in Markdown for a page, is shown on a page, and a
  page shows HTML as HTML, so what is kept is kept with every piece of HTML taken out. Taking
  it out when the text is made, rather than when it is shown, means no page can forget to, and
  nothing kept is ever something a page must not show. A tag is taken out and what it held is
  kept, so "<b>early</b>" leaves "early": the organiser meant the word. A script or a style is
  taken out with what it holds, since what it holds was never meant to be read. A comment is
  taken out whole, and so is a declaration such as "<!DOCTYPE html>". A comment, a declaration
  or a tag left open, with nothing to end it, is taken out with everything after it: a Markdown
  page can pass one through as it stands, and a browser would then read whatever the page puts
  after the text as the rest of it.

  Taking out one piece of HTML can bring two halves of another together, as "<<b></b>script>"
  does, so taking out goes on until there is nothing left to take. A text with any HTML left in
  it would be worse than none.

  Markdown is kept exactly as it was written, because it is what the text is written in. That
  includes a link or an email address written between angle brackets, such as
  "<https://example.com>" or "<entries@example.com>": each looks like a tag, and is Markdown's
  own way of writing a link. What begins a tag is what a browser takes to begin one, a "<" or
  "</" followed by a letter, so anything else that begins that way is a tag, whatever its name
  holds: "<x!y onmouseover=...>" is one to a browser, and its attributes would count. A "<" that
  begins no tag, as in "a < b" or "x<3", is text, and is kept.

  The one thing Markdown can say that a page must not show is a link that runs a script when it
  is followed, such as "[the draw](javascript:alert(1))". So "javascript:" is taken out wherever
  it is written, in a link or out of one, and the link is left pointing nowhere that runs
  anything. "vbscript:" is taken out in the same way: only old browsers run it, and nothing is
  lost by not finding out which ones still do. Each is taken out however a browser would still
  read it: in capitals, with whitespace between its letters, with its colon escaped by a
  backslash as Markdown lets any punctuation be, or with its letters written as character
  references, such as "&#106;". Like HTML, they are taken out until there are none left, since
  taking out one can bring the halves of another together. The cost is that a text naming either
  in passing loses the word.

  Nothing else is changed. Whitespace is left as it was, for whatever keeps the text to take off
  the ends of, and the lines in between are kept as they were written, since Markdown reads
  meaning into them.

  This is the old site's behaviour, held to the same scenarios in the same words, and to more,
  written against the old site in the same way: for how a browser ends a comment, what a link
  between angle brackets is, the letters that only look like ASCII ones, the character
  references a scheme can be spelled in and the whitespace between its letters. The port has to
  keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, a line
  break \n and a backslash \\.

  Rule: Markdown is kept as it was written

    Scenario: Markdown is kept as it was written
      When the text "Parking is **behind** the clubhouse." has its HTML taken out
      Then the text is "Parking is **behind** the clubhouse."

    Scenario: A link between angle brackets is Markdown, and is kept
      When the text "See <https://example.com> for the draw." has its HTML taken out
      Then the text is "See <https://example.com> for the draw."

    Scenario: An email address between angle brackets is Markdown, and is kept
      When the text "Write to <entries@example.com> to enter." has its HTML taken out
      Then the text is "Write to <entries@example.com> to enter."

    Scenario: A less-than sign that begins no tag is kept
      When the text "Handicaps < 2 play on lawn 1." has its HTML taken out
      Then the text is "Handicaps < 2 play on lawn 1."

    Scenario: A less-than sign followed by a digit begins no tag, and is kept
      When the text "Handicaps<3 play on lawn 1." has its HTML taken out
      Then the text is "Handicaps<3 play on lawn 1."

    Scenario: The lines of a text are kept as they were written
      When the text has its HTML taken out:
        """
        Bring:

        - a hat
        - sunscreen
        """
      Then the text reads:
        """
        Bring:

        - a hat
        - sunscreen
        """

  Rule: Every piece of HTML is taken out

    Scenario: A tag is taken out, and what it held is kept
      When the text "Play starts <b>early</b>." has its HTML taken out
      Then the text is "Play starts early."

    Scenario: A tag with attributes is taken out
      When the text 'See <a href="https://example.com">the draw</a>.' has its HTML taken out
      Then the text is "See the draw."

    Scenario: A tag that closes itself is taken out
      When the text "Lunch<br/>at noon." has its HTML taken out
      Then the text is "Lunchat noon."

    Scenario: A tag whose name holds more than letters and digits is taken out
      When the text "Welcome.<x!y onmouseover=alert(1)>hover me" has its HTML taken out
      Then the text is "Welcome.hover me"

    Scenario: A tag whose name holds a quotation mark is taken out
      When the text 'Welcome.<x"y onmouseover=alert(1)>hover me' has its HTML taken out
      Then the text is "Welcome.hover me"

    Scenario: A link between angle brackets with anything after its address is a tag, and is taken out
      When the text "Welcome.<https://example.com onmouseover=alert(1)>hover me" has its HTML taken out
      Then the text is "Welcome.hover me"

    Scenario: A tag in capitals is taken out
      When the text "Play starts <B>early</B>." has its HTML taken out
      Then the text is "Play starts early."

    Scenario: A script is taken out with what it holds
      When the text "Welcome.<script>alert(1)</script>" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A style is taken out with what it holds
      When the text "Welcome.<style>body { display: none }</style>" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A comment is taken out whole
      When the text "Welcome.<!-- not for readers -->" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A comment is taken out whole, even when it holds a greater-than sign
      When the text "Welcome.<!-- lawn 1 > lawn 2 -->" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A comment that closes as soon as it opens takes nothing after it
      When the text "Welcome.<!-->Lunch at noon." has its HTML taken out
      Then the text is "Welcome.Lunch at noon."

    Scenario: A comment left open is taken out with everything after it
      When the text "Welcome.<!-- not for readers" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A tag left open is taken out with everything after it
      When the text "Welcome.<div onmouseover=alert(1) title=lunch" has its HTML taken out
      Then the text is "Welcome."

    Scenario: A declaration is taken out whole
      When the text "<!DOCTYPE html>Welcome." has its HTML taken out
      Then the text is "Welcome."

    Scenario: A declaration left open is taken out with everything after it
      When the text "Welcome.<!DOCTYPE html" has its HTML taken out
      Then the text is "Welcome."

    Scenario: HTML that taking out other HTML brings together is taken out too
      When the text "Welcome.<<b></b>script>alert(1)</script>" has its HTML taken out
      Then the text is "Welcome."

  Rule: A link that runs a script is taken out

    Scenario: A link to a script is left pointing at nothing that runs
      When the text "See [the draw](javascript:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script between angle brackets is taken out, and what is left of it is a tag
      When the text "See <javascript:alert(1)>." has its HTML taken out
      Then the text is "See ."

    Scenario: A link to a script given by reference is taken out
      When the text has its HTML taken out:
        """
        See [the draw][1].

        [1]: javascript:alert(1)
        """
      Then the text reads:
        """
        See [the draw][1].

        [1]: alert(1)
        """

    Scenario: A link to a Visual Basic script is taken out
      When the text "See [the draw](vbscript:msgbox(1))." has its HTML taken out
      Then the text is "See [the draw](msgbox(1))."

    Scenario: A link to a Visual Basic script in capitals is taken out
      When the text "See [the draw](VBScript:msgbox(1))." has its HTML taken out
      Then the text is "See [the draw](msgbox(1))."

    Scenario: A link to a script in capitals is taken out
      When the text "See [the draw](JavaScript:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script with whitespace between its letters is taken out
      When the text "See [the draw](java script:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script with its letters written as character references is taken out
      When the text "See [the draw](&#106;ava&#x73;cript&colon;alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script with its colon escaped is taken out
      When the text "See [the draw](javascript\\:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script that taking out another brings together is taken out too
      When the text "See [the draw](javajavascript:script:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to a script that taking out HTML brings together is taken out too
      When the text "See [the draw](java<b></b>script:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

    Scenario: A link to anywhere else is kept
      When the text "See [the draw](https://example.com/draw)." has its HTML taken out
      Then the text is "See [the draw](https://example.com/draw)."

  Rule: Comments, declarations and scripts are taken out as a browser would end them

    Scenario: A comment ended as a browser ends it, with an exclamation mark, is taken out
      When the text "a<!-- hidden --!>b" has its HTML taken out
      Then the text is "ab"

    Scenario: A comment left open takes everything after it
      When the text "a<!-- hidden" has its HTML taken out
      Then the text is "a"

    Scenario: A comment left open takes everything after it, a greater-than sign among it
      When the text "a<!-- x > y" has its HTML taken out
      Then the text is "a"

    Scenario: A processing instruction is taken out whole
      When the text "a<?php echo 1 ?>b" has its HTML taken out
      Then the text is "ab"

    Scenario: A tag that only begins as a script's does is a tag, and what it holds is kept
      When the text "a<scripted>kept</scripted>b" has its HTML taken out
      Then the text is "akeptb"

    Scenario: A tag that only begins as a style's does is a tag, and what it holds is kept
      When the text "a<styles>kept</styles>b" has its HTML taken out
      Then the text is "akeptb"

    Scenario: A script is closed by a script's end and not by a style's
      When the text "a<script>x</style>b" has its HTML taken out
      Then the text is "a"

    Scenario: A script is closed by its end tag with spaces in it
      When the text "a<script >x</script >b" has its HTML taken out
      Then the text is "ab"

  Rule: What is a link between angle brackets is what Markdown says it is

    Scenario: A scheme of two letters is a link, and is kept
      When the text "a<ab:x>b" has its HTML taken out
      Then the text is "a<ab:x>b"

    Scenario: A scheme of one letter is no link, so it is a tag and is taken out
      When the text "a<a:x>b" has its HTML taken out
      Then the text is "ab"

    Scenario: A scheme of 32 letters is a link, and is kept
      When the text "a<abcdefghijklmnopqrstuvwxyzabcdef:x>b" has its HTML taken out
      Then the text is "a<abcdefghijklmnopqrstuvwxyzabcdef:x>b"

    Scenario: A scheme of 33 letters is no link, so it is a tag and is taken out
      When the text "a<abcdefghijklmnopqrstuvwxyzabcdefg:x>b" has its HTML taken out
      Then the text is "ab"

  Rule: A letter that only looks like an ASCII one is not one

    A tag begins with a letter of the alphabet a browser reads tags in, and a script is named by
    the letters of its name alone, so a letter of another alphabet that is a capital or a small
    form of one of those is no part of either. The old site's language is the same.

    Scenario: A tag that begins with a long s is no tag, and is kept
      When the text "<\u017fcript>x</\u017fcript>" has its HTML taken out
      Then the text is "<\u017fcript>x</\u017fcript>"

    Scenario: A tag that begins with the Kelvin sign is no tag, and is kept
      When the text "<\u212aeep>x</\u212aeep>" has its HTML taken out
      Then the text is "<\u212aeep>x</\u212aeep>"

    Scenario: A link to a script written with a long s is no link to a script, and is kept
      When the text "See [the draw](java\u017fcript:alert(1))." has its HTML taken out
      Then the text is "See [the draw](java\u017fcript:alert(1))."

  Rule: A scheme is found however a browser would read it

    Scenario Outline: A link to a script with a character reference between its letters is taken out
      When the text "See [the draw](<written>)." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

      Examples:
        | written                          |
        | java&#9;script:alert(1)          |
        | java&#10;script:alert(1)         |
        | java&#13script:alert(1)          |
        | java&#x9;script:alert(1)         |
        | java&#xA;script:alert(1)         |
        | java&#XD;script:alert(1)         |
        | java&#x0009;script:alert(1)      |
        | java&Tab;script:alert(1)         |
        | java&NewLine;script:alert(1)     |
        | JAVA&TAB;SCRIPT:alert(1)         |
        | &#X6A;avascript:alert(1)         |
        | &#x6A;&#X61;vascript:alert(1)    |

  Rule: Whitespace between the letters of a scheme is whitespace as the old site's language has it

    The old site's language takes as whitespace what it takes off the ends of what is typed
    (`trim.feature`): the byte order mark among it, and the next line character and the
    Mongolian vowel separator not.

    Scenario Outline: A link to a script with whitespace between its letters is taken out
      When the text "See [the draw](java<space>script:alert(1))." has its HTML taken out
      Then the text is "See [the draw](alert(1))."

      Examples:
        | space  |
        | \\u0009 |
        | \\u000a |
        | \\u000b |
        | \\u000c |
        | \\u000d |
        | \\u0020 |
        | \\u00a0 |
        | \\u1680 |
        | \\u2000 |
        | \\u200a |
        | \\u2028 |
        | \\u2029 |
        | \\u202f |
        | \\u205f |
        | \\u3000 |
        | \\ufeff |

    Scenario Outline: A link to a script with what is no whitespace between its letters is no link to one, and is kept
      When the text "See [the draw](java<other>script:alert(1))." has its HTML taken out
      Then the text is "See [the draw](java<other>script:alert(1))."

      Examples:
        | other  |
        | \\u200b |
        | \\u180e |
        | \\u0085 |
