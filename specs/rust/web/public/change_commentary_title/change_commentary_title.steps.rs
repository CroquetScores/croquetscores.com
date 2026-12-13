//! The pencil beside a commentary's title, in a real browser. The page it leads to is a dialog,
//! typed in and sent as the page that starts a commentary is (`start_commentary.steps.rs`). The
//! TypeScript steps are `specs/web/public/change-commentary-title/changeCommentaryTitle.steps.ts`.
use cucumber::then;
use playwright_rs::AriaRole;
use playwright_rs::Locator;
use playwright_rs::protocol::GetByRoleOptions;

use crate::support::world::WebWorld;

fn pencil_of(world: &WebWorld) -> Locator {
    world.page().locator("main .commentary-title-edit")
}

// Drawn as a pencil, and named for a reader who cannot see it.
#[then(expr = "the way to change the commentary's title is a pencil named {string}")]
async fn the_way_to_change_the_commentarys_title_is_a_pencil_named(
    world: &mut WebWorld,
    name: String,
) {
    let pencil = pencil_of(world);
    assert_eq!(
        pencil
            .locator(".icon-pencil")
            .count()
            .await
            .expect("the pencils counted"),
        1,
        "The way to change the title is not drawn as one pencil."
    );
    assert_eq!(
        world
            .page()
            .locator("main .commentary-heading")
            .get_by_role(
                AriaRole::Link,
                Some(GetByRoleOptions::default().name(name.as_str()).exact(true)),
            )
            .count()
            .await
            .expect("the links counted"),
        1,
        "No link beside the title is named {name}."
    );
}

// On the title's line and past its end, where a reader comes to it after reading the title.
#[then("the way to change the commentary's title is to the right of the title")]
async fn the_way_to_change_the_commentarys_title_is_to_the_right_of_the_title(
    world: &mut WebWorld,
) {
    let title = world
        .page()
        .locator("main .commentary-title")
        .bounding_box()
        .await
        .expect("the title measured");
    let pencil = pencil_of(world)
        .bounding_box()
        .await
        .expect("the pencil measured");
    let (Some(title), Some(pencil)) = (title, pencil) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        pencil.x >= title.x + title.width,
        "The pencil is not to the right of the title."
    );
    assert!(
        pencil.y < title.y + title.height && pencil.y + pencil.height > title.y,
        "The pencil is not on the title's line."
    );
}

#[then(expr = "the way to change the commentary's title leads to {string}")]
async fn the_way_to_change_the_commentarys_title_leads_to(world: &mut WebWorld, path: String) {
    assert_eq!(
        pencil_of(world)
            .get_attribute("href")
            .await
            .expect("the pencil read"),
        Some(path)
    );
}

#[then("the page offers no way to change the commentary's title")]
async fn the_page_offers_no_way_to_change_the_commentarys_title(world: &mut WebWorld) {
    assert_eq!(
        pencil_of(world).count().await.expect("the pencils counted"),
        0,
        "The page offers a way to change the title."
    );
}
