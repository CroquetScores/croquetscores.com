//! The application the web crate's scenarios stand up, in `support/application.rs`: an application
//! stood up as the site is, with the site's own events and operations.

use crate::scenario_database::ScenarioDatabase;
use axum::Router;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_infrastructure::config::load_config;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_web::help::library::HelpLibrary;
use croquetscores_web::public::{PublicPages, register_public_pages};
use croquetscores_web::serving::server::{
    Application, accounts::give_the_accounts_their_operations,
    accounts::give_the_api_keys_their_operations, accounts::signed_links, accounts::signing_in,
    admin::give_the_admin_its_administration, admin::give_the_admin_its_competitions,
    admin::give_the_admin_its_lists, admin::give_the_admin_its_notes,
    admin::give_the_admin_its_players, admin::give_the_admin_its_teams,
    admin::give_the_admin_its_tournaments, api::give_the_api_its_operations, build_application,
    control::give_the_control_accounts, control::give_the_control_tournaments,
    pages::give_the_help_its_search, pages::give_the_home_page_its_operations,
    pages::give_the_notes_and_commentaries_their_operations, pages::give_the_search_its_operations,
    pages::give_the_sitemap_its_operations, pages::give_the_tournament_pages_their_operations,
    repository_root,
};
use std::sync::Arc;

use super::Built;
use super::events::Projections;
use super::settings::{ASSETS, IMPORTED_SALT_FOR_SCENARIOS, the_settings};

