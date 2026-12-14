Feature: Help written in markdown becomes pages of the site

  The help is written as markdown in docs/help, one folder for each language,
  and is read on the site as pages. Each page names the others by the file
  they are written in, and shows its pictures by where they sit among the
  files, because that is how it reads where it is written. On the site neither
  means anything, so each is turned into where the page or the picture is
  found.

  The pictures are kept once, among the English pages, and the other languages
  point at them there. They are found at one place whatever language the page
  is in.

  These scenarios ask the running site for the help as the build wrote it, in each
  language, and hold each to being written in that language. How markdown is
  turned into a page is in `specs/rust/web-units/help_pages.feature`.

  Rule: Every section a dialog's help icon leads to has its bookmark in every language

    A help icon leads to a section by its bookmark, and the bookmark is written
    once and kept as it is in every language, since a heading's own words are
    translated and an address must not depend on them. A language that missed
    it would lead the reader to the top of the page, with no word of why.

    Scenario Outline: The <bookmark> section of the <kind> tournament's <page> page is bookmarked in each language
      Given the help of every language
      When the "<kind>" tournament's "<page>" page of each is read
      Then each has the bookmark "<bookmark>"

      Examples:
        | kind     | page                              | bookmark                |
        | standard | players                           | add-a-player            |
        | standard | players                           | correcting-a-player     |
        | standard | players                           | archiving-a-player      |
        | standard | players                           | adding-multiple-players |
        | standard | competitions                      | adding-a-competition    |
        | standard | competitions                      | changing-a-competition  |
        | standard | scores                            | entering-a-score        |
        | standard | scores                            | correcting-a-score      |
        | standard | scores                            | draw-filled-first       |
        | standard | entering-players-in-a-competition | byes-in-a-knockout      |
        | standard | entering-players-in-a-competition | carry-forward           |
        | standard | entering-players-in-a-competition | removing-a-player       |
        | standard | entering-players-in-a-competition | withdrawing-a-player    |
        | standard | notes                             | deleting-a-note         |
        | standard | managers-and-scorers              | managers                |
        | standard | managers-and-scorers              | scorers                 |
        | teams    | teams                             | adding-a-team           |
        | teams    | teams                             | correcting-a-team       |
        | teams    | tests                             | adding-a-test           |
        | teams    | tests                             | changing-a-test         |
        | teams    | team-players                      | adding-a-player         |
        | teams    | team-players                      | correcting-a-player     |
        | teams    | scores                            | entering-a-score        |
        | teams    | scores                            | correcting-a-score      |
        | teams    | notes                             | deleting-a-note         |
        | teams    | managers-and-scorers              | managers                |
        | teams    | managers-and-scorers              | scorers                 |

  Rule: The first page of the help of every language offers popular questions and the subjects as cards

    The first page is the same in every language in what it offers, though not
    in its words: the same seven questions leading to the same articles, and the
    same five subjects, each with words under its title. The cards are made of
    these lists by the stylesheet, which finds them by their bookmarks.

    Scenario: Each language goes from its title straight to the popular questions
      Given the help of every language
      When the first page of each is read
      Then each has the popular questions straight after its title

    Scenario: Each language has a section of popular questions
      Given the help of every language
      When the first page of each is read
      Then each has the bookmark "popular-questions"

    Scenario: Each language has a section of subjects
      Given the help of every language
      When the first page of each is read
      Then each has the bookmark "subjects"

    Scenario: Each language asks the same seven questions
      Given the help of every language
      When the first page of each is read
      Then each has 7 popular questions

    Scenario Outline: Each language's popular question leads to the same article
      Given the help of every language
      When the first page of each is read
      Then the <number> popular question of each leads to "<address>"

      Examples:
        | number  | address                                                                  |
        | first   | /help/readers/following-a-tournament#finding-a-tournament                |
        | second  | /help/tournament-managers/standard-tournament/creating-a-tournament      |
        | third   | /help/tournament-managers/standard-tournament/players#add-a-player      |
        | fourth  | /help/tournament-managers/standard-tournament/scores#entering-a-score   |
        | fifth   | /help/accounts/signing-in#forgotten-password                             |
        | sixth   | /help/tournament-managers/standard-tournament/rankings                  |
        | seventh | https://worldcroquet.org/wcf-world-rankings/                             |

    Scenario: Each language has the five subjects
      Given the help of every language
      When the first page of each is read
      Then each has 5 subjects

    Scenario Outline: Each language's subject leads to the same page
      Given the help of every language
      When the first page of each is read
      Then each has a subject leading to "<address>"

      Examples:
        | address                      |
        | /help/readers               |
        | /help/accounts              |
        | /help/tournament-managers   |
        | /help/world-ranking-officers |
        | /help/api                    |

    Scenario: Each language says what is in each subject
      Given the help of every language
      When the first page of each is read
      Then each subject of each has words under its title

    Scenario: The bookmark of the question about a password leads to a heading
      Given the help of every language
      When the page "accounts/signing-in" of each is read
      Then each has the bookmark "forgotten-password"
