Feature: A script deploys from the administrator's own computer

  An administrator puts a commit up on the server from their own computer,
  with a script:

      npm run deploy
      npm run deploy -- my-branch
      npm run deploy -- origin/my-branch

  The script no longer signs in to the server. It starts the Deploy workflow
  in GitHub for the commit chosen, because only that workflow builds the
  Rust programs for a commit and sends them to the server
  (`deploying.md` sections 8 and 9), and the server refuses a deploy that
  brings none. The workflow is started from main, whose copy of the workflow
  is the one allowed the server's key, and is told the commit to build and
  put up, so a branch can still be deployed without its own copy of the
  workflow being trusted with the key.

  With nothing after it the script deploys `origin/main`, the commit the
  repository on GitHub has for main, and not whatever main is on the
  computer it is run from. The computer's own main is often behind, or
  ahead with work nobody has merged, and a deploy from it would put up a
  commit the administrator did not mean. The workflow is given that commit
  itself, and not told to deploy main, so that a merge in between does not
  change what goes up.

  A branch can be named instead. A name on its own is the computer's own
  branch, since it is the work being tried that is usually not yet on GitHub's
  copy of the branch. A name starting `origin/` is GitHub's copy of it. Either
  way the script goes to GitHub first and asks for what is new there, so that
  `origin/main` is main as it is now and not as it was when last looked at.

  GitHub builds the commit, so a commit that is only on this computer cannot
  be put up, and the script says to push it first. Pushing is not done for
  the administrator: what leaves the computer is theirs to send.

  The workflow is started with the GitHub command line (`gh`), signed in as
  the administrator, which is how they already use GitHub from their
  computer; no token is kept in `.env` for it. The script then follows the
  run to its end, says where it can be watched, and ends as it ended.

  These scenarios run the script's own function, with the world it is given
  (git and GitHub) standing in for the real ones. Nothing in them reaches
  GitHub or a server, and nothing is deployed.

  Background:
    Given "origin/main" is the commit "1111111111111111111111111111111111111111"

  Rule: With no branch named, origin/main is deployed

    Scenario: The commit of origin/main is deployed
      When the script is run with no branch
      Then the Deploy workflow is started for the commit "1111111111111111111111111111111111111111"

    Scenario: The script says which commit it is deploying
      When the script is run with no branch
      Then the deploy script says "origin/main"

    Scenario: The script says the commit itself
      When the script is run with no branch
      Then the deploy script says "1111111111111111111111111111111111111111"

    Scenario: The computer's own main is not what is deployed
      Given the branch "main" is the commit "2222222222222222222222222222222222222222"
      When the script is run with no branch
      Then the Deploy workflow is started for the commit "1111111111111111111111111111111111111111"

    Scenario: GitHub is asked for what is new first
      When the script is run with no branch
      Then GitHub was asked for what is new

    Scenario: GitHub is asked before the branch is looked up
      When the script is run with no branch
      Then GitHub was asked for what is new before any branch was looked up

  Rule: A name on its own is the computer's own branch

    Scenario: A local branch that GitHub has is deployed
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      And the commit "3333333333333333333333333333333333333333" is on GitHub
      When the script is run with the branch "trial"
      Then the Deploy workflow is started for the commit "3333333333333333333333333333333333333333"

    Scenario: A local branch is not taken for GitHub's copy of the same name
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      And the commit "3333333333333333333333333333333333333333" is on GitHub
      And "origin/trial" is the commit "4444444444444444444444444444444444444444"
      When the script is run with the branch "trial"
      Then the Deploy workflow is started for the commit "3333333333333333333333333333333333333333"

    Scenario: A local branch that is only on this computer is refused
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      When the script is run with the branch "trial"
      Then the deploy script exits with failure
      And the deploy script says "Push trial first"

    Scenario: A refused branch is not deployed
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      When the script is run with the branch "trial"
      Then the Deploy workflow is not started

    Scenario: A branch that is not there is said with how to name GitHub's copy
      When the script is run with the branch "nothing"
      Then the deploy script says "origin/nothing"

    Scenario: A branch that is not there is refused
      When the script is run with the branch "nothing"
      Then the deploy script exits with failure
      And the deploy script says "nothing"

  Rule: A name starting origin/ is GitHub's copy

    Scenario: GitHub's copy of a branch is deployed
      Given "origin/trial" is the commit "4444444444444444444444444444444444444444"
      When the script is run with the branch "origin/trial"
      Then the Deploy workflow is started for the commit "4444444444444444444444444444444444444444"

    Scenario: GitHub's copy is not taken for a local branch of the same name
      Given "origin/trial" is the commit "4444444444444444444444444444444444444444"
      And the branch "trial" is the commit "3333333333333333333333333333333333333333"
      When the script is run with the branch "origin/trial"
      Then the Deploy workflow is started for the commit "4444444444444444444444444444444444444444"

    Scenario: A branch GitHub does not have is refused
      When the script is run with the branch "origin/nothing"
      Then the deploy script exits with failure
      And the deploy script says "origin/nothing"

  Rule: Nothing is deployed unless it is clear what and where

    Scenario: More than one branch is refused
      When the script is run with the branches "one" and "two"
      Then the deploy script exits with failure
      And the deploy script says "Usage"

    Scenario: A refused request is not deployed
      When the script is run with the branches "one" and "two"
      Then the Deploy workflow is not started

    Scenario: GitHub being out of reach is said, with why
      Given GitHub cannot be reached
      When the script is run with no branch
      Then the deploy script says "no route to github.com"

    Scenario: GitHub being out of reach is refused
      Given GitHub cannot be reached
      When the script is run with no branch
      Then the deploy script exits with failure
      And the Deploy workflow is not started

  Rule: The workflow is started from main and told the commit

    Scenario: The workflow is started from main
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      And the commit "3333333333333333333333333333333333333333" is on GitHub
      When the script is run with the branch "trial"
      Then the Deploy workflow is started from "main"

    Scenario: The script says where the run can be watched
      When the script is run with no branch
      Then the deploy script says the address of the run

    Scenario: GitHub's command line not signed in is refused, with how to sign in
      Given GitHub's command line is not signed in
      When the script is run with no branch
      Then the deploy script exits with failure
      And the deploy script says "gh auth login"

    Scenario: GitHub's command line not there is refused, with where to get it
      Given GitHub's command line is not installed
      When the script is run with no branch
      Then the deploy script exits with failure
      And the deploy script says "cli.github.com"

    Scenario: GitHub refusing to start the Deploy workflow is a failure
      Given GitHub refuses to start the Deploy workflow
      When the script is run with no branch
      Then the deploy script exits with failure

    Scenario: GitHub refusing to start the Deploy workflow is said, with why
      Given GitHub refuses to start the Deploy workflow
      When the script is run with no branch
      Then the deploy script says the reason GitHub gave

    Scenario: A run GitHub refused to start is not followed
      Given GitHub refuses to start the Deploy workflow
      When the script is run with no branch
      Then the Deploy workflow's run is not followed

  Rule: The script ends the way the run did

    The server's script refuses a commit that does not come after the one
    running, and puts the old build back when it fails before the migration;
    the build in the workflow can fail before that. Either way the
    administrator needs to know, so the script's own exit follows the run and
    does not say all is well because the run was started.

    A run that could not be followed to its end is a failure too, since it is
    not known to have worked, but it is not said to have failed: it may still
    be deploying, and an administrator told it failed might start putting the
    old build back under it. The script ends by saying where it can be
    watched, so that how it ends can be seen there.

    Scenario: A run that worked is a success
      Given the Deploy workflow's run ends with success
      When the script is run with no branch
      Then the deploy script exits with success

    Scenario: A run that failed is a failure
      Given the Deploy workflow's run ends with failure
      When the script is run with no branch
      Then the deploy script exits with failure

    Scenario: A run that failed is said as failed, with where to read why
      Given the Deploy workflow's run ends with failure
      When the script is run with no branch
      Then the deploy script says "failed"
      And the deploy script says the address of the run

    Scenario: A run that could not be followed to its end is a failure
      Given the Deploy workflow's run cannot be followed to its end
      When the script is run with no branch
      Then the deploy script exits with failure

    Scenario: A run that could not be followed to its end is not said as failed
      Given the Deploy workflow's run cannot be followed to its end
      When the script is run with no branch
      Then the deploy script does not say "failed"

    Scenario: A run that could not be followed to its end ends with where to watch it
      Given the Deploy workflow's run cannot be followed to its end
      When the script is run with no branch
      Then the deploy script ends by saying the address of the run

  Rule: The database can be left alone

    A deploy ordinarily copies the data before it changes anything and then
    migrates the database, which is why it is slow to start and cannot be
    undone once the migration has run. `--skip-database-update` has the server do
    neither: it puts up the new build and restarts, and nothing is asked of
    the database. It is for a change that has no migration, or for a server
    whose database is being worked on and cannot be reached.

    The flag does not change which commit is deployed. It is given to the
    workflow beside the commit, which says it to the server, and the server's
    own script does the leaving alone.

    Scenario: A deploy leaves the database alone when asked
      When the script is run with no branch and the flag "--skip-database-update"
      Then the Deploy workflow is told to leave the database alone

    Scenario: The commit is the same with the flag
      When the script is run with no branch and the flag "--skip-database-update"
      Then the Deploy workflow is started for the commit "1111111111111111111111111111111111111111"

    Scenario: A deploy does not leave the database alone unless asked
      When the script is run with no branch
      Then the Deploy workflow is not told to leave the database alone

    Scenario: The flag can come after a branch
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      And the commit "3333333333333333333333333333333333333333" is on GitHub
      When the script is run with the branch "trial" and the flag "--skip-database-update"
      Then the Deploy workflow is started for the commit "3333333333333333333333333333333333333333"
      And the Deploy workflow is told to leave the database alone

    Scenario: The flag can come before a branch
      Given the branch "trial" is the commit "3333333333333333333333333333333333333333"
      And the commit "3333333333333333333333333333333333333333" is on GitHub
      When the script is run with the flag "--skip-database-update" and the branch "trial"
      Then the Deploy workflow is started for the commit "3333333333333333333333333333333333333333"
      And the Deploy workflow is told to leave the database alone

    Scenario: A flag the script does not know is refused
      When the script is run with no branch and the flag "--skip-database-updat"
      Then the deploy script exits with failure
      And the deploy script says "Usage"

    Scenario: How it is run names the flag
      When the script is run with no branch and the flag "--skip-database-updat"
      Then the deploy script says "Add --skip-database-update to any of them"

    Scenario: A refused flag is not deployed
      When the script is run with no branch and the flag "--skip-database-updat"
      Then the Deploy workflow is not started
