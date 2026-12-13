Feature: The settings the site is started with

  Settings are read once, at startup, and a site whose settings are unusable
  does not start: it says which, and every one at once, rather than being found
  out on the first request that needs one. Most of what is checked is specified
  where the setting is used (the web tier's `trusted_proxy.feature` for the
  proxies it believes); this is what belongs to no one place.

  The administrator is who the site's emails are sent from, and who is told
  when something the site needs cannot be reached
  (the TypeScript site's `databaseUnavailable.feature`) or a backup has run
  (`backup_cli.feature`).
  They are one setting, `ADMINISTRATOR_EMAIL_ADDRESS`, because they are one
  person's address: an email that comes from the administrator and tells the
  administrator something is the site talking to the person who runs it.

  The site always has one. A site with nobody to send from would have a mail
  server refuse every email, and the first anyone would know of it is readers
  waiting for a link that never comes; a site with nobody to tell would be down
  and silent. A development machine has one too, an address that goes nowhere,
  since an email there is written to a file rather than sent.

  Rule: The site has an administrator

    Scenario: A site with an administrator starts
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then they are accepted

    Scenario: A site with none does not start
      Given there is no administrator's email address
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "ADMINISTRATOR_EMAIL_ADDRESS"

    Scenario: A site with a blank one does not start
      Given the administrator's email address is ""
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "ADMINISTRATOR_EMAIL_ADDRESS"

  Rule: A site that does not start says every setting at fault

    Fixing one setting only to be told about the next is a worse morning than
    being told about both.

    Scenario: The first of two settings at fault is named
      Given there is no administrator's email address
      And the site is told to log at the level "chatty"
      When the settings are loaded
      Then the refusal names the setting "ADMINISTRATOR_EMAIL_ADDRESS"

    Scenario: The second of two settings at fault is named
      Given there is no administrator's email address
      And the site is told to log at the level "chatty"
      When the settings are loaded
      Then the refusal names the setting "LOG_LEVEL"

  Rule: The people who hold the site's passwords are named, and may be nobody

    They are the people the page for taking the site over writes to
    (`ask_for_emergency_access.feature`). They are a setting and not written in
    the code, because the code is public and their addresses are not meant to
    be. A development machine names nobody, and the page then says it has
    nobody to ask rather than the site refusing to start.

    A setting that is not an address stops the site starting, as any other
    does, since a mistyped one would be an emergency asked of nobody.

    Scenario: A site with nobody named starts
      Given the administrator's email address is "administrator@example.com"
      And nobody is named as an emergency contact
      When the settings are loaded
      Then they are accepted

    Scenario: A site with nobody named has no emergency contacts
      Given the administrator's email address is "administrator@example.com"
      And nobody is named as an emergency contact
      When the settings are loaded
      Then there are no emergency contacts

    Scenario: A site with two named starts
      Given the administrator's email address is "administrator@example.com"
      And the emergency contacts' email addresses are "first@example.com, second@example.com"
      When the settings are loaded
      Then they are accepted

    Scenario: The first one named is the first emergency contact
      Given the administrator's email address is "administrator@example.com"
      And the emergency contacts' email addresses are "first@example.com, second@example.com"
      When the settings are loaded
      Then the first emergency contact is "first@example.com"

    Scenario: The second one named is the second emergency contact
      Given the administrator's email address is "administrator@example.com"
      And the emergency contacts' email addresses are "first@example.com, second@example.com"
      When the settings are loaded
      Then the second emergency contact is "second@example.com"

    Scenario: Somebody named twice is one emergency contact
      Given the administrator's email address is "administrator@example.com"
      And the emergency contacts' email addresses are "first@example.com, FIRST@example.com"
      When the settings are loaded
      Then there is only one emergency contact

    Scenario: A setting that is not an address does not start
      Given the administrator's email address is "administrator@example.com"
      And the emergency contacts' email addresses are "first@example.com, not an address"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "EMERGENCY_CONTACT_EMAIL_ADDRESSES"

  Rule: The world rankings' lists are read where the site is told, and from the rankings' own site where it is told nothing

    Scenario: A site told nothing reads the Association Croquet list from the rankings' site
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the Association Croquet list is read from "http://rank.worldcroquet.org/cgs/data_dir/names.dat"

    Scenario: A site told where the lists are reads them there
      Given the administrator's email address is "administrator@example.com"
      And the world rankings' lists are at "http://127.0.0.1:9001/ac" and "http://127.0.0.1:9001/gc"
      When the settings are loaded
      Then the Association Croquet list is read from "http://127.0.0.1:9001/ac"
      And the Golf Croquet list is read from "http://127.0.0.1:9001/gc"

    Scenario: A site told a list is somewhere that is not an address does not start
      Given the administrator's email address is "administrator@example.com"
      And the world rankings' lists are at "rank.worldcroquet.org" and "http://127.0.0.1:9001/gc"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "WORLD_RANKING_AC_ADDRESS"

    Scenario: A site told where only one list is does not start
      Given the administrator's email address is "administrator@example.com"
      And only the Association Croquet list is said to be at "http://127.0.0.1:9001/ac"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "WORLD_RANKING_GC_ADDRESS"

    Scenario: A site told how long to wait for a list that is not a whole number of milliseconds does not start
      Given the administrator's email address is "administrator@example.com"
      And the world rankings are waited for "soon"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "WORLD_RANKING_WAIT_MILLISECONDS"

    Scenario: A site told to wait no time at all for a list does not start
      Given the administrator's email address is "administrator@example.com"
      And the world rankings are waited for "0"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "WORLD_RANKING_WAIT_MILLISECONDS"

    Scenario: A site told how long to wait waits so long
      Given the administrator's email address is "administrator@example.com"
      And the world rankings are waited for "1500"
      When the settings are loaded
      Then the world rankings are waited for 1500 milliseconds

  Rule: The site holds ten database connections unless it is told to hold more

    Scenario: A site not told how many connections to hold holds ten
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the database connections are limited to 10

    Scenario: A site told how many connections to hold holds so many
      Given the administrator's email address is "administrator@example.com"
      And the database connections are limited to "25" in the environment
      When the settings are loaded
      Then the database connections are limited to 25

    Scenario Outline: A site told a number of connections that is not a whole number above nought does not start
      Given the administrator's email address is "administrator@example.com"
      And the database connections are limited to "<limit>" in the environment
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "DATABASE_CONNECTION_LIMIT"

      Examples:
        | limit |
        | many  |
        | 0     |
        | -3    |
        | 2.5   |

  Rule: The site logs warnings and what is worse unless it is told to log more

    The log is read by an administrator for what went wrong (the TypeScript
    site's `logs.feature`), and a line for every request the site is asked
    for buried it. A site is told to log more by `LOG_LEVEL`, which is how the
    specs that read what the site says of a request have it say so.

    Scenario: A site told nothing logs warnings and what is worse
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the site logs at the level "warn"

    Scenario: A site told to log information logs it
      Given the administrator's email address is "administrator@example.com"
      And the site is told to log at the level "info"
      When the settings are loaded
      Then the site logs at the level "info"

    Scenario: A site told a level in capitals logs at that level
      Given the administrator's email address is "administrator@example.com"
      And the site is told to log at the level "DEBUG"
      When the settings are loaded
      Then the site logs at the level "debug"

    Scenario: A site told a level there is none of does not start
      Given the administrator's email address is "administrator@example.com"
      And the site is told to log at the level "chatty"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "LOG_LEVEL"

  Rule: The site listens on port 3000 unless it is told another

    The TypeScript site reads `PORT` too, and says nothing of it in a feature;
    the Rust site says it here, since it is the setting the specs of the website
    alone start it on a free port with. A port is written in digits and nothing
    else, as every whole number the Rust site is told is, where the TypeScript
    site would also take one such as "8080.0" or "3e3".

    Scenario: A site not told a port listens on 3000
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the site listens on port 3000

    Scenario: A site told a blank port listens on 3000
      Given the administrator's email address is "administrator@example.com"
      And the site is told to listen on port ""
      When the settings are loaded
      Then the site listens on port 3000

    Scenario: A site told a port listens on it
      Given the administrator's email address is "administrator@example.com"
      And the site is told to listen on port "8080"
      When the settings are loaded
      Then the site listens on port 8080

    Scenario Outline: A site told a port there is none of does not start
      Given the administrator's email address is "administrator@example.com"
      And the site is told to listen on port "<port>"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "PORT"

      Examples:
        | port   |
        | eighty |
        | 0      |
        | 65536  |
        | 80.5   |

  Rule: The switch for database access is kept where the site is told

    The switch is kept outside the database (`file_database_access.feature`),
    in `.database-access` unless the site is told another file, as the
    TypeScript site keeps it, so that either site's script turns either site's
    access off. A file named from where it is, rather than from the root, is
    found from the root of the site's folder, which is the site's to do.

    Scenario: A site not told where the switch is keeps it in .database-access
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the switch for database access is kept in ".database-access"

    Scenario: A site told where the switch is keeps it there
      Given the administrator's email address is "administrator@example.com"
      And the switch for database access is said to be kept in "/var/croquet/.database-access"
      When the settings are loaded
      Then the switch for database access is kept in "/var/croquet/.database-access"

  Rule: The test control is only for a database the specs made

    The test control lets whoever holds its token do to the site what no
    reader may. A token left in the settings of a real site would be a way
    into it that nobody was watching for, so it is refused there rather than
    ignored. A database the specs made is told by its name alone.

    Scenario: A site told the test control's token, over a database the specs made, starts
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      When the settings are loaded
      Then they are accepted

    Scenario: A site told the test control's token, over any other database, does not start
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs did not make
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_CONTROL_TOKEN"

    Scenario: A database whose name only has the specs' mark within it is not one the specs made
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database whose name only has the specs' mark within it
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_CONTROL_TOKEN"

    Scenario: An address that names a database of the specs and connects to another does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for an address that names a database of the specs and connects to another
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_CONTROL_TOKEN"

  Rule: Where Google answers can be set only for a site that has the test control

    Scenario: A site told where Google is, with the test control, answers there
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And Google is said to answer at "http://127.0.0.1:9002"
      When the settings are loaded
      Then Google's keys are read from "http://127.0.0.1:9002/keys"

    Scenario: A site told where Google is, without the test control, answers where Google does
      Given the administrator's email address is "administrator@example.com"
      And Google is said to answer at "http://127.0.0.1:9002"
      When the settings are loaded
      Then Google's keys are read from "https://www.googleapis.com/oauth2/v3/certs"

    Scenario: A slash at the end of where Google is said to answer is not doubled
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And Google is said to answer at "http://127.0.0.1:9002/"
      When the settings are loaded
      Then Google's keys are read from "http://127.0.0.1:9002/keys"

    Scenario: A site told where Google is by nothing but slashes does not start
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And Google is said to answer at "//"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_GOOGLE_ADDRESS"

  Rule: The version a site reports can be set only for a site that has the test control

    A version that is not a number would be passed on as one that is not, and a
    scenario about versions would then behave oddly with nothing to say why. So
    it stops the site starting, as every other setting that is not understood does.

    Scenario: A site told its version, with the test control, reports it
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the site is said to be at version "3"
      When the settings are loaded
      Then the site reports version 3

    Scenario: A site told it has no version, with the test control, reports none
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the site is said to be at version "none"
      When the settings are loaded
      Then the site reports that it has no version

    Scenario: A site told its version is not a whole number does not start
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the site is said to be at version "v2"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_SITE_VERSION"

    Scenario: A site told its version is a fraction does not start
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the site is said to be at version "1.5"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_SITE_VERSION"

    Scenario Outline: A site told its version is written as anything but digits does not start
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the site is said to be at version "<written>"
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_SITE_VERSION"

      Examples:
        | written |
        | 0x10    |
        | 1e2     |
        | 1.0     |
        | -3      |

  Rule: The folder the help is searched in can be set only for a site that has the test control

    A scenario about searching the help needs pages of its own to be found, which
    the help as it is written cannot give it. Told to a site with no test control
    it would let whoever can set the site's settings choose what the help seems
    to say, so it is ignored there, and the help the build wrote is searched.

    Scenario: A site told where to search the help, with the test control, searches there
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And a folder the specs made
      And the help is said to be searched in that folder
      When the settings are loaded
      Then the help is searched in that folder

    Scenario: A site told where to search the help, with no test control, searches the help as written
      Given the administrator's email address is "administrator@example.com"
      And the help is said to be searched in a folder that is not there
      When the settings are loaded
      Then the help is searched where the build wrote it

    Scenario: A folder to search the help in that is not there does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the help is said to be searched in a folder that is not there
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_HELP_SEARCH_DIRECTORY"

  Rule: The folder the help is read from can be set only for a site that has the test control

    A scenario about a page of the help that is not written needs a folder of
    its own to read it from. Told to a site with no test control it would let
    whoever can set the site's settings choose what the help says, so it is
    ignored there, and the help the build wrote is read.

    Scenario: A site told where to read the help, with the test control, reads there
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And a folder the specs made
      And the help is said to be read from that folder
      When the settings are loaded
      Then the help is read from that folder

    Scenario: A site told where to read the help, with no test control, reads the help as written
      Given the administrator's email address is "administrator@example.com"
      And the help is said to be read from a folder that is not there
      When the settings are loaded
      Then the help is read where the build wrote it

    Scenario: A folder to read the help from that is not there does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And the help is said to be read from a folder that is not there
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_HELP_DIRECTORY"

  Rule: The folder the emails are written in can be set only for a site that has the test control

    A scenario about an email the site sends to its administrator directly,
    which is in no queue and no page, needs to read what was sent. Told to a
    site with no test control it would let whoever can set the site's settings
    choose where its emails are written, so it is ignored there, and they are
    written where the site writes them.

    Scenario: A site told where to write its emails, with the test control, writes them there
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And a folder the specs made
      And emails are said to be written in that folder
      When the settings are loaded
      Then emails are written in that folder

    Scenario: A folder to write emails in that is not there yet is made when the first is sent
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And emails are said to be written in a folder that is not there
      When the settings are loaded
      Then emails are written in that folder

    Scenario: A place to write emails that is a file and not a folder does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And emails are said to be written in a file
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_EMAIL_FOLDER"

    Scenario: A site told where to write its emails, with no test control, writes them where it does
      Given the administrator's email address is "administrator@example.com"
      And emails are said to be written in a file
      When the settings are loaded
      Then emails are written where the site writes them

  Rule: The day's allowance of a caller with no key can be set only for a site that has the test control

    The minute's allowance stops a caller long before a day's, so a site run as
    it is run cannot show the day's being used up. A scenario that means to see
    it held to tells the site a smaller one. Told to a site with no test control
    it would let whoever can set the site's settings loosen a limit, so it is
    ignored there, and the usual allowance is held to. A number that is not one
    above none would be passed on as one, so it stops the site starting.

    Scenario: A site told a day's allowance, with the test control, holds callers to it
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And a caller with no key is said to be allowed "3" requests a day
      When the settings are loaded
      Then a caller with no key is allowed 3 requests a day

    Scenario: A site told a day's allowance, with no test control, holds callers to the usual
      Given the administrator's email address is "administrator@example.com"
      And a caller with no key is said to be allowed "3" requests a day
      When the settings are loaded
      Then a caller with no key is allowed the usual requests a day

    Scenario Outline: A day's allowance that is not a whole number above none does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the test control is on for a database the specs made
      And a caller with no key is said to be allowed "<written>" requests a day
      When the settings are loaded
      Then they are refused
      And the refusal names the setting "TEST_API_REQUESTS_A_DAY_WITH_NO_KEY"

      Examples:
        | written |
        | 0       |
        | -3      |
        | 2.5     |
        | many    |

  Rule: The old site's salt for its passwords is read where it is set, and there is none where it is not

    The old site added one salt to every password before hashing it, and a
    password brought over from it cannot be checked without it. It is a secret
    like the site's keys, and the site runs without it: an account brought over
    then matches no password, and none can be brought over, which is what a
    site that never imported anything wants anyway. A blank setting is what
    .env holds for a key nobody has filled in, so it means none.

    Scenario: A site told the old site's salt has it
      Given the administrator's email address is "administrator@example.com"
      And the old site's salt for its passwords is "the old site's site-wide salt"
      When the settings are loaded
      Then the old site's salt for its passwords is "the old site's site-wide salt"

    Scenario: A site told nothing of the old site's salt has none
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the site has no salt of the old site's

    Scenario: A site told a salt of nothing but spaces has none
      Given the administrator's email address is "administrator@example.com"
      And the old site's salt for its passwords is "   "
      When the settings are loaded
      Then the site has no salt of the old site's

    Scenario: A salt told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the old site's salt for its passwords is "  the old site's site-wide salt  "
      When the settings are loaded
      Then the old site's salt for its passwords is "the old site's site-wide salt"

  Rule: Google's credentials are read where both are set, and there are none where either is not

    The site's name to Google and its secret are used together or not at all:
    a name with no secret cannot exchange the code a reader comes back with,
    and a secret with no name has nobody to be. A site without them offers no
    way in by Google (the TypeScript site's `google.feature`), so having
    neither is a site that works, and is what development has.

    Scenario: A site told both has Google's credentials
      Given the administrator's email address is "administrator@example.com"
      And the site's name to Google is "the-sites-client"
      And the site's secret with Google is "the site's client secret"
      When the settings are loaded
      Then the site's name to Google is read as "the-sites-client"

    Scenario: The secret is read with the name
      Given the administrator's email address is "administrator@example.com"
      And the site's name to Google is "the-sites-client"
      And the site's secret with Google is "the site's client secret"
      When the settings are loaded
      Then the site's secret with Google is read as "the site's client secret"

    Scenario: A site told nothing of Google has no credentials
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the site has no credentials for Google

    Scenario: A site told only its name to Google has no credentials
      Given the administrator's email address is "administrator@example.com"
      And the site's name to Google is "the-sites-client"
      When the settings are loaded
      Then the site has no credentials for Google

    Scenario: A site told only its secret with Google has no credentials
      Given the administrator's email address is "administrator@example.com"
      And the site's secret with Google is "the site's client secret"
      When the settings are loaded
      Then the site has no credentials for Google

    Scenario: A name of nothing but spaces is none
      Given the administrator's email address is "administrator@example.com"
      And the site's name to Google is "   "
      And the site's secret with Google is "the site's client secret"
      When the settings are loaded
      Then the site has no credentials for Google

    Scenario: A name told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the site's name to Google is "  the-sites-client  "
      And the site's secret with Google is "the site's client secret"
      When the settings are loaded
      Then the site's name to Google is read as "the-sites-client"

  Rule: The mail server is read where all four of its settings are set, and there is none where none is

    The mail server's name, its port, and the user name and password the site
    signs in with are used together (smtp_email_sender.feature). A site with
    none of them writes its emails to files, which is what development has. A
    site with some of them and not the rest does not start: it would quietly
    write its emails to files on a machine meant to send them, and nobody would
    be told. The password is read as it is written, spaces and all, since a
    password may end in a space; the rest are read without the spaces round
    them.

    Scenario: A site told all four has a mail server
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the mail server is read as "smtp-relay.example.com"

    Scenario: The port is read with the mail server
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the mail server's port is read as 587

    Scenario: The user name is read with the mail server
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the site signs in to the mail server as "site-user"

    Scenario: The password is read as it is written
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password " the password "
      When the settings are loaded
      Then the site signs in to the mail server with the password " the password "

    Scenario: The mail server told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "  smtp-relay.example.com  "
      And the mail server's port is "587"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the mail server is read as "smtp-relay.example.com"

    Scenario: The user name told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      And the site signs in to the mail server as "  site-user  "
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the site signs in to the mail server as "site-user"

    Scenario: A site told nothing of a mail server has none
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then the site has no mail server

    Scenario: A site told of a mail server in nothing but spaces has none
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "   "
      And the mail server's port is "   "
      And the site signs in to the mail server as "   "
      And the site signs in to the mail server with the password "   "
      When the settings are loaded
      Then the site has no mail server

    Scenario: A site told only some of the mail server's settings does not start
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      When the settings are loaded
      Then the refusal names the setting "SMTP_USER_NAME"

    Scenario: The refusal names every one of the mail server's settings that is missing
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "587"
      When the settings are loaded
      Then the refusal names the setting "SMTP_PASSWORD"

    Scenario Outline: A port that is not a whole number from 1 to 65535 does not start the site
      Given the administrator's email address is "administrator@example.com"
      And the mail server is "smtp-relay.example.com"
      And the mail server's port is "<port>"
      And the site signs in to the mail server as "site-user"
      And the site signs in to the mail server with the password "the password"
      When the settings are loaded
      Then the refusal names the setting "SMTP_PORT"

      Examples:
        | port  |
        | 0     |
        | 65536 |
        | 2.5   |
        | -587  |
        | many  |

  Rule: The website's database for the backup is read where it is set, and there is none where it is not

    The backup reads the website's database by an address of its own, which may
    be a user that can only read (backup_cli.feature). The site itself does not
    use it, so it is not needed to start, and the backup says so when it is
    missing.

    Scenario: A site told the website's database for the backup has it
      Given the administrator's email address is "administrator@example.com"
      And the website's database for the backup is "postgres://reader@localhost/croquet_scores"
      When the settings are loaded
      Then the website's database for the backup is read as "postgres://reader@localhost/croquet_scores"

    Scenario: A site told nothing of the website's database for the backup has none
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then there is no website's database for the backup

    Scenario: An address of nothing but spaces is none
      Given the administrator's email address is "administrator@example.com"
      And the website's database for the backup is "   "
      When the settings are loaded
      Then there is no website's database for the backup

    Scenario: An address told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the website's database for the backup is "  postgres://reader@localhost/croquet_scores  "
      When the settings are loaded
      Then the website's database for the backup is read as "postgres://reader@localhost/croquet_scores"

  Rule: The folder the backups are kept in is read where it is set, and there is none where it is not

    Scenario: A site told the folder for the backups has it
      Given the administrator's email address is "administrator@example.com"
      And the folder the backups are kept in is "/backups/croquet-scores"
      When the settings are loaded
      Then the folder the backups are kept in is read as "/backups/croquet-scores"

    Scenario: A site told nothing of a folder for the backups has none
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then there is no folder for the backups

    Scenario: A folder of nothing but spaces is none
      Given the administrator's email address is "administrator@example.com"
      And the folder the backups are kept in is "   "
      When the settings are loaded
      Then there is no folder for the backups

    Scenario: A folder told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And the folder the backups are kept in is "  /backups/croquet-scores  "
      When the settings are loaded
      Then the folder the backups are kept in is read as "/backups/croquet-scores"

  Rule: Where pg_dump is is read where it is set, and it is the computer's own where it is not

    Scenario: A site told where pg_dump is has it there
      Given the administrator's email address is "administrator@example.com"
      And pg_dump is at "/usr/lib/postgresql/18/bin/pg_dump"
      When the settings are loaded
      Then pg_dump is read as at "/usr/lib/postgresql/18/bin/pg_dump"

    Scenario: A site told nothing of pg_dump uses the computer's own
      Given the administrator's email address is "administrator@example.com"
      When the settings are loaded
      Then pg_dump is the computer's own

    Scenario: A place of nothing but spaces is the computer's own
      Given the administrator's email address is "administrator@example.com"
      And pg_dump is at "   "
      When the settings are loaded
      Then pg_dump is the computer's own

    Scenario: A place told with spaces round it is read without them
      Given the administrator's email address is "administrator@example.com"
      And pg_dump is at "  /usr/lib/postgresql/18/bin/pg_dump  "
      When the settings are loaded
      Then pg_dump is read as at "/usr/lib/postgresql/18/bin/pg_dump"
