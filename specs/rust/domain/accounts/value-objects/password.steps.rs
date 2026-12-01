// The steps of password.feature, carried out against
// rust/crates/domain/src/accounts/value_objects/password.rs. Not a harness of cargo's:
// cucumber reads the feature and calls these, and there are no tests besides (AI.md
// section 1).
use croquetscores_domain::accounts::value_objects::password::{Password, PasswordCode};
use croquetscores_domain::common::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Password, ValidationError<PasswordCode>>;

#[derive(Debug, Default, World)]
struct Passwords {
    made: Option<Made>,
    written_out: Vec<String>,
}

impl Passwords {
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no password was made")
    }

    fn password(&self) -> &Password {
        match self.made() {
            Ok(password) => password,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[given(expr = "the password {string} is made")]
#[when(expr = "the password {string} is made")]
fn the_password_is_made(world: &mut Passwords, written: String) {
    world.made = Some(Password::from(&unescape(&written)));
}

#[when(expr = "a password of {int} characters is made")]
fn a_password_of_characters_is_made(world: &mut Passwords, length: usize) {
    world.made = Some(Password::from(&"a".repeat(length)));
}

// Each accent typed after its letter, which is how some keyboards type it.
#[when(
    expr = "a password of {int} accented letters is made with each accent typed after its letter"
)]
fn a_password_of_accented_letters_is_made(world: &mut Passwords, length: usize) {
    world.made = Some(Password::from(&"o\u{308}".repeat(length)));
}

// Every way a password is ordinarily written down: made into text, sent as JSON alone or
// inside something, and logged alone or inside something.
#[when("it is written out")]
fn it_is_written_out(world: &mut Passwords) {
    let password = world.password();
    let inside = serde_json::json!({ "password": password });
    world.written_out = vec![
        password.to_string(),
        serde_json::to_string(password).expect("JSON"),
        inside.to_string(),
        format!("{password:?}"),
        format!("{password:#?}"),
        format!("{:?}", Some(password)),
    ];
}

#[then(expr = "what is written does not contain {string}")]
fn what_is_written_does_not_contain(world: &mut Passwords, words: String) {
    assert!(
        !world.written_out.is_empty(),
        "nothing has been written out"
    );
    for written in &world.written_out {
        assert!(!written.contains(&words), "it was written as {written}");
    }
}

#[then(expr = "its words are {string}")]
fn its_words_are(world: &mut Passwords, words: String) {
    assert_eq!(world.password().reveal(), unescape(&words));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Passwords) {
    let _ = world.password();
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Passwords, code: String) {
    match world.made() {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Passwords::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/accounts/value-objects/password.feature"
            )),
    );
}
