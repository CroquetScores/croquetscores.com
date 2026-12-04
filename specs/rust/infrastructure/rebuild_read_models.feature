Feature: Every read model is made again from every event kept

  A read model is what the site answers from, and it is made from the events:
  each is kept up to date as events are appended, and can be made again from
  all of them. Making them all again is what the script that rebuilds them
  does (`rebuild_read_models_cli.feature`), when a read model has changed what
  it keeps, or has been found to hold something the events do not say.

  Each read model is emptied, and then handed every stream there is, whole and
  one at a time, in the order of the streams' names, which says nothing of
  when a stream was begun. So each read model has to be made right whichever
  stream it is handed first, which each read model's own feature holds. It is
  every read model the Rust site has, and each read model ported later is
  added to it as it is ported, since one left out would be left as it was, and
  nothing would say so.

  It is one transaction. A rebuild that fails part way leaves every read model
  as it was, so nothing the site would answer from is half made, and a rebuild
  that is running is not seen half done.

  It says how many streams there are before any read model is touched, and
  each stream as it is done, so that the script can say how far it has got,
  and it answers how many events it read.

  These scenarios run against Postgres, on a database of the scenario's own,
  with events kept as they would be by the site and never projected, so that
  what the read models hold afterwards is what the rebuild made of them.

  Rule: Every read model is made again from the events kept

    Scenario Outline: A tournament whose events were never projected is in <read model> afterwards
      Given a tournament whose events are kept
      When every read model is made again
      Then the tournament is in <read model>

      Examples:
        | read model             |
        | tournaments            |
        | tournaments by address |
        | tournaments by account |
        | search by website      |

    Scenario: An account whose events were never projected is in accounts by email address afterwards
      Given an account whose events are kept
      When every read model is made again
      Then the account is in accounts by email address

    Scenario: A tournament no event says there is is gone afterwards
      Given a tournament in the tournaments read model that no event says there is
      When every read model is made again
      Then that tournament is not in tournaments

  Rule: It says how far it has got

    Scenario: The streams are counted
      Given a tournament whose events are kept
      And an account whose events are kept
      When every read model is made again
      Then the rebuild was told there are 2 streams

    Scenario: The streams are counted before any read model is emptied
      Given a tournament in the tournaments read model that no event says there is
      When every read model is made again
      Then that tournament was still in tournaments when the streams were counted

    Scenario: Each stream is said to be done as it is done
      Given a tournament whose events are kept
      And an account whose events are kept
      And another tournament whose events are kept
      When every read model is made again
      Then the rebuild was told 3 streams were done, one after another

    Scenario: It answers how many events it read
      Given a tournament whose events are kept
      And the tournament is archived
      And an account whose events are kept
      When every read model is made again
      Then the rebuild read 3 events

  Rule: A rebuild that fails leaves every read model as it was

    Scenario: A rebuild that cannot read a stream fails
      Given a stream holding an event of a kind the site does not know
      When every read model is made again
      Then the rebuild fails

    Scenario: A rebuild that fails leaves what was emptied as it was
      Given a tournament in the tournaments read model that no event says there is
      And a stream holding an event of a kind the site does not know
      When every read model is made again
      Then that tournament is in tournaments
