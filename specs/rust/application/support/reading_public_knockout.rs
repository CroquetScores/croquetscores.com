// The steps of reading a knockout's page, over the world of the application's features about
// accounts and tournaments: askings sent through the mediator the application's tournaments are
// stood up in, by the tournament's address and the knockout's slug, with nobody signed in, and
// what they answered: its rounds, matches, sides and games by their places in the draw, and its
// games by their place in the list. What every page says of its tournament is in
// reading_tournament_pages.rs. Included by the steps of reading a tournament's knockout.
use croquetscores_application::operations::tournaments::public_knockout_of_tournament::{
    KnockoutToRead, MatchOfKnockout, PlayerOfKnockout, PublicKnockoutOfTournament, RoundOfKnockout,
    SideOfKnockout,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_knockout(&mut self, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicKnockoutOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn knockout_page(&self) -> &KnockoutToRead {
        self.page_answered_as::<KnockoutToRead>()
    }

    fn round_of_the_knockout(&self, round: &str) -> &RoundOfKnockout {
        self.knockout_page()
            .rounds
            .get(place(round))
            .unwrap_or_else(|| panic!("No {round} round is answered."))
    }

    fn match_of_the_knockout(&self, which: &str, round: &str) -> &MatchOfKnockout {
        self.round_of_the_knockout(round)
            .matches
            .get(place(which))
            .unwrap_or_else(|| panic!("The {round} round has no {which} match answered."))
    }

    fn side_of_the_knockout(&self, side: &str, which: &str, round: &str) -> &SideOfKnockout {
        &self.match_of_the_knockout(which, round).sides[place(side)]
    }

    fn player_of_the_knockout(&self, side: &str, which: &str, round: &str) -> &PlayerOfKnockout {
        match self.side_of_the_knockout(side, which, round) {
            SideOfKnockout::Player(player) => player,
            other => panic!("The side is {other:?}, not a player."),
        }
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the knockout {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_knockout(&address, &slug).await;
}

// The knockout ------------------------------------------------------------------------------------

#[then(expr = "the knockout answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.knockout_page().knockout.name, name);
}

#[then(expr = "the knockout answered has a maximum of {int} hoops")]
fn maximum_of(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.knockout_page().knockout.maximum_hoops, Some(hoops));
}

#[then(expr = "the knockout answered has no maximum number of hoops")]
fn no_maximum(world: &mut Accounts) {
    assert_eq!(world.knockout_page().knockout.maximum_hoops, None);
}

#[then(expr = "the knockout answered has the usual of {int} hoops")]
fn usual(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.knockout_page().usual_maximum_hoops, hoops);
}

#[then(expr = "the knockout answered is played as Advantage")]
fn advantage(world: &mut Accounts) {
    assert!(world.knockout_page().knockout.advantage);
}

#[then(expr = "the knockout answered is not played as Advantage")]
fn not_advantage(world: &mut Accounts) {
    assert!(!world.knockout_page().knockout.advantage);
}

// Its rounds --------------------------------------------------------------------------------------

#[then(expr = "{int} round(s) of the knockout is/are answered")]
fn so_many_rounds(world: &mut Accounts, count: usize) {
    assert_eq!(world.knockout_page().rounds.len(), count);
}

#[then(expr = "the {word} round of the knockout answered is the best of {int}")]
fn round_best_of(world: &mut Accounts, round: String, games: u32) {
    assert_eq!(world.round_of_the_knockout(&round).best_of, games);
}

#[then(expr = "{int} match(es) of the {word} round of the knockout is/are answered")]
fn so_many_matches(world: &mut Accounts, count: usize, round: String) {
    assert_eq!(world.round_of_the_knockout(&round).matches.len(), count);
}

// Its matches' sides ------------------------------------------------------------------------------

#[then(expr = "the {word} side of the {word} match of the {word} round answered is {string}")]
fn side_is(world: &mut Accounts, side: String, which: String, round: String, name: String) {
    assert_eq!(
        world
            .player_of_the_knockout(&side, &which, &round)
            .player
            .name,
        name
    );
}