impl Built<SiteEvents> {
    /// The application as the site runs it, with the site's own events and every read model, for
    /// a scenario that keeps what the site keeps, such as an account. It has no projections of
    /// the scenario's, since the site's read models are the ones it is about. Not every feature
    /// that builds the application builds it as the site.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
    /// `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site() -> Self {
        Self::stand_up_as_the_site_told(&[]).await
    }

    /// The application as the site runs it, as [`Self::stand_up_as_the_site`] stands it up, told
    /// `settings` besides what every scenario's is told.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
    /// `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_told(settings: &[(&str, &str)]) -> Self {
        let database = ScenarioDatabase::create().await;
        let application = build_as_the_site(&database, settings);
        let projected_on = Arc::clone(&application.unit_of_work);
        Self::around(database, Projections::default(), projected_on, application)
    }

    /// The application as the site runs it, given the test control's token `token`, with the
    /// control given what it makes accounts with (server.rs), which write as the site writes and
    /// would send to the stand-in sender the administrator's emails go to. It is told the
    /// scenarios' own salt for the imported passwords, so that it can bring an account over as
    /// the import did. The token is given as `build` gives it, once the settings are read.
    ///
    /// # Panics
    ///
    /// As `stand_up_as_the_site_given_the_token_told` does:
    ///
    /// - Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
    /// - Where the scenario's settings cannot be made, as `the_settings` says, or are refused.
    /// - Where the application cannot be built from them.
    /// - Where it cannot be given the operations its control sends: the accounts', the admin's
    ///   tournaments, the control's accounts and tournaments, or the notes' and commentaries'.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_given_the_token(token: &str) -> Self {
        Self::stand_up_as_the_site_given_the_token_told(token, &[]).await
    }

    /// The application as [`Self::stand_up_as_the_site_given_the_token`] stands it up, told
    /// `settings` besides what every scenario's is told.
    ///
    /// # Panics
    ///
    /// - Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
    /// - Where the scenario's settings cannot be made, as `the_settings` says, or are refused.
    /// - Where the application cannot be built from them.
    /// - Where it cannot be given the operations its control sends: the accounts', the admin's
    ///   tournaments, the control's accounts and tournaments, or the notes' and commentaries'.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_given_the_token_told(
        token: &str,
        settings: &[(&str, &str)],
    ) -> Self {
        let database = ScenarioDatabase::create().await;
        // The scenarios' salt for the imported passwords first, so that a scenario's own settings
        // could tell it another.
        let told: Vec<(&str, &str)> = [("OLD_SITE_PASSWORD_SALT", IMPORTED_SALT_FOR_SCENARIOS)]
            .into_iter()
            .chain(settings.iter().copied())
            .collect();
        let mut config = load_config(&the_settings(&database, &told))
            .expect("The scenario's settings are refused");
        config.test_control_token = Some(token.to_owned());
        let application = build_application(config).expect("The application could not be built");
        let projected_on = Arc::clone(&application.unit_of_work);
        let mut built = Self::around(database, Projections::default(), projected_on, application);
        let writer = built.writer();
        let sender = Arc::clone(&built.emails) as Arc<dyn EmailSender>;
        give_the_accounts_their_operations(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The accounts could not be given their operations");
        give_the_admin_its_tournaments(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The admin could not be given its tournaments");
        give_the_control_accounts(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The control could not be given accounts");
        give_the_control_tournaments(&mut built.application)
            .expect("The control could not be given tournaments");
        // Starting a commentary and adding, editing and deleting a comment are the public pages',
        // which the control sends as they do, so a site with the control has them even where it is
        // given none of the rest of the site's operations.
        give_the_notes_and_commentaries_their_operations(&mut built.application)
            .expect("The notes and commentaries could not be given their operations");
        built
    }

    /// Gives the site the operations its pages, its API and its admin send and ask, as the site
    /// gives them (src/bin/site.rs), for a scenario that asks for the home page or a tournament's
    /// page, or has the test control send what the site's own dialogs send. Given before anything
    /// is asked of the site, since nothing can be registered once it is served.
    ///
    /// # Panics
    ///
    /// Where the site has already been served, or where it cannot be given one of its operations.
    #[allow(dead_code)]
    pub fn give_the_site_its_operations(&mut self) {
        assert!(
            self.served.is_none(),
            "The site has been served, and nothing more can be registered with its mediator."
        );
        let application = &mut self.application;
        // A site with the control was given the notes' and commentaries' when it was built, and
        // one without is given them here, so that every site has them, as every site does.
        if application.test_control().is_none() {
            give_the_notes_and_commentaries_their_operations(application)
                .expect("The notes and commentaries could not be given their operations");
        }
        // Every other one the site is given, in the order it is given them.
        give_the_api_its_operations(application)
            .and_then(|()| give_the_sitemap_its_operations(application))
            .and_then(|()| give_the_home_page_its_operations(application))
            .and_then(|()| give_the_search_its_operations(application))
            .and_then(|()| give_the_tournament_pages_their_operations(application))
            .and_then(|()| give_the_help_its_search(application))
            .and_then(|()| give_the_api_keys_their_operations(application))
            .and_then(|()| give_the_admin_its_lists(application))
            .and_then(|()| give_the_admin_its_players(application))
            .and_then(|()| give_the_admin_its_teams(application))
            .and_then(|()| give_the_admin_its_competitions(application))
            .and_then(|()| give_the_admin_its_notes(application))
            .and_then(|()| give_the_admin_its_administration(application))
            .expect("The site could not be given its operations");
    }

    /// Serves the site's public pages beside whatever was mounted, as the site serves them, with
    /// the reader of each request told by the session their cookie names, as the site tells it.
    /// Served once: asked again, nothing more is done.
    ///
    /// # Panics
    ///
    /// Where something already mounted is at an address one of the public pages is served at; or
    /// where the settings trust a proxy that is neither an address nor a range, as `signing_in`
    /// says, which the loader of the settings refuses before anything is built.
    #[allow(dead_code)]
    pub fn serve_the_public_pages(&mut self) {
        if self.sessions.is_some() {
            return;
        }
        let signing_in = signing_in(&self.application);
        self.sessions = Some((
            Arc::clone(&signing_in.sessions),
            Arc::clone(&signing_in.transactions),
        ));
        let config = &self.application.config;
        let pages = Arc::new(PublicPages {
            assets: Arc::clone(&ASSETS),
            administrator_email_address: config.administrator_email_address.clone(),
            version: None,
            // Where the build writes the help, which no scenario served this way reads yet.
            help: HelpLibrary::in_folder(repository_root().join("dist").join("help")),
            reader_check: Arc::clone(&self.application.reader_check),
            links: signed_links(config),
            signing_in,
            // No scenario served this way signs in with Google, and the way to Google is not
            // mounted here, so the pages offer it as a site without Google's credentials does.
            google_offered: false,
        });
        self.mount(register_public_pages(Router::new(), &pages));
    }

    /// The site started again over the same database, told `settings` besides what every
    /// scenario's is told, as a deployment is started again with a setting changed. What was
    /// mounted and registered goes with the application it was mounted on, the site is
    /// administered by whoever the settings say, and the clock, the log and what was sent are
    /// kept. Not every
    /// feature that builds the application as the site starts it again.
    ///
    /// # Panics
    ///
    /// As `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn restart_with(&mut self, settings: &[(&str, &str)]) {
        self.application.pool.close().await;
        let mut application = build_as_the_site(&self.database, settings);
        application.clock = self.clock.clock();
        self.projected_on = Arc::clone(&application.unit_of_work);
        self.application = application;
        self.served = None;
        self.routes = Router::new();
        self.site = None;
        self.sessions = None;
    }
}

/// The application as the site runs it, over `database`, told `settings` besides what every
/// scenario's is told.
///
/// # Panics
///
/// Where the scenario's settings cannot be made, as `the_settings` says, or are refused, or where
/// the application cannot be built from them.
fn build_as_the_site(database: &ScenarioDatabase, settings: &[(&str, &str)]) -> Application {
    let config = load_config(&the_settings(database, settings))
        .expect("The scenario's settings are refused");
    build_application(config).expect("The application could not be built")
}
