@postgres
Feature: A tournament found by its address, through the website's own interface

  The admin finds a tournament, its competitions and its teams by the address
  they are at, as "2026/ac/spring-open", and asks for each as the page that
  shows it, or as the form that changes it. A tournament that has moved, as
  one does when its year or its sport is changed, is still found at the address
  it had, and says where it is now.

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so, and an address no
  tournament has been found at is refused with `UpdateTournament.NoSuchTournament`.
  What a reader who has no part in a tournament is refused is always the same
  whether the tournament is archived or not, so that they learn nothing of it.
  An archived tournament can only be restored, and is refused with
  `Tournament.Archived` to those who have a part in it.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "admin@example.com" has an account, confirmed, called "Ada Administrator"
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"

  Rule: A manager asks for a tournament as the form that changes it begins

    Only a manager can change a tournament, so only a manager is shown it
    so.

    Scenario: The tournament's name is said
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Open"

    Scenario: The tournament's address is said
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the address is "2026/ac/spring-open"

    Scenario: The tournament's first and last days are said
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the starting day is "2026-10-03"
      And the website says the finishing day is "2026-10-05"

    Scenario: The tournament's sport and country are said
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the sport is "ac"
      And the website says the country is "au"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the API says the answer is not to be kept

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in it is refused
      Given the caller is signed in as "reader@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An archived tournament is refused to its manager
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.Archived"

    Scenario: An archived tournament is refused to a reader with no part in it as any is
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "reader@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/nothing-here" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A reader who is not signed in is told so
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

  Rule: A manager changes a tournament

    Everything it is is said again, so the form sends it whole; what the
    answer says is where it is found afterwards. A change that alters nothing
    is accepted and recorded as nothing.

    Scenario: A tournament's name is changed
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      And the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Masters"

    Scenario: A tournament that is changed is answered with where it is found
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the address is "2026/ac/spring-open"

    Scenario: A tournament moved to another sport is found at its new address
      Given the caller is signed in as "organiser@example.com"
      And the change is to the sport "gc"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the address is "2026/gc/spring-open"

    Scenario: A tournament that has moved is still found at the address it had
      Given the caller is signed in as "organiser@example.com"
      And the change is to the sport "gc"
      And the tournament at "2026/ac/spring-open" is changed
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the address is "2026/gc/spring-open"

    Scenario: A tournament moved to another year is found at its new address
      Given the caller is signed in as "organiser@example.com"
      And the change is to the starting day "2027-03-01"
      And the change is to the finishing day "2027-03-02"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the address is "2027/ac/spring-open"

    Scenario: A change that alters nothing is accepted
      Given the caller is signed in as "organiser@example.com"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the address is "2026/ac/spring-open"

    Scenario: A tournament with no name is refused
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name ""
      When the tournament at "2026/ac/spring-open" is changed
      Then the website names the broken rule "TournamentName.Missing"

    Scenario: A refused change leaves the tournament as it was
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name ""
      And the tournament at "2026/ac/spring-open" is changed
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Open"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in it may not change it
      Given the caller is signed in as "reader@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A refusal for want of being a manager changes nothing
      Given the caller is signed in as "reader@example.com"
      And the change is to the name "Spring Masters"
      And the tournament at "2026/ac/spring-open" is changed
      And the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Open"

    Scenario: An archived tournament may not be changed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website refuses it with "Tournament.Archived"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/nothing-here" is changed
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A reader who is not signed in is told so
      Given the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the change is to the name "Spring Masters"
      When the tournament at "2026/ac/spring-open" is changed
      Then the website says the reader is not signed in

  Rule: A manager or a scorer asks for a tournament as its page shows it

    The reader's part in it is what the page offers them: all its tabs to a
    manager, and its competitions alone to a scorer. A world ranking officer
    with no part in it is offered its players alone.

    Scenario: A manager's part is that of a manager
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader's part is "manager"

    Scenario: A scorer's part is that of a scorer
      Given the caller is signed in as "scorer@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader's part is "scorer"

    Scenario: A world ranking officer with no part in it has the part of an officer
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader's part is "rankingOfficer"

    Scenario: The tournament's name and address are said
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Open"
      And the website says the address is "2026/ac/spring-open"

    Scenario: A tournament of players is not played by teams
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says it is not played by teams

    Scenario: A tournament played in a team format is played by teams
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says it is played by teams

    Scenario: A manager may not delete it
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader may not delete it

    Scenario: A tournament that has moved is still found at the address it had
      Given the caller is signed in as "organiser@example.com"
      And the change is to the sport "gc"
      And the tournament at "2026/ac/spring-open" is changed
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the address is "2026/gc/spring-open"

    Scenario: A reader with no part in it is refused
      Given the caller is signed in as "reader@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An archived tournament is refused to its manager
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.Archived"

    Scenario: An archived tournament is refused to its scorer
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "scorer@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.Archived"

    Scenario: An archived tournament is refused to a reader with no part in it as any is
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "reader@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/nothing-here" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the page of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

  Rule: An administrator asks for every event kept of a tournament

    The events are answered as they were kept, oldest first, which is why only
    an administrator may read them, a tournament's manager among those who may
    not. A tournament that is archived has events too, and one that has moved
    is found at the address it had.

    Scenario: The tournament's name is said
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the website says the name is "Spring Open"

    Scenario: The first event is the tournament being created
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the first event is of the kind "tournament-created"

    Scenario: A later event comes after an earlier
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the event of the kind "tournament-scorer-added" comes after the event of the kind "tournament-created"

    Scenario: An archived tournament has its events
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the first event is of the kind "tournament-created"

    Scenario: A tournament that has moved is found at the address it had
      Given the caller is signed in as "organiser@example.com"
      And the change is to the sport "gc"
      And the tournament at "2026/ac/spring-open" is changed
      And the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the website says the name is "Spring Open"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/nothing-here" are asked for
      Then the website refuses it with "EventsOfTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A manager who is no administrator is refused
      Given the caller is signed in as "organiser@example.com"
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A manager who is no administrator is refused whether the tournament is there or not
      Given the caller is signed in as "organiser@example.com"
      When the events of the tournament at "2026/ac/nothing-here" are asked for
      Then the website refuses it with "Account.NotAnAdministrator"

    Scenario: A reader who is not signed in is told so
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "admin@example.com" has made a key that may read and write
      And the caller sends that key
      When the events of the tournament at "2026/ac/spring-open" are asked for
      Then the website says the reader is not signed in

  Rule: A manager or a scorer asks for a competition as its page shows it

    Its page opens on its scores once it has a game in use, and on its players
    until then.

    Background:
      Given "organiser@example.com" has added the block "Final Stage" to "Spring Open"

    Scenario: The competition's name is said
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Final Stage"

    Scenario: The competition says what kind it is
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the kind is "block"

    Scenario: The competition says where it is found
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the slug is "final-stage"
      And the website says the tournament's address is "2026/ac/spring-open"

    Scenario: A manager's part is that of a manager
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader's part is "manager"

    Scenario: A scorer's part is that of a scorer
      Given the caller is signed in as "scorer@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader's part is "scorer"

    Scenario: A competition with no game has none
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the competition has no games

    Scenario: A competition with a game has one
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the competition has games

    Scenario: A competition played as Advantage says so
      Given the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Golf Open"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Advantage Stage" to "Golf Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "advantage-stage" of the tournament at "2026/gc/golf-open" is asked for
      Then the website says it is played as Advantage

    Scenario: A competition not played as Advantage does not say so
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says it is not played as Advantage

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NotAManagerOrScorer"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "nothing-here" of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Final Stage" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.CompetitionArchived"

    Scenario: A competition of an archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website refuses it with "Tournament.Archived"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/nothing-here" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the page of the competition "final-stage" of the tournament at "2026/ac/spring-open" is asked for
      Then the website says the reader is not signed in

  Rule: A manager asks for a team as its page shows it

    A team's players are its managers' to say, so only they see it: a scorer
    does not, and a world ranking officer sees it to change its players' world
    ranking names alone.

    Background:
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"

    Scenario: The team's name is said
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the name is "Australia"

    Scenario: The team's short name is said
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the short name is "AUS"

    Scenario: The team says where it is found
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the slug is "aus"
      And the website says the tournament's address is "2026/ac/spring-tests"

    Scenario: A manager may change the team's players
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the reader manages the tournament

    Scenario: A world ranking officer sees it and may not change the team's players
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the reader does not manage the tournament

    Scenario: A scorer is refused
      Given the caller is signed in as "scorer@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given the caller is signed in as "reader@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website refuses it with "Tournament.NotAManager"

    Scenario: A team the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "nothing-here" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website refuses it with "Tournament.NoSuchTeam"

    Scenario: An archived team is refused
      Given "organiser@example.com" has archived the team "Australia" in "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website refuses it with "Tournament.TeamArchived"

    Scenario: A team of an archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      And the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website refuses it with "Tournament.Archived"

    Scenario: An address with no tournament is refused
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/nothing-here" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: The answer is not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is told so
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the page of the team "aus" of the tournament at "2026/ac/spring-tests" is asked for
      Then the website says the reader is not signed in

  Rule: A tournament made on another website is not found at its address

    A tournament belongs to the website it was made on, and its public pages
    and the interface for apps are found there alone. The admin's are the same:
    asked for on any other website, a tournament is refused as an address with
    no tournament is, to its own managers and to an administrator as to anybody,
    so that whoever asks croquetscores.com whether a tournament is there is not
    told of one on try.croquetscores.com, and then set to change that one
    believing it is the real one.

    Background:
      Given "organiser@example.com" has created the tournament "Practice Open" on the website "try.croquetscores.com"

    Scenario: Its form is refused on another website
      Given the caller is signed in as "organiser@example.com"
      When the form to change the tournament at "2026/ac/practice-open" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A change to it is refused on another website
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name "Practice Masters"
      When the tournament at "2026/ac/practice-open" is changed
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A change refused on another website changes nothing
      Given the caller is signed in as "organiser@example.com"
      And the change is to the name "Practice Masters"
      And the tournament at "2026/ac/practice-open" is changed
      And a site served as "try.croquetscores.com"
      When the form to change the tournament at "2026/ac/practice-open" is asked for
      Then the website says the name is "Practice Open"

    Scenario: Its page is refused on another website
      Given the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/practice-open" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: Its page is refused on another website to an administrator
      Given the caller is signed in as "admin@example.com"
      When the page of the tournament at "2026/ac/practice-open" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: Its page is refused on another website to a reader with no part in it as any address with no tournament is
      Given the caller is signed in as "reader@example.com"
      When the page of the tournament at "2026/ac/practice-open" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: Its page is found on its own website
      Given a site served as "try.croquetscores.com"
      And the caller is signed in as "organiser@example.com"
      When the page of the tournament at "2026/ac/practice-open" is asked for
      Then the website says the name is "Practice Open"

    Scenario: Its events are refused on another website
      Given the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/practice-open" are asked for
      Then the website refuses it with "EventsOfTournament.NoSuchTournament"

    Scenario: Its events are found on its own website
      Given a site served as "try.croquetscores.com"
      And the caller is signed in as "admin@example.com"
      When the events of the tournament at "2026/ac/practice-open" are asked for
      Then the website says the name is "Practice Open"

    Scenario: A competition of it is refused on another website
      Given "organiser@example.com" has added the block "Practice Stage" to "Practice Open"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "practice-stage" of the tournament at "2026/ac/practice-open" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A competition of it is found on its own website
      Given "organiser@example.com" has added the block "Practice Stage" to "Practice Open"
      And a site served as "try.croquetscores.com"
      And the caller is signed in as "organiser@example.com"
      When the page of the competition "practice-stage" of the tournament at "2026/ac/practice-open" is asked for
      Then the website says the name is "Practice Stage"

    Scenario: A team of it is refused on another website
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Practice Tests" on the website "try.croquetscores.com"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Practice Tests"
      And the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/practice-tests" is asked for
      Then the website refuses it with "UpdateTournament.NoSuchTournament"

    Scenario: A team of it is found on its own website
      Given the tournament is to be played in the format "Interstate Shield"
      And "organiser@example.com" has created the tournament "Practice Tests" on the website "try.croquetscores.com"
      And the team is to be known for short as "AUS"
      And "organiser@example.com" has added the team "Australia" to "Practice Tests"
      And a site served as "try.croquetscores.com"
      And the caller is signed in as "organiser@example.com"
      When the page of the team "aus" of the tournament at "2026/ac/practice-tests" is asked for
      Then the website says the name is "Australia"
