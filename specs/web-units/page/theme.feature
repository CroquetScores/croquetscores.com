Feature: Sending a reader back where they came from

  Choosing a theme returns the reader to the page they chose it on, and the form
  says which page that is. A form can say anything, and signing in asks the same
  question of a link that anybody can write, so where it asks to go is only
  honoured when that is somewhere on this site. Anywhere else is refused by
  sending the reader to the home page.

  A return is read as a browser would read it, and that takes the dots out of a
  path. What is left can begin with two slashes, which a browser reads as
  another host, so it is what is left that is judged and not what was asked.

  Scenario Outline: A place on this site is honoured
    When a return to "<asked>" is asked for
    Then the reader is sent to "<sent>"

    Examples:
      | asked             | sent              |
      | /                 | /                 |
      | /help             | /help             |
      | /gc?year=2026#top | /gc?year=2026#top |
      | /../etc           | /etc              |
      | /help?            | /help             |
      | /help#            | /help             |

  Scenario Outline: Anywhere else is refused
    When a return to "<asked>" is asked for
    Then the reader is sent to "/"

    Examples:
      | asked                     |
      | //evil.example            |
      | /\\evil.example           |
      | \\\\evil.example          |
      | https://evil.example      |
      | //evil.example/path       |
      | https://evil.example/path |
      | javascript:alert(1)       |
      | /.//evil.example          |
      | /..//evil.example         |
      | /%2e//evil.example        |
      | /x/..//evil.example/path  |
      | /./\\evil.example         |

  Scenario: A return that says nothing sends the reader home
    When no return is asked for
    Then the reader is sent to "/"
