//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: the validators of the
//! tournaments' commands and of their competitions'.

use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::commentaries::add_comment::AddCommentValidator;
use croquetscores_application::operations::commentaries::edit_comment::EditCommentValidator;
use croquetscores_application::operations::competitions::add_game::AddGameValidator;
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForwardValidator;
use croquetscores_application::operations::competitions::correct_game::CorrectGameValidator;
use croquetscores_application::operations::competitions::enter_players::EnterPlayersValidator;
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayerValidator;
use croquetscores_application::operations::competitions::move_game::MoveGameValidator;
use croquetscores_application::operations::tournaments::its_competitions::add_block::AddBlockValidator;
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::AddKnockoutValidator;
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::AddLosersKnockoutValidator;
use croquetscores_application::operations::tournaments::its_people::add_manager::AddManagerValidator;
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNoteValidator;
use croquetscores_application::operations::tournaments::its_players::add_pair::AddPairValidator;
use croquetscores_application::operations::tournaments::its_players::add_player::AddPlayerValidator;
use croquetscores_application::operations::tournaments::its_players::add_players::AddPlayersValidator;
use croquetscores_application::operations::tournaments::its_people::add_scorer::AddScorerValidator;
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::AddSwissValidator;
use croquetscores_application::operations::tournaments::its_teams::add_team::AddTeamValidator;
use croquetscores_application::operations::tournaments::its_teams::add_team_player::AddTeamPlayerValidator;
use croquetscores_application::operations::tournaments::its_competitions::add_test::AddTestValidator;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::AnonymisePlayersValidator;
use croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::ChangeCommentaryTitleValidator;
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::ChangeCompetitionKindValidator;
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::ChangePlayerWorldRankingNameValidator;
use croquetscores_application::operations::tournaments::its_teams::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingNameValidator;
use croquetscores_application::operations::tournaments::itself::create_tournament::CreateTournamentValidator;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::EditManagerNoteValidator;
use croquetscores_application::operations::tournaments::its_competitions::move_competition::MoveCompetitionValidator;
use croquetscores_application::operations::tournaments::its_players::move_player::MovePlayerValidator;
use croquetscores_application::operations::tournaments::its_teams::move_team::MoveTeamValidator;
use croquetscores_application::operations::tournaments::its_teams::move_team_player::MoveTeamPlayerValidator;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentaryValidator;
use croquetscores_application::operations::tournaments::its_competitions::update_block::UpdateBlockValidator;
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::UpdateKnockoutValidator;
use croquetscores_application::operations::tournaments::its_players::update_player::UpdatePlayerValidator;
use croquetscores_application::operations::tournaments::its_competitions::update_swiss::UpdateSwissValidator;
use croquetscores_application::operations::tournaments::its_teams::update_team::UpdateTeamValidator;
use croquetscores_application::operations::tournaments::its_teams::update_team_player::UpdateTeamPlayerValidator;
use croquetscores_application::operations::tournaments::its_competitions::update_test::UpdateTestValidator;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournamentValidator;

/// Registers, for the application's tournaments, the first half of the validators, in the order the
/// site registers them: of the tournament, its managers, players, pairs, teams and team players, of
/// moving competitions, of entering players and carrying forward, of games added and corrected, and
/// of moving competitions' players, games and teams.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
pub(crate) fn register_tournament_validators(validating: &ValidationBehaviour) {
    validating
        .register_command(CreateTournamentValidator)
        .expect("registered");
    validating
        .register_command(UpdateTournamentValidator)
        .expect("registered");
    validating
        .register_command(AddManagerValidator)
        .expect("registered");
    validating
        .register_command(AddPlayerValidator)
        .expect("registered");
    validating
        .register_command(AddPairValidator)
        .expect("registered");
    validating
        .register_command(AnonymisePlayersValidator)
        .expect("registered");
    validating
        .register_command(MovePlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdatePlayerValidator)
        .expect("registered");
    validating
        .register_command(AddTeamValidator)
        .expect("registered");
    validating
        .register_command(AddTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdateTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(UpdateTeamValidator)
        .expect("registered");
    validating
        .register_command(MoveCompetitionValidator)
        .expect("registered");
    validating
        .register_command(EnterPlayersValidator)
        .expect("registered");
    validating
        .register_command(ChangeCarryForwardValidator)
        .expect("registered");
    validating
        .register_command(AddGameValidator)
        .expect("registered");
    validating
        .register_command(CorrectGameValidator)
        .expect("registered");
    validating
        .register_command(MoveCompetitionPlayerValidator)
        .expect("registered");
    validating
        .register_command(MoveGameValidator)
        .expect("registered");
    validating
        .register_command(MoveTeamValidator)
        .expect("registered");
}

/// Registers, for the application's tournaments, the second half of the validators, after the first:
/// of moving team players, of adding players, of world ranking names, of blocks, swisses, knockouts
/// and tests, of scorers, and of manager notes and commentaries.
///
/// # Panics
///
/// Where the validation already has a validator for one of them, or was left poisoned by a
/// validator that panicked.
pub(crate) fn register_competition_validators(validating: &ValidationBehaviour) {
    validating
        .register_command(MoveTeamPlayerValidator)
        .expect("registered");
    validating
        .register_command(AddPlayersValidator)
        .expect("registered");
    validating
        .register_command(ChangePlayerWorldRankingNameValidator)
        .expect("registered");
    validating
        .register_command(ChangeTeamPlayerWorldRankingNameValidator)
        .expect("registered");
    validating
        .register_command(AddBlockValidator)
        .expect("registered");
    validating
        .register_command(UpdateBlockValidator)
        .expect("registered");
    validating
        .register_command(AddSwissValidator)
        .expect("registered");
    validating
        .register_command(UpdateSwissValidator)
        .expect("registered");
    validating
        .register_command(ChangeCompetitionKindValidator)
        .expect("registered");
    validating
        .register_command(AddKnockoutValidator)
        .expect("registered");
    validating
        .register_command(UpdateKnockoutValidator)
        .expect("registered");
    validating
        .register_command(AddLosersKnockoutValidator)
        .expect("registered");
    validating
        .register_command(AddTestValidator)
        .expect("registered");
    validating
        .register_command(UpdateTestValidator)
        .expect("registered");
    validating
        .register_command(AddScorerValidator)
        .expect("registered");
    validating
        .register_command(AddManagerNoteValidator)
        .expect("registered");
    validating
        .register_command(EditManagerNoteValidator)
        .expect("registered");
    validating
        .register_command(StartCommentaryValidator)
        .expect("registered");
    validating
        .register_command(AddCommentValidator)
        .expect("registered");
    validating
        .register_command(EditCommentValidator)
        .expect("registered");
    validating
        .register_command(ChangeCommentaryTitleValidator)
        .expect("registered");
}
