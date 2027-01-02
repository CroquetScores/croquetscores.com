Feature: Every read model is made again from every event kept

  A read model is what the site answers from, and it is made from the events:
  each is kept up to date as events are appended, and can be made again from
  all of them. Making them all again is what the script that rebuilds them
  does (`cli/rebuild_read_models.feature`), when a read model has changed what
  it keeps, or has been found to hold something the events do not say.

  Each read model is emptied, and then handed every stream there is, whole and
  one at a time, in the order of the streams' names, which says nothing of
  when a stream was begun. So each read model has to be made right whichever
  stream it is handed first, which each read model's own feature holds. Within
  a stream, the tournaments are made before what is in a tournament, since
  what is in it is kept with the tournament's sport and country as the
  tournaments hold them. It is every read model the site has, and each read
  model added later is added to it, since one left out would be left as it
  was, and nothing would say so.

  A stream is read with what is personal in an account's events opened, as
  the site reads it, so that a read model holds a name and not what it is
  kept encrypted as. Its events are handed over in the order they were kept,
  however the database holds them.

  A competition's standings, a block's and a Swiss's, are worked out of what
  two of the read models keep, and are made again with them: once, when every
  stream has been handed over, and not after each
  (`read_models/competition_standings.feature`). What was kept of them before goes, so a
  line is as the events say and not as it was.

  It is one transaction. A rebuild that fails part way leaves every read model
  as it was, so nothing the site would answer from is half made, and a rebuild
  that is running is not seen half done.

  A rebuild is well over a million writes, and what each costs is mostly the
  asking, so its writes are kept back and sent together
  (`batching_connection.feature`). What a read model writes of each event goes
  through the unit of work, which keeps a write back while the read models are
  made again and sends it at once while the site projects the events it
  appends. What a read model reads part way through finds what was written
  before it, since a read sends what was kept back first. Each read model's
  own feature makes it again as this does, with its writes kept back, so what
  it holds afterwards is held to that feature's scenarios.

  It says how many streams there are, and how many events they hold, before
  any read model is touched, so that the script can say how far it has got,
  and it answers how many events it read. Streams are read a hundred at a
  time, so that the whole of the event store is never held at once, and as
  each hundred has been handed over it says how many streams and how many
  events are done. It says so a hundred at a time and not after every stream,
  since that is how the work is done, and in events as well as streams, since
  a stream can hold one event or hundreds, and how long is left goes by the
  events.

  The tables are emptied and filled in the one transaction, so Postgres has
  been told nothing of how big they are, and plans for tables that are almost
  empty: a few thousand streams in, it would be scanning every row to find a
  few. So it is told what has been written every 500 streams, which one of
  these scenarios makes fewer to see it done.

  These scenarios run against Postgres, on a database of the scenario's own,
  with events kept as the site keeps them and never projected, so that what
  the read models hold afterwards is what the rebuild made of them.

  Rule: Every read model is made again from the events kept

    Scenario Outline: <read model> is made again
      Given an account whose events are kept
      And the account's email address is confirmed with the name "Sam Someone"
      And the account links a Google account
      And the account makes an API key
      And the account is given the role "administrator"
      And a tournament whose events are kept
      And a player of the world rankings called "Sam Someone"
      And the player "Sam Someone" is added to the tournament
      And a competition with a player entered
      And a manager note on the tournament
      And a commentary on the tournament
      When every read model is made again
      Then <read model> holds what the events say

      Examples:
        | read model                  |
        | accounts by email address   |
        | account names               |
        | accounts by Google account  |
        | accounts by API key         |
        | accounts by role            |
        | confirmed accounts          |
        | tournaments                 |
        | tournaments by address      |
        | tournaments by account      |
        | search by website           |
        | people by website           |
        | tournament contents         |
        | competition games           |
        | manager notes by tournament |
        | commentaries by tournament  |

    Scenario: What is in a tournament is kept with the tournament as it was made again
      Given a tournament whose events are kept
      And a player of the world rankings called "Sam Someone"
      And the player "Sam Someone" is added to the tournament
      When every read model is made again
      Then the player "Sam Someone" has the world rankings' id

    Scenario: What is personal in an account's events is read as it was written
      Given an account whose events are kept
      And the account's email address is confirmed with the name "Sam Someone"
      When every read model is made again
      Then the account is named "Sam Someone"

    Scenario: A stream's events are handed over in the order they were kept
      Given a tournament whose events are kept
      And the tournament is archived, with its event held before the event that created it
      When every read model is made again
      Then the tournament is archived

    Scenario: A tournament no event says there is is gone afterwards
      Given a tournament in the tournaments read model that no event says there is
      When every read model is made again
      Then that tournament is not in tournaments

  Rule: A competition's standings are made again from the events

    Scenario: A block's standings are made from the events
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      When every read model is made again
      Then the player's line of the standings says they have played nothing

    Scenario: A line of the standings is as the events say and not as it was
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And standings of the competition that no event says
      When every read model is made again
      Then the player's line of the standings says they have played nothing

    Scenario: Whether a block's players are level is as the events say and not as it was
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And standings of the competition that no event says
      When every read model is made again
      Then the competition is said to have nobody level

    Scenario: A line of the standings whose player the events do not make goes
      Given the standings of a player no event says was entered
      When every read model is made again
      Then that player has no line of the standings

    Scenario: A competition no event says is a block or a Swiss has no standings kept
      Given a competition with a player entered
      And standings of the competition that no event says
      When every read model is made again
      Then the competition is not said to have its standings kept

  Rule: It says how far it has got

    Scenario: The streams are counted
      Given a tournament whose events are kept
      And an account whose events are kept
      When every read model is made again
      Then the rebuild was told there are 2 streams

    Scenario: The events are counted
      Given a tournament whose events are kept
      And the tournament is archived
      And an account whose events are kept
      When every read model is made again
      Then the rebuild was told there are 3 events

    Scenario: The streams are counted before any read model is emptied
      Given a tournament in the tournaments read model that no event says there is
      When every read model is made again
      Then that tournament was still in tournaments when the streams were counted

    Scenario: Fewer than a hundred streams are said to be done once
      Given a tournament whose events are kept
      And an account whose events are kept
      And another tournament whose events are kept
      When every read model is made again
      Then the rebuild was told how far it had got 1 time

    Scenario: The streams done are said
      Given a tournament whose events are kept
      And an account whose events are kept
      And another tournament whose events are kept
      When every read model is made again
      Then the rebuild was last told 3 streams were done

    Scenario: The events done are said
      Given a tournament whose events are kept
      And the tournament is archived
      And an account whose events are kept
      When every read model is made again
      Then the rebuild was last told 3 events were done

    Scenario: It answers how many events it read
      Given a tournament whose events are kept
      And the tournament is archived
      And an account whose events are kept
      When every read model is made again
      Then the rebuild read 3 events

  Rule: Streams are read a hundred at a time

    Scenario: How far it has got is said as each hundred is done
      Given 250 tournaments whose events are kept
      When every read model is made again
      Then the rebuild was told how far it had got 3 times

    Scenario: The first hundred are said to be done together
      Given 250 tournaments whose events are kept
      When every read model is made again
      Then the rebuild was first told 100 streams were done

    Scenario: The second hundred are said to be done together
      Given 250 tournaments whose events are kept
      When every read model is made again
      Then the rebuild was next told 200 streams were done

    Scenario: Every stream is done when there are more than a hundred
      Given 150 tournaments whose events are kept
      When every read model is made again
      Then the rebuild was last told 150 streams were done

    Scenario: Every stream is made again when there are more than a hundred
      Given 150 tournaments whose events are kept
      When every read model is made again
      Then there are 150 tournaments in tournaments

  Rule: Postgres is told what has been written as the rebuild goes

    The streams come in the order of their names, so each kind comes as one
    run: the accounts, then the competitions, and the tournaments last. A table
    fills only while its kind of stream is being handed over, and is planned for
    as it was when Postgres was last told of it. Told only every 5,000 streams,
    the tournaments could all be made between two tellings, with every one of
    them found by reading every tournament, and every row a tournament had been
    before it was changed: a rebuild of 3,000 tournaments was timed at 8.7
    minutes, and at 4.9 when Postgres was told every 500. Telling it takes a
    little under half a second each time on a database of that size, which is
    why it is not told after every stream.

    Postgres is told before the rebuild says how far it has got, so that the
    time telling it took is counted in the streams it was told of, and not in
    the hundred after.

    Scenario: The tables are analysed once enough streams are done
      Given 150 tournaments whose events are kept
      And the rebuild is to tell Postgres what has been written every 100 streams
      When every read model is made again
      Then Postgres had been told of 100 tournaments when 100 streams were said to be done

    Scenario: The tables are analysed every 500 streams unless the rebuild is told otherwise
      Given 600 tournaments whose events are kept
      When every read model is made again
      Then Postgres had been told of 500 tournaments when 500 streams were said to be done

    Scenario: The tables are not analysed before 500 streams are done
      Given 600 tournaments whose events are kept
      When every read model is made again
      Then Postgres had been told of no tournaments when 400 streams were said to be done

  Rule: The read models' writes are sent together

    A rebuild of 3,000 tournaments on a test machine, about 360,000 events,
    took between four and five minutes with every write sent on its own, and a
    little over two with the writes kept back and sent together. The
    competitions' streams are most of what a rebuild writes, and no read model
    reads anything while one is handed over, so what one writes is sent as one
    message.

    What is in a tournament reads the tournament's sport and country, and the
    world rankings' players its players may be, since a player's world ranking
    id is looked for by them. It reads them once for the stream it is handed,
    and not once for each player, since a read sends what was kept back first,
    and reading for each player sent its players' writes a few at a time.

    Scenario: The games of a block are written in one message
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And another player entered in the block
      And a game of the block between the two players
      And another game of the block between the two players
      And the messages the writes are sent in are noted
      When every read model is made again
      Then the block's games were written in 1 message

    Scenario: The players of a tournament are written in one message
      Given a tournament whose events are kept
      And the player "Sam Someone" is added to the tournament
      And the player "Alex Another" is added to the tournament
      And the messages the writes are sent in are noted
      When every read model is made again
      Then the tournament's players were written in 1 message

  Rule: What a stream changes is written once, and not once for each of its events

    Every event of a competition moves when the competition, its tournament
    and the game it is about last changed, and each was written for every
    event, so that a block of 28 games wrote itself 28 times over, and its
    tournament as often where the tournament's stream had been handed over
    first. Each is the latest of the moments written to it, so the latest of
    them written once leaves what writing each of them did. So the moments are
    written once for the events handed over together, which in a rebuild is
    the whole stream, and when the site projects is the events it has just
    appended; and a game is added with the latest moment of them about it
    rather than added and then moved. Each read model's own feature holds that
    the moments come out as they did
    (`tournament_read_models_changed_at.feature`).

    A rebuild hands the competitions' streams over before the tournaments',
    since their names come first, so what is written of the tournament for a
    competition's events finds no tournament yet, and these scenarios say
    nothing of it: the tournament hears of its competitions when its own stream
    is handed over.

    Scenario: Each game of a block is written once
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And another player entered in the block
      And a game of the block between the two players
      And another game of the block between the two players
      And the messages the writes are sent in are noted
      When every read model is made again
      Then the block's games were written to 2 times

    Scenario: A block is written to as often however many games it has
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And another player entered in the block
      And a game of the block between the two players
      And the messages the writes are sent in are noted
      And every read model has been made again
      And another game of the block between the two players
      And another game of the block between the two players
      When every read model is made again
      Then the block was written to as often as when it was made before

  Rule: A rebuild that fails leaves every read model as it was

    A write kept back is sent after the read model that made it has gone on,
    so a write the database refuses is found out when what was kept back is
    sent: by the next read, or at the end. It fails the rebuild all the same,
    and says which write it was.

    Scenario: A rebuild that cannot read a stream fails
      Given a stream holding an event of a kind the site does not know
      When every read model is made again
      Then the rebuild fails

    Scenario: A rebuild that fails leaves what was emptied as it was
      Given a tournament in the tournaments read model that no event says there is
      And a stream holding an event of a kind the site does not know
      When every read model is made again
      Then that tournament is in tournaments

    Scenario: A rebuild whose write the database refuses fails
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And the database refuses to keep a player entered in a competition
      When every read model is made again
      Then the rebuild fails

    Scenario: A rebuild whose write the database refuses names the write
      Given a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And the database refuses to keep a player entered in a competition
      When every read model is made again
      Then the rebuild failed naming "insert into competition_entries"

    Scenario: A rebuild whose write the database refuses leaves what was emptied as it was
      Given a tournament in the tournaments read model that no event says there is
      And a tournament whose events are kept
      And a block of the tournament
      And a player entered in the block
      And the database refuses to keep a player entered in a competition
      When every read model is made again
      Then that tournament is in tournaments
