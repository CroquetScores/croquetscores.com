@postgres
Feature: The files the site's pages are made of are served, and kept as long as they may be

  A page names the files it is dressed in, its stylesheet and its scripts, by
  names that carry a hash of what the file holds. A name with the current hash
  can never come to mean a different file, so whatever asked may keep it for as
  long as it likes. A name carrying a hash from a deploy ago still serves the
  file, so that a page held in a browser's cache is not left unstyled, but is
  not promised to stay put, and is kept for a minute. A name that is no file's
  is a page that is not there.

  The admin's files are built apart from the site's, and have names of their
  own which change with each build. They are served in the same way, and
  asked for by whatever the admin's page names, never by a name written here.
  The page itself is for a reader who is signed in.

  No browser is needed: these scenarios send plain requests.

  Rule: A file a page names is served

    Scenario: The stylesheet is served as a stylesheet
      When the site's stylesheet is asked for
      Then the file is served as a stylesheet

    Scenario: The stylesheet has something in it
      When the site's stylesheet is asked for
      Then the file is not empty

    Scenario: The admin's script is served as a script
      Given the reader holds a session as "organiser@example.com"
      When the admin's script is asked for
      Then the file is served as a script

    Scenario: The admin's script has something in it
      Given the reader holds a session as "organiser@example.com"
      When the admin's script is asked for
      Then the file is not empty

    Scenario: The admin's stylesheet is served as a stylesheet
      Given the reader holds a session as "organiser@example.com"
      When the admin's stylesheet is asked for
      Then the file is served as a stylesheet

  Rule: A file named with the current hash is kept as long as anyone likes

    Scenario: The site's file is kept for a year
      When the site's stylesheet is asked for
      Then the file is kept for a year and never changes

    Scenario: The admin's file is checked again each time it is used
      Given the reader holds a session as "organiser@example.com"
      When the admin's script is asked for
      Then the file is checked again each time it is used

  Rule: A file named with another hash is served, and is not promised to stay

    Scenario: A name with a hash from a deploy ago is served
      When the site's stylesheet is asked for by a name with another hash
      Then the file is served as a stylesheet

    Scenario: A name with a hash from a deploy ago is kept for a minute
      When the site's stylesheet is asked for by a name with another hash
      Then the file is kept for a minute

    Scenario: A name with no hash is served
      When the site's stylesheet is asked for by a name with no hash
      Then the file is served as a stylesheet

    Scenario: A name with no hash is kept for a minute
      When the site's stylesheet is asked for by a name with no hash
      Then the file is kept for a minute

  Rule: A name that is no file's is a page that is not there

    Scenario: A file the site does not have is not there
      When "/assets/nothing-here.css" is asked for
      Then the answer is that there is nothing there

    Scenario: A file the admin does not have is the admin's own page
      Given the reader holds a session as "organiser@example.com"
      When "/admin/assets/nothing-here.js" is asked for
      Then the answer is the admin's page

    Scenario: A file the admin does not have is not shown to a reader who is not signed in
      When "/admin/assets/nothing-here.js" is asked for
      Then the reader is sent to sign in

    Scenario: A file outside the site's own is not served by climbing out
      When "/assets/..%2f..%2fpackage.json" is asked for
      Then the answer is that there is nothing there
