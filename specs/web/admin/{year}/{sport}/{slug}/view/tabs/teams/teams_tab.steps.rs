//! A tournament's Teams tab (`teams_tab.feature`). Its rows are drawn as the Players tab's are, so
//! the steps that read them are that tab's (`players_tab.steps.rs`); these are what it adds.
use cucumber::{given, when};

use crate::support::on_pages::tournament_page::{Tab, open_tab};
use crate::support::world::WebWorld;

#[given(regex = r#"^the teams of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the teams of "([^"]*)" are open(?:ed)?$"#)]
async fn the_teams_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Teams).await;
}
