//! Calls a function written out as text in the page, with an argument, and gives back what it
//! returned. The text is written here and the argument is data: it is sent as JSON, which is a
//! value in a script's own language, so what a scenario names, a selector or a title, is never
//! read as code. The TypeScript harness's was `specs/web/support/evaluateWith.ts`.
//!
//! Written out whole, the call and its argument together, rather than handing Playwright the
//! function and the argument apart, as the TypeScript harness found it had to: Playwright 1.65 no
//! longer calls a function it is given as text, and says nothing, so that what comes back is
//! undefined, and a scenario about a colour found none.
use playwright_rs::Page;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// What `function_text`, called in `page` with `argument`, returned.
///
/// # Panics
///
/// Where the page cannot be asked, the function throws, or what it returned is not a `T`.
pub async fn evaluate_with<T: DeserializeOwned>(
    page: &Page,
    function_text: &str,
    argument: &impl Serialize,
) -> T {
    let argument = serde_json::to_string(argument).expect("the argument written as JSON");
    page.evaluate::<(), T>(&format!("({function_text})({argument})"), None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}
