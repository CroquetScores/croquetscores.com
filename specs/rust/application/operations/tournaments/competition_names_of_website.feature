@postgres
Feature: The names of a website's competitions, to suggest one from

  The dialog that names a competition suggests names as one is typed, from
  what the website's competitions are already called, so that a tournament's
  "Block A" is written as the website's other tournaments write it rather
  than in a spelling of its own. The application answers the names: each
  once, however many competitions have it, and the one most competitions have
  first, since it is the one most likely to be wanted. Matching what was typed
  to them is the dialog's, which has it as it is typed, so every name is
  answered and not only those that match.

  The names are those of the competitions in use on the website asked about:
  not an archived competition's, nor those of an archived tournament, since
  neither is anywhere on the public site, and not another website's. A
  competition archived is called "Block A (1)" from then on, to leave its
  name free (`archive_competition.feature`), and that is the name not answered.

  A name the tournament being named in already has is left out, since another
  of its competitions with it would be refused
  (`Tournament.CompetitionNameTaken`). The tournament takes two names that
  differ only in capitals to be one name, and so do the names answered: they
  are counted as one, and answered once, in the capitals more competitions
  have it in. A name only an archived competition of the tournament has is not
  left out, since the tournament has it free to be given again.

  Those had by as many competitions are in alphabetical order, which is of the
  names in lower case, so that it does not depend on which capitals one of
  them happens to be written in.

  The names are those of the website's public pages, so the asking names
  nobody, and every scenario here asks with nobody signed in.

  A competition is added to the tournament created last.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"

  Rule: The names answered are those of the website's competitions in use

    Scenario: The name of another tournament's competition is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is answered

    Scenario: The name of a knockout is answered as a block's is
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the knockout "Finals"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Finals" is answered

    Scenario: A website with no competitions has no names
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then no name is answered

    Scenario: The name of an archived competition is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A (1)" is not answered

    Scenario: The name of a restored competition is answered again
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      And "organiser@example.com" has restored the competition "Block A (1)"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A (1)" is answered

    Scenario: The name of a competition of an archived tournament is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is not answered

    Scenario: The name of a competition of a restored tournament is answered again
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And "organiser@example.com" has restored the tournament "Autumn Open"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is answered

  Rule: The names are of the website asked about

    Scenario: The name of another website's competition is not answered
      Given the request came to "gateballscores.com"
      And "organiser@example.com" has created the tournament "Gateball Open"
      And "organiser@example.com" has added the block "Block A"
      And the request came to "croquetscores.com"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is not answered

    Scenario: The names of the website asked about are answered for it
      Given the request came to "gateballscores.com"
      And "organiser@example.com" has created the tournament "Gateball Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Gateball Classic"
      When the names of competitions are asked for, to name one in "Gateball Classic"
      Then the name "Block A" is answered

    Scenario: A website there is not is refused
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the request came to "example.com"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then it is refused with "Website.Unknown"

  Rule: A name the tournament already has is left out

    Scenario: A name the tournament has is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is not answered

    Scenario: A name the tournament has in other capitals is not answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "BLOCK A"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then no name is answered

    Scenario: A name only an archived competition of the tournament has is answered
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A (1)"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has archived the competition "Block A"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A (1)" is answered

    Scenario: The tournament's own names are answered when another tournament is named in
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Autumn Open"
      When the names of competitions are asked for, to name one in "Autumn Open"
      Then the name "Block A" is answered

    Scenario: Nothing is left out for a tournament there is not
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      When the names of competitions are asked for, to name one in a tournament there is not
      Then the name "Block A" is answered

  Rule: Each name is answered once, the one most competitions have first

    Scenario: A name had by two competitions is answered once
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then 1 name is answered

    Scenario: Names that differ only in capitals are answered once
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "BLOCK A"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then 1 name is answered

    Scenario: A name is answered in the capitals more competitions have it in
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "BLOCK A"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the name "Block A" is answered

    Scenario: The name more competitions have is first
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Pool B"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Pool B"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the first name answered is "Pool B"
      And the second name answered is "Block A"

    Scenario: Names in other capitals count towards the name
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the block "Pool B"
      And "organiser@example.com" has created the tournament "Winter Open"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the block "Pool B"
      And "organiser@example.com" has created the tournament "Summer Open"
      And "organiser@example.com" has added the block "POOL B"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the first name answered is "Pool B"
      And the second name answered is "Block A"

    Scenario: Names had as often are in alphabetical order
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Pool B"
      And "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the knockout "Finals"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the first name answered is "Block A"
      And the second name answered is "Finals"
      And the third name answered is "Pool B"

    Scenario: Alphabetical order does not depend on capitals
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "block B"
      And "organiser@example.com" has added the block "Block C"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the names of competitions are asked for, to name one in "Spring Open"
      Then the first name answered is "block B"
      And the second name answered is "Block C"
