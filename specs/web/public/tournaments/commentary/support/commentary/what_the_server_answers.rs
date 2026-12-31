//! The steps of `commentary.feature`, in `public/tournaments/commentary/commentary.steps.rs`: what
//! the server answers, held back or spoilt.

use crate::support::running::held_back::{Take, asked_as, hold_back, take_next_request};
use crate::support::world::WebWorld;
use cucumber::given;
use playwright_rs::protocol::{FetchOptions, FulfillOptions, Route};
use std::sync::Arc;

/// Where the comments are asked for and sent to.
pub(super) fn the_comments(path: &str) -> bool {
    path.ends_with("/comments")
}

// The next comment sent is kept by the server, as any is, and its answer then lost to an error,
// as one would be by a failure after it was kept.
#[given("the next comment sent is kept and answered with a server error")]
async fn the_next_comment_sent_is_kept_and_answered_with_a_server_error(world: &mut WebWorld) {
    let extra_headers = world.extra_headers.clone();
    let take: Take = Arc::new(move |route: Route| {
        let headers = asked_as(&extra_headers, &route);
        Box::pin(async move {
            route
                .fetch(FetchOptions::builder().headers(headers).build())
                .await?;
            route
                .fulfill(
                    FulfillOptions::builder()
                        .status(500)
                        .content_type("text/html")
                        .body_string("Something went wrong.")
                        .build(),
                )
                .await
        })
    });
    take_next_request(world, "POST", the_comments, take).await;
}

#[given("the next answer about the comments is held back")]
async fn the_next_answer_about_the_comments_is_held_back(world: &mut WebWorld) {
    hold_back(world, "GET", the_comments).await;
}