#[then(expr = "the {word} side of the {word} match of the {word} round answered is a bye")]
fn side_bye(world: &mut Accounts, side: String, which: String, round: String) {
    assert_eq!(
        *world.side_of_the_knockout(&side, &which, &round),
        SideOfKnockout::Bye
    );
}

#[then(expr = "the {word} side of the {word} match of the {word} round answered is empty")]
fn side_empty(world: &mut Accounts, side: String, which: String, round: String) {
    assert_eq!(
        *world.side_of_the_knockout(&side, &which, &round),
        SideOfKnockout::Empty
    );
}

#[then(expr = "the {word} side of the {word} match of the {word} round answered is not yet known")]
fn side_not_yet_known(world: &mut Accounts, side: String, which: String, round: String) {
    assert_eq!(
        *world.side_of_the_knockout(&side, &which, &round),
        SideOfKnockout::NotYetKnown
    );
}

#[then(expr = "the {word} side of the {word} match of the {word} round answered has withdrawn")]
fn side_withdrawn(world: &mut Accounts, side: String, which: String, round: String) {
    assert!(
        world
            .player_of_the_knockout(&side, &which, &round)
            .withdrawn
    );
}

#[then(
    expr = "the {word} side of the {word} match of the {word} round answered is found at {string}"
)]
fn side_found_at(
    world: &mut Accounts,
    side: String,
    which: String,
    round: String,
    address: String,
) {
    assert_eq!(
        world
            .player_of_the_knockout(&side, &which, &round)
            .player
            .address,
        address
    );
}

// Its matches' games and winners ------------------------------------------------------------------

#[then(
    expr = "the {word} game of the {word} match of the {word} round answered was won by the {word} side"
)]
fn match_game_won_by(
    world: &mut Accounts,
    game: String,
    which: String,
    round: String,
    side: String,
) {
    assert_eq!(
        world
            .match_of_the_knockout(&which, &round)
            .games
            .get(place(&game))
            .map(|game| game.winner),
        Some(place(&side))
    );
}

#[then(
    expr = "the {word} side scored {string} in the {word} game of the {word} match of the {word} round answered"
)]
fn side_scored(
    world: &mut Accounts,
    side: String,
    score: String,
    game: String,
    which: String,
    round: String,
) {
    assert_eq!(
        world
            .match_of_the_knockout(&which, &round)
            .games
            .get(place(&game))
            .map(|game| game.scores[place(&side)].as_str()),
        Some(score.as_str())
    );
}

#[then(expr = "{int} game(s) of the {word} match of the {word} round is/are answered")]
fn so_many_match_games(world: &mut Accounts, count: usize, which: String, round: String) {
    assert_eq!(
        world.match_of_the_knockout(&which, &round).games.len(),
        count
    );
}

#[then(expr = "the {word} match of the {word} round answered was won by its {word} side")]
fn match_won_by(world: &mut Accounts, which: String, round: String, side: String) {
    assert_eq!(
        world.match_of_the_knockout(&which, &round).winner,
        Some(place(&side))
    );
}

#[then(expr = "the {word} match of the {word} round answered is not yet decided")]
fn match_undecided(world: &mut Accounts, which: String, round: String) {
    assert_eq!(world.match_of_the_knockout(&which, &round).winner, None);
}

// Its games ---------------------------------------------------------------------------------------

#[then(expr = "the {word} game of the knockout answered was won by {string}")]
fn won_by(world: &mut Accounts, which: String, name: String) {
    assert_eq!(
        world
            .knockout_page()
            .games
            .get(place(&which))
            .map(|game| game.winner.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the {word} game of the knockout answered was added at {string}")]
fn added_at(world: &mut Accounts, which: String, at: String) {
    assert_eq!(
        world
            .knockout_page()
            .games
            .get(place(&which))
            .map(|game| game.added_at),
        Some(moment(&at))
    );
}

#[then(expr = "the {word} game of the knockout answered was played in round {int}")]
fn played_in_round(world: &mut Accounts, which: String, round: usize) {
    let games = &world.knockout_page().games;
    let game = if which == "last" {
        games.last()
    } else {
        games.get(place(&which))
    };
    assert_eq!(game.and_then(|game| game.round), Some(round));
}

#[then(expr = "{int} game(s) of the knockout is/are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.knockout_page().games.len(), count);
}
