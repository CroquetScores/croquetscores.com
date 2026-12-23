//! The game a request about one of a competition's games names, over the world of the application's
//! features about accounts and tournaments: the one in which one player beat another, as it is
//! kept, one the competition does not have, or one written as the scenario wrote it. The games the
//! competition has are adding a game's, in `support/competitions/adding_games.rs`. Included by the
//! steps of each feature that asks something of a game already added.
use croquetscores_domain::tournaments::competition::GameId;

use crate::accounts::Accounts;

/// The game a request names: the one in which one player beat another, one the competition does
/// not have, or one written as the scenario wrote it.
pub(crate) enum GameAsked<'a> {
    /// The one in which the first player beat the second, each by their name.
    Of(&'a str, &'a str),
    /// One the competition does not have.
    NotHad,
    /// One written as the scenario wrote it.
    Written(String),
}

impl Accounts {
    /// The game `asked` of the competition `competition`, as its id is written. Where the
    /// tournament asked about is not kept, it is refused before the game is looked for, so any id
    /// will do.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, or, where the game is asked of who beat whom and
    /// the tournament is kept, it has no competition called `competition`, the winner or the loser
    /// does not play it, or it has no game of the one beating the other.
    pub(crate) async fn game_written(&self, competition: &str, asked: GameAsked<'_>) -> String {
        match asked {
            GameAsked::Written(written) => written,
            GameAsked::Of(winner, loser) if self.tournament_is_kept().await => self
                .game_kept(competition, winner, loser)
                .await
                .id()
                .to_string(),
            GameAsked::Of(..) | GameAsked::NotHad => GameId::mint().to_string(),
        }
    }
}
