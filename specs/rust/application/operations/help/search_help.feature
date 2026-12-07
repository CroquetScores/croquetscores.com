Feature: Searching the help

  A reader puts a question to the help (`helpSearch.feature`, in the
  TypeScript site), and by the time it reaches the application the site has
  done everything that depends on the language: it has expanded the words
  with their synonyms and chosen the rules the language is searched by. What
  is left is to ask the index for the pages of that language with any of
  those words, and to answer with what it finds, as it found it. Which pages
  those are, how they are ranked, and how many come back is the index's own
  business (`postgres_help_search_index.feature`), so the index is stood in
  for here by one that keeps what it was asked and answers with the pages it
  was given.

  Nothing is refused here. A question with nothing in it, or one too long to
  be a question, is refused by the site before it is asked, as the TypeScript
  site does (`helpSearch.feature`) and the port is to do when it searches the
  help, and an index that fails passes its failure on to whoever asked,
  unchanged.

  Rule: The index is asked what the reader asked

    Scenario: The index is searched in the language asked for
      Given a stand-in for the index of the help
      When the help is searched in "sv" by the rules "swedish" for "'spelare' | 'deltagare'"
      Then the index was searched in "sv"

    Scenario: The index is searched by the rules asked for
      Given a stand-in for the index of the help
      When the help is searched in "sv" by the rules "swedish" for "'spelare' | 'deltagare'"
      Then the index was searched by the rules "swedish"

    Scenario: The index is searched for the words asked for
      Given a stand-in for the index of the help
      When the help is searched in "sv" by the rules "swedish" for "'spelare' | 'deltagare'"
      Then the index was searched for "'spelare' | 'deltagare'"

    Scenario: The index is searched once for each question
      Given a stand-in for the index of the help
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the index was searched once

  Rule: What the index finds is answered as it found it

    Scenario: Nothing found is nothing answered
      Given a stand-in for the index of the help
      When the help is searched in "en" by the rules "english" for "'player'"
      Then no page is answered

    Scenario: A page found is answered
      Given a stand-in for the index of the help
      And the index finds the page "tournament-managers/players"
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the first page answered is "tournament-managers/players"

    Scenario: The pages are answered in the order the index found them
      Given a stand-in for the index of the help
      And the index finds the page "b"
      And the index finds the page "a"
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the first page answered is "b"
      And the second page answered is "a"

    Scenario: Every page found is answered
      Given a stand-in for the index of the help
      And the index finds the page "a"
      And the index finds the page "b"
      And the index finds the page "c"
      When the help is searched in "en" by the rules "english" for "'player'"
      Then 3 pages are answered

    Scenario: A page answered has the title it was found with
      Given a stand-in for the index of the help
      And the index finds the page "a"
      And the page "a" is titled "Players"
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the title of the first page answered is "Players"

    Scenario: A page answered has the score it was found with
      Given a stand-in for the index of the help
      And the index finds the page "a"
      And the page "a" was found with the score 0.25
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the score of the first page answered is 0.25

    Scenario: A page answered has the snippet it was found with
      Given a stand-in for the index of the help
      And the index finds the page "a"
      And the page "a" was found with the snippet "Add a player to the competition."
      When the help is searched in "en" by the rules "english" for "'player'"
      Then the snippet of the first page answered is "Add a player to the competition."

  Rule: A failure of the index is passed on unchanged

    Scenario: An index that cannot be searched fails the search
      Given a stand-in for the index of the help
      And the index cannot be searched
      When the help is searched in "en" by the rules "english" for "'player'"
      Then searching the help failed as the index did
