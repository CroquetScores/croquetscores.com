@postgres
Feature: A tournament's file says what it is, who played and what was played

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_files.feature`, beside it.

  Background:
    Given the application's tournaments
    And the moment "2026-10-03T10:00:00Z"
    And a folder for the export that is a Git repository, there and empty
    And the folder has a remote of its own
    And the administrator is "administrator@example.com"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And the block is to be the best of 1
    And "organiser@example.com" has added the block "Block A"
    And the competition looked at is "Block A"
    And "Sam Someone" is entered in the competition
    And "Alex Another" is entered in the competition

  Rule: A file says what the tournament is

    Scenario: The file says the tournament's name
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament's name is "Spring Open"

    Scenario: The file says the sport
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the sport is "ac"

    Scenario: The file says the day the tournament started
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the first day is "2026-10-03"

    Scenario: The file says the day the tournament finished
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the last day is "2026-10-03"

    Scenario: The file says where it was played
      Given the tournament is to be played in the country "nz"
      And the tournament is to be played in the region "can"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the export script is run with "--folder export"
      And the file "2026/ac/autumn-open.json" is read
      Then the file says the country is "nz"

    Scenario: The file says the region
      Given the tournament is to be played in the country "nz"
      And the tournament is to be played in the region "can"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the export script is run with "--folder export"
      And the file "2026/ac/autumn-open.json" is read
      Then the file says the region is "can"

    Scenario: The file says which version of the layout it is
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the layout is version 2

    Scenario: The file says which tournament it is
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament's id is the one the site keeps "Spring Open" by

    Scenario: The file says the tournament is national
      Given the tournament has been made national
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is national

    Scenario: A national tournament is not said to be international
      Given the tournament has been made national
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is not international

    Scenario: The file says the tournament is international
      Given the tournament has been made international
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is international

    Scenario: An international tournament is not said to be national
      Given the tournament has been made international
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is not national

    Scenario: A tournament that is neither is not said to be national
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is not national

    Scenario: A tournament that is neither is not said to be international
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the tournament is not international

    Scenario: The file is laid out in full
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" is, with the id the site keeps "Spring Open" by:
        """
        {
          "layout": 2,
          "tournamentId": "the id",
          "name": "Spring Open",
          "sport": "ac",
          "firstDay": "2026-10-03",
          "lastDay": "2026-10-03",
          "country": "au",
          "region": "vic",
          "national": false,
          "international": false,
          "players": [
            {
              "playerId": "the id of Alex Another",
              "name": "Alex Another",
              "worldRankingName": "Alex Another",
              "handicap": null,
              "representing": null
            },
            {
              "playerId": "the id of Sam Someone",
              "name": "Sam Someone",
              "worldRankingName": "Sam Someone",
              "handicap": null,
              "representing": null
            }
          ],
          "competitions": [
            {
              "competitionId": "the id of Block A",
              "name": "Block A",
              "kind": "block",
              "games": [],
              "bestOf": 1
            }
          ]
        }
        """

    Scenario: The file is JSON
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" is JSON

  Rule: A file says who played and what they represent

    Scenario: A player is named
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file names the player "Sam Someone"

    Scenario: Every player is named
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file names the player "Alex Another"

    Scenario: A player says which they are
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the id of the player "Sam Someone" is the one the tournament keeps them by

    Scenario: A player says what they represent
      Given the player is to represent "Melbourne"
      And "organiser@example.com" has added the player "Pat Player"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Pat Player" represents "Melbourne"

    Scenario: A player who represents nothing says nothing
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Sam Someone" represents nothing

    Scenario: A player says what the world rankings know them by
      Given the player is to have the world ranking name "Patricia Rankings"
      And "organiser@example.com" has added the player "Pat Player"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the world rankings know "Pat Player" as "Patricia Rankings"

    Scenario: A player the world rankings were told nothing of is known by their name
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the world rankings know "Sam Someone" as "Sam Someone"

    Scenario: A player says what their handicap is
      Given the player is to have the handicap "5"
      And "organiser@example.com" has added the player "Pat Player"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Pat Player" has the handicap "5"

    Scenario: A player who has no handicap says none
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Sam Someone" has no handicap

    Scenario: A tournament nobody has been added to names no players
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When the export script is run with "--folder export"
      Then the file "2026/ac/autumn-open.json" writes its players as "[]"

    Scenario: A player who is archived is left out
      Given "organiser@example.com" has archived the player "Alex Another"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file does not name the player "Alex Another"

  Rule: A file says what was played

    Scenario: A competition is named
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file names the competition "Block A"

    Scenario: A competition says which it is
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says the id of the competition "Block A" is the one the tournament keeps it by

    Scenario: Two competitions are not given one id
      Given "organiser@example.com" has added the knockout "Finals"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the ids of the competitions "Block A" and "Finals" differ

    Scenario: A competition says it is a block
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Block A" is a block

    Scenario: A competition says it is a knockout
      Given "organiser@example.com" has added the knockout "Finals"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Finals" is a knockout

    Scenario: A competition says it is a Swiss
      Given "organiser@example.com" has added the Swiss "Open Swiss"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the file says "Open Swiss" is a Swiss

    Scenario: A game says who won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" is between "Sam Someone" and "Alex Another"

    Scenario: A game says which it is
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" has the id the competition keeps its last game by

    Scenario: The games of a competition do not share an id
      Given "organiser@example.com" has added the player "Chris Third"
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the ids of the first and second games of "Block A" differ

    Scenario: A block's second game entered is its second
      Given "organiser@example.com" has added the player "Chris Third"
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 9 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the second game of "Block A" is between "Alex Another" and "Chris Third"

    Scenario: A block's third game entered is its third
      Given "organiser@example.com" has added the player "Chris Third"
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 9 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the third game of "Block A" is between "Chris Third" and "Sam Someone"

    Scenario: A Swiss's second game entered is its second
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the Swiss "Open Swiss"
      And the competition looked at is "Open Swiss"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Sam Someone" 26 to 9 in the competition
      And "Alex Another" has beaten "Chris Third" 26 to 3 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the second game of "Open Swiss" is between "Chris Third" and "Sam Someone"

    Scenario: A game says which player won
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then in the first game of "Block A" the id of "Sam Someone" is the one the tournament keeps them by

    Scenario: A game says which player lost
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then in the first game of "Block A" the id of "Alex Another" is the one the tournament keeps them by

    Scenario: A game says what the first player scored
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then in the first game of "Block A" "Sam Someone" scored 26

    Scenario: A game says what the second player scored
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then in the first game of "Block A" "Alex Another" scored 17

    Scenario: A game is not said to be withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" is not withdrawn

    Scenario: A withdrawn game is kept
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then "Block A" has 1 game

    Scenario: A withdrawn game is said to be withdrawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" is withdrawn

    Scenario: A game is laid out in full
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" says of its competitions, with the ids the site keeps "Spring Open" by:
        """
          "competitions": [
            {
              "competitionId": "the id of Block A",
              "name": "Block A",
              "kind": "block",
              "games": [
                {
                  "gameId": "the id of the last game",
                  "players": [
                    {
                      "playerId": "the id of Sam Someone",
                      "name": "Sam Someone",
                      "score": "26"
                    },
                    {
                      "playerId": "the id of Alex Another",
                      "name": "Alex Another",
                      "score": "17"
                    }
                  ],
                  "drawn": false,
                  "withdrawn": false
                }
              ],
              "bestOf": 1
            }
          ]
        }
        """

    Scenario: A knockout's match is its games under the two who met
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 20 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first match of "Finals" is between "Sam Someone" and "Alex Another"

    Scenario: A game of a knockout says which it is
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of the first match of "Finals" has the id the competition keeps its last game by

    Scenario: A game of a knockout says which player won
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then in the first game of the first match of "Finals" the id of "Sam Someone" is the one the tournament keeps them by

    Scenario: A knockout's match has each game it was played in
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 20 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first match of "Finals" has 2 games

    Scenario: A knockout's games are in the order they were played
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 20 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the second game of the first match of "Finals" is between "Alex Another" and "Sam Someone"

    Scenario: Two others who met in a knockout are another match
      Given "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the player "Dana Fourth"
      And the tournament has the knockout "Plate"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Chris Third" is entered in the competition
      And "Dana Fourth" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Chris Third" has beaten "Dana Fourth" 26 to 3 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the second match of "Plate" is between "Chris Third" and "Dana Fourth"

    Scenario: A knockout is laid out in full
      Given the knockout is to have a draw of 2 places
      And its first round is to be the best of 3
      And "organiser@example.com" has added the knockout "Finals"
      And the competition looked at is "Finals"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" says of its competitions, with the ids the site keeps "Spring Open" by:
        """
          "competitions": [
            {
              "competitionId": "the id of Block A",
              "name": "Block A",
              "kind": "block",
              "games": [],
              "bestOf": 1
            },
            {
              "competitionId": "the id of Finals",
              "name": "Finals",
              "kind": "knockout",
              "matches": [
                {
                  "players": [
                    {
                      "playerId": "the id of Sam Someone",
                      "name": "Sam Someone"
                    },
                    {
                      "playerId": "the id of Alex Another",
                      "name": "Alex Another"
                    }
                  ],
                  "games": [
                    {
                      "gameId": "the id of the last game",
                      "players": [
                        {
                          "playerId": "the id of Sam Someone",
                          "name": "Sam Someone",
                          "score": "26"
                        },
                        {
                          "playerId": "the id of Alex Another",
                          "name": "Alex Another",
                          "score": "17"
                        }
                      ],
                      "drawn": false,
                      "withdrawn": false
                    }
                  ]
                }
              ]
            }
          ]
        }
        """

    Scenario: A Swiss's first game entered is its first
      Given "organiser@example.com" has added the Swiss "Open Swiss"
      And the competition looked at is "Open Swiss"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And "Alex Another" has beaten "Sam Someone" 26 to 9 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Open Swiss" is between "Sam Someone" and "Alex Another"

    Scenario: A Swiss with a withdrawn game is laid out in full
      Given "organiser@example.com" has added the Swiss "Open Swiss"
      And the competition looked at is "Open Swiss"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      And the score of "Sam Someone" beating "Alex Another" has been withdrawn
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" says of its competitions, with the ids the site keeps "Spring Open" by:
        """
          "competitions": [
            {
              "competitionId": "the id of Block A",
              "name": "Block A",
              "kind": "block",
              "games": [],
              "bestOf": 1
            },
            {
              "competitionId": "the id of Open Swiss",
              "name": "Open Swiss",
              "kind": "swiss",
              "games": [
                {
                  "gameId": "the id of the last game",
                  "players": [
                    {
                      "playerId": "the id of Sam Someone",
                      "name": "Sam Someone",
                      "score": "26"
                    },
                    {
                      "playerId": "the id of Alex Another",
                      "name": "Alex Another",
                      "score": "17"
                    }
                  ],
                  "drawn": false,
                  "withdrawn": true
                }
              ]
            }
          ]
        }
        """

    Scenario: A drawn game is said to be drawn
      Given "Sam Someone" has beaten "Alex Another" 13 to 13 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" is drawn

    Scenario: A game that was won is not said to be drawn
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-open.json" is read
      Then the first game of "Block A" is not drawn

  Rule: A file says nothing that a reader of the pages could not see

    Scenario: No email address is in the file
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" does not contain "organiser@example.com"

    Scenario: The manager is not named
      Given "olive@example.com" has an account, confirmed, called "Olive Organiser"
      And "olive@example.com" has created the tournament "Autumn Open"
      When the export script is run with "--folder export"
      Then the file "2026/ac/autumn-open.json" does not contain "Olive Organiser"

    Scenario: A note is not exported
      Given the manager note is to say "Bring a hat"
      And "organiser@example.com" has added the manager note "Bring a hat" to "Spring Open"
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" does not contain "Bring a hat"

    Scenario: A comment is not exported
      Given "organiser@example.com" has started the commentary "Finals day" on "Spring Open"
      And "organiser@example.com" has added the comment "What a hoop" to "Finals day" of "Spring Open"
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-open.json" does not contain "What a hoop"

    Scenario: An archived tournament is not exported
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the folder does not have the file "2026/ac/spring-open.json"

    Scenario: An archived gateball tournament is not exported
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Gate Open"
      And "organiser@example.com" has archived the tournament "Gate Open"
      When the export script is run with "--folder export"
      Then the folder does not have the file "2026/gb/gate-open.json"

  Rule: A tournament played by teams has its teams and its tests

    Background:
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team's name is to be "Australia"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Pat Player" to the team
      And "organiser@example.com" has added the player "Pam Partner" to the team
      And the team's name is to be "England"
      And the team is to be known for short as "ENG"
      And "organiser@example.com" has added the team described
      And "organiser@example.com" has added the player "Kim Keeper" to the team
      And "organiser@example.com" has added the player "Ken Kicker" to the team
      And the test's first team is to be "Australia"
      And the test's second team is to be "England"
      And the test is to be expected to have 2 matches
      And "organiser@example.com" has added the test
      And the competition looked at is "AUS v ENG"

    Scenario: The tournament has a file at its address
      When the export script is run with "--folder export"
      Then the folder has the file "2026/ac/spring-tests.json"

    Scenario: The file says the tournament's name
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the tournament's name is "Spring Tests"

    Scenario: A team is named
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file names the team "Australia"

    Scenario: A team says its short name
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the team "Australia" is known for short as "AUS"

    Scenario: A team's players are named
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the team "Australia" has the player "Pat Player"

    Scenario: A team's player says what the world rankings know them by
      Given the team looked at is "Australia"
      And the world ranking name is to be "Patrick Rankings"
      And "organiser@example.com" has changed the world ranking name of the team's player "Pat Player"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the world rankings know "Pat Player" of the team "Australia" as "Patrick Rankings"

    Scenario: A team's player the world rankings were told nothing of is known by their name
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the world rankings know "Pat Player" of the team "Australia" as "Pat Player"

    Scenario: A player is under their own team and no other
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the team "England" does not have the player "Pat Player"

    Scenario: The tournament has no players of its own
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file does not name a player outside a team

    Scenario: A team that is archived is left out
      Given "organiser@example.com" has archived the competition "AUS v ENG"
      And "organiser@example.com" has archived the team "England"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file does not name the team "England"

    Scenario: A player of a team who is archived is left out
      Given the team looked at is "England"
      And "organiser@example.com" has archived the team's player "Ken Kicker"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the team "England" does not have the player "Ken Kicker"

    Scenario: A test says which teams met
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first test is between "Australia" and "England"

    Scenario: A test names the first team first
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first team of the first test is "Australia"

    Scenario: A test says what each match is the best of
      Given the update makes the competition the best of 3
      And "organiser@example.com" has updated the test "AUS v ENG"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first test says each match is the best of 3

    Scenario: A match says who played, the first team's player first
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first match of the first test is between "Pat Player" and "Kim Keeper"

    Scenario: A match has its game
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first match of the first test has 1 game

    Scenario: A game says what the first team's player scored
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then in the first game of the first match of the first test "Pat Player" scored 17

    Scenario: A game says what the second team's player scored
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then in the first game of the first match of the first test "Kim Keeper" scored 26

    Scenario: The matches are in the order they began
      Given "Ken Kicker" has beaten "Pam Partner" 26 to 17 in the competition
      And "Pat Player" has beaten "Kim Keeper" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first match of the first test is between "Pam Partner" and "Ken Kicker"
      And the second match of the first test is between "Pat Player" and "Kim Keeper"

    Scenario: A test says which it is
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the id of the first test is the one the tournament keeps "AUS v ENG" by

    Scenario: A team's player says which they are
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says the id of the player "Pat Player" of the team "Australia" is the one the tournament keeps them by

    Scenario: A game of a test says which player played
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then in the first game of the first match of the first test the id of "Kim Keeper" of the team "England" is the one the tournament keeps them by

    Scenario: A game of a test says the first team's player first
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first game of the first match of the first test is between "Pat Player" and "Kim Keeper"

    Scenario: A game of a test says which it is
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first game of the first match of the first test has the id the competition keeps its last game by

    Scenario: A game of a test is not said to be withdrawn
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first game of the first match of the first test is not withdrawn

    Scenario: A test in a group says which
      Given the test's first team is to be "England"
      And the test's second team is to be "Australia"
      And the test is to be in the group "Block A"
      And "organiser@example.com" has added the test
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the second test is in the group "Block A"

    Scenario: A test in no group says nothing of one
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the first test is in no group

    Scenario: A test that is archived is left out
      Given "organiser@example.com" has archived the competition "AUS v ENG"
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file has 0 tests

    Scenario: How the teams stand is not in the file
      Given "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file does not say how the teams stand

    Scenario: No flag is in the file
      Given the update has the team fly the flag "au"
      And "organiser@example.com" has updated the team "Australia"
      And "Kim Keeper" has beaten "Pat Player" 26 to 17 in the competition
      When the export script is run with "--folder export"
      And the file "2026/ac/spring-tests.json" is read
      Then the file says no flag

    Scenario: No email address is in the file
      When the export script is run with "--folder export"
      Then the file "2026/ac/spring-tests.json" does not contain "organiser@example.com"

    Scenario: It counts it with the tournament the feature began with
      When the export script is run with "--folder export"
      Then the export script says 2 tournaments were written

    Scenario: An archived tournament played by teams is not exported
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the export script is run with "--folder export"
      Then the folder does not have the file "2026/ac/spring-tests.json"
