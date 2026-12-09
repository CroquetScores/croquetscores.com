Feature: A question put to the help is answered with the pages that answer it

  A reader types what they would ask a colleague, and is answered with the
  pages of the help most likely to answer it, best first. The API answers it
  for the panel's script, and the first page of the help answers it for the
  panel's form, and both answer it here, so that the two cannot differ.

  The pages are found by the index of the help, which is held to finding them
  in its own feature (postgres_help_search_index.feature). What is held here is
  what is asked of the index and what is made of what it finds: which question
  is one, which language is asked, and how a page found is shown. The index
  here is one the scenario says the findings of.

  Rule: A question that is not one is refused

    Scenario: No question
      Given the reader reads "en"
      And the reader's question ""
      When the question is answered
      Then the question is refused with "HelpSearch.QuestionMissing"

    Scenario: A question of nothing but spaces
      Given the reader reads "en"
      And the reader's question "   "
      When the question is answered
      Then the question is refused with "HelpSearch.QuestionMissing"

    Scenario: A request that sends no question at all
      Given the reader reads "en"
      And no question
      When the question is answered
      Then the question is refused with "HelpSearch.QuestionMissing"

    Scenario: A question of 201 characters is too long to be one
      Given the reader reads "en"
      And a question of 201 characters
      When the question is answered
      Then the question is refused with "HelpSearch.QuestionTooLong"

    Scenario: A question of 200 characters is one
      Given the reader reads "en"
      And a question of 200 characters
      When the question is answered
      Then the question is answered

    Scenario: A question is counted in characters and not in bytes
      Given the reader reads "en"
      And a question of 200 characters each written in two bytes
      When the question is answered
      Then the question is answered

    Scenario: The spaces around a question are not counted
      Given the reader reads "en"
      And a question of 200 characters with spaces around it
      When the question is answered
      Then the question is answered

  Rule: A question is answered in the language the reader reads, or else the site's first

    Scenario: The reader's language is searched by its own rules
      Given the reader reads "sv"
      And the reader's question "spelare"
      When the question is answered
      Then the "sv" help was searched by the rules "swedish"

    Scenario: A language that has answers is answered from
      Given the reader reads "sv"
      And the "sv" help finds the page "a" titled "Spelare"
      And the "en" help finds the page "a" titled "Players"
      And the reader's question "spelare"
      When the question is answered
      Then the first answer is titled "Spelare"

    Scenario: A language that has none is answered from the first language
      Given the reader reads "cy"
      And the "en" help finds the page "a" titled "Players"
      And the reader's question "player"
      When the question is answered
      Then the first answer is titled "Players"

    Scenario: A language the help is not searched in is answered from the first language
      Given the reader reads "en-XA"
      And the "en" help finds the page "a" titled "Players"
      And the reader's question "player"
      When the question is answered
      Then the "en-XA" help was not searched
      And the first answer is titled "Players"

    Scenario: The first language is not searched twice
      Given the reader reads "en"
      And the reader's question "zeppelin"
      When the question is answered
      Then the "en" help was searched once
      And there are no answers

    Scenario: The words that mean the same are searched for too
      Given the reader reads "en"
      And the reader's question "visible"
      When the question is answered
      Then the "en" help was searched for "publish"

  Rule: A page found is shown as a link to it, with the words that matched marked

    Scenario: A page leads to its address in the help
      Given the reader reads "en"
      And the "en" help finds the page "tournament-managers/players" titled "Players"
      And the reader's question "player"
      When the question is answered
      Then the first answer leads to "/help/tournament-managers/players"

    Scenario: A page whose name has a space and a hash in it leads to an address that can be followed
      Given the reader reads "en"
      And the "en" help finds the page "a b/c#d" titled "Odd"
      And the reader's question "player"
      When the question is answered
      Then the first answer leads to "/help/a%20b/c%23d"

    Scenario: A page with an address of its own leads there
      Given the reader reads "en"
      And the "en" help finds the page "privacy" titled "Privacy"
      And the reader's question "privacy"
      When the question is answered
      Then the first answer leads to "/privacy"

    Scenario: The words that matched are marked
      Given the reader reads "en"
      And the "en" help finds the page "a" saying "Add a [player] here."
      And the reader's question "player"
      When the question is answered
      Then the first answer says "Add a <mark>player</mark> here."

    Scenario: What the page says is escaped before the marks are put in
      Given the reader reads "en"
      And the "en" help finds the page "a" saying "Use <b> & [player]."
      And the reader's question "player"
      When the question is answered
      Then the first answer says "Use &lt;b&gt; &amp; <mark>player</mark>."

  Rule: The form's question is read from the address

    Scenario: The question typed is read
      When the form sends the question "How do I add a player?"
      Then the question read is "How do I add a player?"

    Scenario: The spaces around it are not read
      When the form sends the question "  player  "
      Then the question read is "player"

    Scenario: No question sent is no question
      When the form sends no question
      Then no question is read

    Scenario: A question sent twice is no question, as the TypeScript site reads a list
      When the form sends the questions "player" and "score"
      Then no question is read

  Rule: Only a request that asks a question is counted against the limit

    Questions are limited to an allowance a minute for each address, by the
    API and by the form together, since each is a search of the index. Opening
    the help is not asking it, and a reader is never turned away from the help
    for reading it. The first page is reached at any address that comes to it,
    and a question asked there is counted however the address is written.

    Scenario Outline: <request> is counted
      Given <request>
      Then the request asks a question

      Examples:
        | request                                                                 |
        | a question to the API                                                   |
        | a question by the form                                                  |
        | a question by the form, at the help with a slash after                  |
        | a question by the form, at the help with slashes written as codes after |
        | a question by the form, asked for its headers only                      |

    Scenario Outline: <request> is not counted
      Given <request>
      Then the request asks no question

      Examples:
        | request                                        |
        | the help opened                                |
        | the help opened with an empty question         |
        | a page beneath the help opened with a question |
        | the API's address read                         |
