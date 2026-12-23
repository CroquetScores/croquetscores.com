@postgres
Feature: The folder exported to is a Git repository, pulled before a run and pushed after it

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

  Rule: The folder is needed and is a repository

    Scenario: Without the folder the script is refused
      When the export script is run with ""
      Then the export script exits with failure

    Scenario: Without the folder it says it is needed
      When the export script is run with ""
      Then the export script says the folder is needed

    Scenario: A refused run writes nothing
      When the export script is run with ""
      Then the folder has no files in it

    Scenario: A refused run commits nothing
      When the export script is run with ""
      Then the folder has no commits

    Scenario: A folder that is not there is refused
      Given the folder for the export is not there
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A folder that is not there is not made
      Given the folder for the export is not there
      When the export script is run with "--folder export"
      Then the folder is still not there

    Scenario: A folder that is not a repository is refused
      Given the folder for the export is not a Git repository
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A folder that is not a repository says why
      Given the folder for the export is not a Git repository
      When the export script is run with "--folder export"
      Then the export script says the folder is not a Git repository

    Scenario: A folder that is not a repository is written nothing
      Given the folder for the export is not a Git repository
      When the export script is run with "--folder export"
      Then the folder has no files in it

    Scenario: A repository with no remote is refused
      Given the folder has no remote
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A repository with no remote says why
      Given the folder has no remote
      When the export script is run with "--folder export"
      Then the export script says the folder has no remote

    Scenario: A repository with no remote is written nothing
      Given the folder has no remote
      When the export script is run with "--folder export"
      Then the folder has no files in it

    Scenario: An unknown flag is refused
      When the export script is run with "--folder export --force"
      Then the export script exits with failure

    Scenario: A website is not asked for
      When the export script is run with "--website croquetscores.com --folder export"
      Then the export script exits with failure

  Rule: The folder is pulled before the run

    Scenario: What the remote has is there to be written over
      Given the remote has the file "NOTES.md" that the folder does not
      When the export script is run with "--folder export"
      Then the folder has the file "NOTES.md"

    Scenario: What the remote has is kept in the push
      Given the remote has the file "NOTES.md" that the folder does not
      When the export script is run with "--folder export"
      Then the remote has the file "NOTES.md"

    Scenario: The pull is made before the first file is written
      Given the remote has the file "NOTES.md" that the folder does not
      When the export script is run with "--folder export"
      Then the folder was pulled before "2026/ac/spring-open.json" was written

    Scenario: A remote that cannot be pulled from is refused
      Given the remote cannot be pulled from
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A remote that cannot be pulled from says so
      Given the remote cannot be pulled from
      When the export script is run with "--folder export"
      Then the export script says the folder could not be pulled

    Scenario: A remote that cannot be pulled from is written nothing
      Given the remote cannot be pulled from
      When the export script is run with "--folder export"
      Then the folder has no files in it

    Scenario: A folder and a remote that have each gone their own way are refused
      Given the folder has a commit that the remote does not
      And the remote has a commit that the folder does not
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A folder and a remote that have each gone their own way are not merged
      Given the folder has a commit that the remote does not
      And the remote has a commit that the folder does not
      When the export script is run with "--folder export"
      Then the folder has no merge

    Scenario: A folder and a remote that have each gone their own way are written nothing
      Given the folder has a commit that the remote does not
      And the remote has a commit that the folder does not
      When the export script is run with "--folder export"
      Then the folder does not have the file "2026/ac/spring-open.json"

    Scenario: A remote with nothing on it yet is not pulled from
      When the export script is run with "--folder export"
      Then the folder was not pulled

    Scenario: The remote called origin is the one pulled from
      Given the remote has the file "NOTES.md" that the folder does not
      And the folder also has the remote "backup", which is not there
      When the export script is run with "--folder export"
      Then the folder has the file "NOTES.md"

    Scenario: A folder that is not on a branch is refused
      Given the folder is not on a branch
      When the export script is run with "--folder export"
      Then the export script says the folder could not be pulled

  Rule: What a run changed is staged, committed and pushed

    Scenario: The files written are committed
      When the export script is run with "--folder export"
      Then the folder's last commit has the file "2026/ac/spring-open.json"

    Scenario: The commit is pushed
      When the export script is run with "--folder export"
      Then the remote has the file "2026/ac/spring-open.json"

    Scenario: A gateball file is pushed with a croquet one
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Gate Open"
      When the export script is run with "--folder export"
      Then the remote has the file "2026/gb/gate-open.json"

    Scenario: The commit is of both sports in one
      Given the request came to "gateballscores.com"
      And the sport "gb"
      And "organiser@example.com" has created the tournament "Gate Open"
      When the export script is run with "--folder export"
      Then the folder has 1 commit

    Scenario: The commit says how many tournaments were written
      When the export script is run with "--folder export"
      Then the folder's last commit message says 1 tournament was written

    Scenario: A file removed is committed as removed
      Given the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the folder's last commit has removed the file "2026/ac/spring-open.json"

    Scenario: A file removed is removed from the remote
      Given the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export"
      Then the remote does not have the file "2026/ac/spring-open.json"

    Scenario: A run that changed nothing makes no commit
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the folder has 1 commit

    Scenario: A run that changed nothing says so
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the export script says there was nothing to commit

    Scenario: A run that changed nothing is not a failure
      Given the export script has been run with "--folder export"
      When the export script is run with "--folder export"
      Then the export script exits with success

    Scenario: A file that is not a tournament's is not committed
      Given the folder has the file "README.md" containing "About this data"
      When the export script is run with "--folder export"
      Then the folder's last commit does not have the file "README.md"

    Scenario: A file that is not a tournament's is left unstaged
      Given the folder has the file "README.md" containing "About this data"
      When the export script is run with "--folder export"
      Then the file "README.md" is not staged

    Scenario: Another change that was staged is not committed
      Given the folder has the file "README.md" containing "About this data"
      And the file "README.md" is staged
      When the export script is run with "--folder export"
      Then the folder's last commit does not have the file "README.md"

    Scenario: A run that failed commits nothing
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the folder has no commits

    Scenario: A run that failed pushes nothing
      Given writing a file fails
      When the export script is run with "--folder export"
      Then the remote has no commits

    Scenario: A commit that cannot be pushed is kept
      Given pushing to the remote fails
      When the export script is run with "--folder export"
      Then the folder has 1 commit

    Scenario: A push that failed is said
      Given pushing to the remote fails
      When the export script is run with "--folder export"
      Then the export script says pushing failed

    Scenario: A push that failed exits with failure
      Given pushing to the remote fails
      When the export script is run with "--folder export"
      Then the export script exits with failure

    Scenario: A commit that was not pushed is pushed by the next run
      Given pushing to the remote fails
      And the export script has been run with "--folder export"
      And pushing to the remote works
      When the export script is run with "--folder export"
      Then the remote has the file "2026/ac/spring-open.json"

    Scenario: It says it pushed
      When the export script is run with "--folder export"
      Then the export script says the files were pushed

    Scenario: A file a run wrote and could not commit is committed by the next
      Given committing fails
      And the export script has been run with "--folder export"
      And committing works
      When the export script is run with "--folder export"
      Then the folder's last commit has the file "2026/ac/spring-open.json"

    Scenario: A file a run removed and could not commit is committed as removed by the next
      Given the export script has been run with "--folder export"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And committing fails
      And the export script has been run with "--folder export"
      And committing works
      When the export script is run with "--folder export"
      Then the folder's last commit has removed the file "2026/ac/spring-open.json"

    Scenario: A file moved by a run that could not commit is committed as moved by the next
      Given the export script has been run with "--folder export"
      And the tournament has been moved to the sport "gc"
      And committing fails
      And the export script has been run with "--folder export"
      And committing works
      When the export script is run with "--folder export"
      Then the folder's last commit has removed the file "2026/ac/spring-open.json"

    Scenario: A file written that Git is told to ignore fails the run
      Given the folder's Git is told to ignore "2026/"
      When the export script is run with "--folder export"
      Then the export script says committing failed

  Rule: A test run calls no Git command

    Scenario: A test run writes the files
      When the export script is run with "--folder export --test"
      Then the folder has the file "2026/ac/spring-open.json"

    Scenario: A test run calls no Git command
      When the export script is run with "--folder export --test"
      Then no Git command was run

    Scenario: A test run makes no commit
      When the export script is run with "--folder export --test"
      Then the folder has no commits

    Scenario: A test run pushes nothing
      When the export script is run with "--folder export --test"
      Then the remote has no commits

    Scenario: A test run needs no repository
      Given the folder for the export is not a Git repository
      When the export script is run with "--folder export --test"
      Then the folder has the file "2026/ac/spring-open.json"

    Scenario: A test run needs no remote
      Given the folder has no remote
      When the export script is run with "--folder export --test"
      Then the export script exits with success

    Scenario: A test run removes the file of a tournament that is no longer public
      Given the export script has been run with "--folder export --test"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the export script is run with "--folder export --test"
      Then the folder does not have the file "2026/ac/spring-open.json"

    Scenario: A test run may be told it is one before the folder
      When the export script is run with "--test --folder export"
      Then the export script says it was a test run

    Scenario: A test run that fails calls no Git command
      Given writing a file fails
      When the export script is run with "--folder export --test"
      Then no Git command was run

    Scenario: A test run says it was a test
      When the export script is run with "--folder export --test"
      Then the export script says it was a test run

    Scenario: A test run says how many it wrote
      When the export script is run with "--folder export --test"
      Then the export script says 1 tournament was written

    Scenario: A test run of a folder that is not there is refused
      Given the folder for the export is not there
      When the export script is run with "--folder export --test"
      Then the export script exits with failure

    Scenario: A test run that fails is emailed
      Given writing a file fails
      When the export script is run with "--folder export --test"
      Then an email was sent to "administrator@example.com"
