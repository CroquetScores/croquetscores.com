@browser @postgres
Feature: The name of a competition suggests the names the website already has

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the competitions of "Spring Open" are open

  Rule: The name suggests the names of competitions the website already has

    Competitions run again under the same names, "Bronze Medal" and "Open
    Singles" from one tournament to the next, so the name is offered back as it
    was last typed, as the tournament's name is (`new.feature`). The names
    offered are those of the competitions in use in every tournament on the
    website being read, whoever runs it, which are on its public pages already,
    and none from the other website. A name is offered once however many
    competitions have it.

    A name is offered where every word typed is somewhere in it, in any order
    and any case. A name the tournament already has is not offered, since
    another competition of the tournament with it would be refused
    (`Tournament.CompetitionNameTaken`), and a competition being changed is
    not offered its own name. Choosing a suggestion puts its name in the field,
    to be changed like anything else typed there.

    Scenario: A name that has every word typed is suggested
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "CNSW Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: A name that lacks a word typed is not suggested
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "CNSW Silver" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is not suggested

    Scenario: Nothing is suggested before anything is typed
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then no name is suggested

    Scenario: A competition of a tournament the reader has no part in is suggested
      Given "other@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: A competition of the other website is not suggested
      Given "organiser@example.com" has created the tournament "Autumn Open" on the website "gateballscores.com"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then no name is suggested

    Scenario: A competition that has been archived is not suggested
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And "organiser@example.com" has archived the competition "CNSW AC Bronze Medal" in "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then no name is suggested

    Scenario: A name held by several competitions is suggested once
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Winter Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then 1 name is suggested

    Scenario: A name the tournament already has is not suggested
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then no name is suggested

    Scenario: Choosing a suggestion puts its name in the field
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "CNSW AC Bronze Medal" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "CNSW Bronze" is typed as the "Name"
      When the name "CNSW AC Bronze Medal" is chosen
      Then "Name" says "CNSW AC Bronze Medal"

    Scenario: A competition being changed is not offered its own name
      Given "organiser@example.com" has added the block "Bronze Medal" to "Spring Open"
      And "organiser@example.com" has added the block "Bronze Plate" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Bronze Medal"
      When "Bronze" is typed as the "Name"
      Then no name is suggested

  Rule: The names most used are suggested first

    Not more than a few names are suggested, so which come first decides which
    are seen: "Bronze Medal" is run in a great many tournaments and "Bronze
    Cup" in one, and the reader typing "Bronze" is most likely after the first.
    A name is as used as the number of competitions in use that have it, across
    the website's tournaments that are not archived. "Block A" and "block A"
    are one name, as the tournament takes them to be
    (`Tournament.CompetitionNameTaken`), so they are counted together and
    offered once, in the capitals more competitions have it in. Names used as
    often as one another come in alphabetical order, so that what is suggested
    does not move about for no reason.

    Scenario: The name more competitions have is suggested before one fewer have
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Winter Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the first name suggested is "Bronze Medal"

    Scenario: The name fewer competitions have is suggested after
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Winter Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the second name suggested is "Bronze Cup"

    Scenario: Names used as often as one another are suggested in alphabetical order
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Plate" to "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the first name suggested is "Bronze Cup"

    Scenario: Names that differ only in capitals are counted together
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Awards" to "Winter Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze CUP" to "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the second name suggested is "Bronze Awards"

    Scenario: Names that differ only in capitals are suggested once
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze CUP" to "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then 1 name is suggested

    Scenario: A name is suggested in the capitals more competitions have it in
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Winter Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze CUP" to "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the first name suggested is "Bronze Cup"

    Scenario: A name the tournament has in other capitals is not suggested
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze CUP" to "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then no name is suggested

    Scenario: A competition of an archived tournament is not counted
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Bronze Cup" to "Autumn Open"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Winter Open"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Bronze Medal" to "Summer Open"
      And "organiser@example.com" has archived the tournament "Summer Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When "Bronze" is typed as the "Name"
      Then the first name suggested is "Bronze Cup"
