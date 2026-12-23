Feature: The specs of a layer name nothing of the layers outside it

  A spec obeys the import rule of the layer it describes, and the application
  may not name the infrastructure. So the application's steps are written for
  whatever implements what the application asks for, and say nothing of
  Postgres, a key store or a fake of somebody else's service: what stands
  behind a step is for the infrastructure's steps to say, as the infrastructure
  supplies what the application asks for on the site itself.

  A file of the infrastructure's steps may share its name with a module of
  the application's crate or the domain's, as world_ranking_players does. A
  name reached through either of those crates is theirs, not the
  infrastructure's, and saying it is not naming the infrastructure.

  Some of the application's features are carried out against Postgres, because
  what is worth knowing about a store or a transaction is whether anything was
  kept. Those are run by a runner of the infrastructure's crate,
  specs/application/over_postgres.rs (application.feature), which includes the
  application's steps and the infrastructure's, and puts the two together.
  That is all such a runner does: it defines no steps of its own, so that every
  step it carries out is one of the two kinds and nothing in between, and it
  gives each file of the infrastructure's a name of its own, so that a name the
  application's steps use always means one of theirs.

  The rest of the application's features are carried out by the runner of the
  application's own crate, specs/application/application.rs
  (application.feature). It puts nothing behind them, so it is held as a file
  of the application's steps is: it names nothing of the infrastructure.

  The infrastructure is its own crate, its steps, and the crates it keeps
  things, reaches other services and keeps secrets with: sqlx, reqwest, argon2,
  aes_gcm, hmac, sha1 and sha2. Naming is saying one of those in code. A file
  says where the infrastructure's half of its steps is, in a comment, so that
  the two are found together, and a message may say a name in words: neither
  is naming.

  Cargo cannot hold this, as it holds the crates' layers: a runner in the
  infrastructure's crate may name everything that crate may, and so may every
  file it includes. These scenarios hold it instead.

  The web tier is outside them all: its crate, croquetscores_web, and its
  steps, under specs/web-units/. Nothing beneath it may name it, and
  Cargo cannot hold that for the steps either, since a runner in the web
  tier's crate may include a file of the steps beneath it, and that file
  could then name everything the web tier's crate may.

  Rule: A file of the application's steps names nothing of the infrastructure

    Scenario Outline: A file that uses a crate the infrastructure works with is named
      Given a file of the application's steps saying "use <crate>::Something;"
      When it is checked
      Then it is named

      Examples:
        | crate                        |
        | croquetscores_infrastructure |
        | sqlx                         |
        | reqwest                      |
        | argon2                       |
        | aes_gcm                      |
        | hmac                         |
        | sha1                         |
        | sha2                         |

    Scenario: A file that brings in a crate the infrastructure works with is named
      Given a file of the application's steps saying "extern crate sqlx;"
      When it is checked
      Then it is named

    Scenario: A file that asks the database itself is named
      Given a file of the application's steps saying "let rows = sqlx::query_scalar(select).fetch_all(connection);"
      When it is checked
      Then it is named

    Scenario: A file that includes a file of the infrastructure's steps is named
      Given a file of the application's steps holding
        """
        #[path = "../../infrastructure/support/database/database.rs"]
        mod database;
        """
      When it is checked
      Then it is named

    Scenario: A file that uses a file of the infrastructure's steps is named
      Given a file of the application's steps saying "use crate::database::ScenarioDatabase;"
      When it is checked
      Then it is named

    Scenario: A file that uses a file of the infrastructure's steps among its own is named
      Given a file of the application's steps saying "use crate::{database, opaque::Opaque};"
      When it is checked
      Then it is named

    Scenario: A file that reaches a file of the infrastructure's steps from beside it is named
      Given a file of the application's steps saying "use super::database;"
      When it is checked
      Then it is named

    Scenario: A file that uses what a runner includes of the infrastructure's under a name of the runner's is named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/postgres/postgres_things.rs"]
        mod kept_things;
        """
      And a file of the application's steps saying "use crate::kept_things::Kept;"
      When it is checked
      Then it is named

    Scenario: A file that uses the infrastructure's crate by a name a runner gives it is named
      Given a runner of the application's saying "extern crate croquetscores_infrastructure as infra;"
      And a file of the application's steps saying "use crate::infra::unit_of_work::UnitOfWork;"
      When it is checked
      Then it is named

    Scenario: A file that uses a module of the application's crate named as a file of the infrastructure's steps is not named
      Given a file of the application's steps saying "use croquetscores_application::database::Kept;"
      When it is checked
      Then it is not named

    Scenario: A file that uses such a module among others of the application's crate is not named
      Given a file of the application's steps saying "use croquetscores_application::{database::Kept, opaque::Opaque};"
      When it is checked
      Then it is not named

    Scenario: A file that uses a module of the domain's crate named as a file of the infrastructure's steps is not named
      Given a file of the application's steps saying "use croquetscores_domain::database::Kept;"
      When it is checked
      Then it is not named

    Scenario: A file that uses such a module in a group within a group is not named
      Given a file of the application's steps saying "use croquetscores_application::{operations::{opaque, database}};"
      When it is checked
      Then it is not named

    Scenario: A file that brings in such a module and goes on by its own name is not named
      Given a file of the application's steps holding
        """
        use croquetscores_application::database;
        let kept = database::Kept::new();
        """
      When it is checked
      Then it is not named

    Scenario: A file that brings in such a module under a name of its own and goes on by it is not named
      Given a file of the application's steps holding
        """
        use croquetscores_application::database as kept;
        let found = kept::Kept::new();
        """
      When it is checked
      Then it is not named

    Scenario: A file that gives the application's crate a name of its own and reaches such a module by it is not named
      Given a file of the application's steps holding
        """
        use croquetscores_application as application;
        let found = application::database::Kept::new();
        """
      When it is checked
      Then it is not named

    Scenario: A file that uses a file of the infrastructure's steps through another crate is named
      Given a file of the application's steps saying "use some_other_crate::database::Kept;"
      When it is checked
      Then it is named

    Scenario: A file that uses a file of the infrastructure's steps from beside it in a group is named
      Given a file of the application's steps saying "use super::{database::Kept};"
      When it is checked
      Then it is named

    Scenario: A file that only says where the infrastructure's steps are is not named
      Given a file of the application's steps holding
        """
        // What stands behind it is for specs/infrastructure/support/database/database.rs to say,
        // which was once `use crate::database::ScenarioDatabase;` here.
        /* Nor here, where `use croquetscores_infrastructure::unit_of_work;` is said
           in a comment of more than one line, /* one inside another */ and sqlx::query too. */
        use crate::opaque::Opaque;
        """
      When it is checked
      Then it is not named

    Scenario: A file that only says a name in a message is not named
      Given a file of the application's steps holding
        """
        panic!("crate::database and sqlx::query are the infrastructure's, and \"use reqwest\" too");
        let said = r#"use crate::database; and "sqlx::query" said again"#;
        """
      When it is checked
      Then it is not named

    Scenario: No file of the application's steps names the infrastructure
      When every file of the application's steps is checked
      Then none of them is named

    Scenario: The runner of the application's own features names nothing of the infrastructure
      When the runner of the application's own features is checked
      Then it is not named

  Rule: A runner that puts the infrastructure behind an application feature only puts it there

    Scenario: A runner that includes a file of the infrastructure's steps and defines a step is named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/database/database.rs"]
        mod database;

        #[given(expr = "a database")]
        async fn a_database(world: &mut Things) {}
        """
      When it is checked
      Then it is named

    Scenario: A runner that names the infrastructure's crate and defines a step is named
      Given a runner of the application's holding
        """
        use croquetscores_infrastructure::unit_of_work::UnitOfWork;

        #[then(expr = "it is kept")]
        fn it_is_kept(world: &mut Things) {}
        """
      When it is checked
      Then it is named

    Scenario: A runner that defines a step by cucumber's whole name is named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/database/database.rs"]
        mod database;

        #[cucumber::when(expr = "it is kept")]
        async fn it_is_kept(world: &mut Things) {}
        """
      When it is checked
      Then it is named

    Scenario: A runner that defines a step after another attribute on the same line is named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/database/database.rs"]
        mod database;

        #[allow(unused)] #[ given(expr = "a database")]
        async fn a_database(world: &mut Things) {}
        """
      When it is checked
      Then it is named

    Scenario: A runner that defines a step through cucumber's builder is named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/database/database.rs"]
        mod database;

        fn main() {
            Things::cucumber().given(None, a_database_said, a_database);
        }
        """
      When it is checked
      Then it is named

    Scenario: A runner that includes a file of the infrastructure's under a name the application's steps use is named
      Given a runner of the application's holding
        """
        #[path = "../../../infrastructure/support/accounts.rs"]
        mod accounts;
        """
      When it is checked
      Then it is named

    Scenario: A runner that includes a file of the infrastructure's steps and defines none is not named
      Given a runner of the application's holding
        """
        #[path = "../infrastructure/support/database/database.rs"]
        mod database;
        #[path = "support/things.rs"]
        mod things;
        """
      When it is checked
      Then it is not named

    Scenario: A runner that names nothing of the infrastructure may define steps
      Given a runner of the application's holding
        """
        #[when(expr = "the example command is sent")]
        async fn the_example_command_is_sent(world: &mut Requests) {}
        """
      When it is checked
      Then it is not named

    Scenario: No runner of the application's does more than put the infrastructure behind its feature
      When every runner of the application's is checked
      Then none of them is named

  Rule: A file of the steps beneath the web tier names nothing of the web tier

    Scenario: A file that uses the web tier's crate is named
      Given a file of the application's steps saying "use croquetscores_web::handicap_shown::handicap_shown;"
      When it is checked for the web tier
      Then it is named

    Scenario: A file that brings in the web tier's crate is named
      Given a file of the application's steps saying "extern crate croquetscores_web;"
      When it is checked for the web tier
      Then it is named

    Scenario: A file that includes a file of the web tier's steps is named
      Given a file of the application's steps holding
        """
        #[path = "../../web-units/support/site.rs"]
        mod site;
        """
      When it is checked for the web tier
      Then it is named

    Scenario: A file that brings a file of the web tier's steps into itself whole is named
      Given a file of the application's steps holding
        """
        include!("../../web-units/support/site.rs");
        """
      When it is checked for the web tier
      Then it is named

    Scenario: A file that brings a file of the web tier's steps into itself by a path put together is named
      Given a file of the application's steps holding
        """
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../specs/web-units/support/site.rs"));
        """
      When it is checked for the web tier
      Then it is named

    Scenario: A file that uses the web tier's crate by a name a runner gives it is named
      Given a runner of the web tier's saying "extern crate croquetscores_web as web;"
      And a file of the application's steps saying "use crate::web::handicap_shown::handicap_shown;"
      When it is checked for the web tier
      Then it is named

    Scenario: A file that uses what a runner brings in from the web tier's crate is named
      Given a runner of the web tier's saying "use croquetscores_web::handicap_shown::handicap_shown;"
      And a file of the application's steps saying "let shown = crate::handicap_shown(written);"
      When it is checked for the web tier
      Then it is named

    Scenario: A file that uses a file of the web tier's steps a runner includes is named
      Given a runner of the web tier's holding
        """
        #[path = "support/site.rs"]
        mod site;
        """
      And a file of the application's steps saying "use super::site::Site;"
      When it is checked for the web tier
      Then it is named

    Scenario Outline: A file that uses what a runner of the web tier's has beside it is named
      Given a runner of the web tier's saying "<the runner says>"
      And a file of the application's steps saying "<the file says>"
      When it is checked for the web tier
      Then it is named

      Examples:
        | the runner says                                         | the file says                                  |
        | use ::croquetscores_web::handicap_shown::handicap_shown; | let shown = crate::handicap_shown(written);    |
        | use croquetscores_web::handicap_shown::{self};          | use crate::handicap_shown::handicap_shown;     |
        | use croquetscores_web::handicap_shown as shown;         | use super::shown::handicap_shown;              |
        | mod site;                                               | use crate::site::Site;                         |
        | mod site;                                               | use super::{opaque::Opaque, site::Site};       |
        | mod site;                                               | use super::*; fn a(site: site::Site) {}        |

    Scenario: A file that uses a file of its own layer's steps a runner of the web tier's includes is not named
      Given a runner of the web tier's holding
        """
        #[path = "../domain/support/runner.rs"]
        #[allow(dead_code)]
        mod runner;
        """
      And a file of the application's steps saying "use crate::runner::Carried;"
      When it is checked for the web tier
      Then it is not named

    Scenario: A file that uses everything beside it and says nothing of the web tier's is not named
      Given a runner of the web tier's saying "mod site;"
      And a file of the application's steps saying "use super::*; fn a(opaque: Opaque) {}"
      When it is checked for the web tier
      Then it is not named

    Scenario Outline: A file that uses something of its own by the name of a part of a file of the web tier's steps is not named
      A file split into parts includes each from a folder named for it,
      `tournaments/` beside `tournaments.rs`, or `support/layout/` beside
      `layout.steps.rs`. A part is reached only through the file that includes
      it, so its name is not one a file beneath could know the web tier by, and
      a file beneath may have something of its own by the same name.

      Given a file of the web tier's steps named "<named>" holding
        """
        #[path = "<path>"]
        mod made;
        """
      And a file of the application's steps saying "use super::made::read;"
      When it is checked for the web tier
      Then it is not named

      Examples:
        | named                | path                        |
        | tournaments.rs       | tournaments/made.rs         |
        | tournaments.steps.rs | support/tournaments/made.rs |

    Scenario: A file that uses a file the web tier's steps include from a folder not named for them is named
      Given a file of the web tier's steps named "tournaments.rs" holding
        """
        #[path = "support/made.rs"]
        mod made;
        """
      And a file of the application's steps saying "use super::made::read;"
      When it is checked for the web tier
      Then it is named

    Scenario: A file that uses something of its own by a name the web tier has too is not named
      Given a runner of the web tier's saying "use croquetscores_web::settings::Settings;"
      And a file of the application's steps saying "use croquetscores_application::settings::Settings;"
      When it is checked for the web tier
      Then it is not named

    Scenario: A file that only says where the web tier is is not named
      Given a file of the application's steps holding
        """
        // What a page makes of it is for specs/web-units/ to say, which was
        // once `use croquetscores_web::handicap_shown::handicap_shown;` here.
        panic!("croquetscores_web::handicap_shown is the web tier's");
        use crate::opaque::Opaque;
        """
      When it is checked for the web tier
      Then it is not named

    Scenario Outline: No file of the steps of a layer beneath the web tier names the web tier
      When every file of the <layer>'s steps is checked for the web tier
      Then none of them is named

      Examples:
        | layer          |
        | domain         |
        | application    |
        | infrastructure |
