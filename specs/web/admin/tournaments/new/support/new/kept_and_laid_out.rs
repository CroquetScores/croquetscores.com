//! The steps of `new.feature`, in `admin/tournaments/new/new.steps.rs`: what was kept, and where
//! the fields are.

use crate::support::browsing::page_reads::said;
use crate::support::on_pages::tournament_page::retried;
use crate::support::running::kept::kept_called;
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::BoundingBox;
use playwright_rs::protocol::FilterOptions;

use super::eventually;

#[then(expr = "the tournament {string} is kept in the format {string}")]
async fn the_tournament_is_kept_in_the_format(world: &mut WebWorld, name: String, format: String) {
    retried(|| async {
        let kept = kept_called(world, &name).await.format;
        if kept == format {
            Ok(())
        } else {
            Err(format!("{name} is kept in the format {kept}."))
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept in no region")]
async fn the_tournament_is_kept_in_no_region(world: &mut WebWorld, name: String) {
    retried(|| async {
        match kept_called(world, &name).await.region {
            None => Ok(()),
            Some(region) => Err(format!("{name} is kept in the region {region}.")),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept in the region {string}")]
async fn the_tournament_is_kept_in_the_region(world: &mut WebWorld, name: String, region: String) {
    retried(|| async {
        match kept_called(world, &name).await.region {
            Some(kept) if kept == region => Ok(()),
            Some(kept) => Err(format!("{name} is kept in the region {kept}.")),
            None => Err(format!("{name} is kept in no region.")),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept drawing a level test")]
async fn the_tournament_is_kept_drawing_a_level_test(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.level_tests_drawn {
            Ok(())
        } else {
            Err(format!("{name} is kept drawing no level test."))
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept as not national")]
async fn the_tournament_is_kept_as_not_national(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.national {
            Err(format!("{name} is kept as national."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept as not international")]
async fn the_tournament_is_kept_as_not_international(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.international {
            Err(format!("{name} is kept as international."))
        } else {
            Ok(())
        }
    })
    .await;
}

/// The box of the field labelled `label`, measured by the box the reader sees, which is the label
/// the field is drawn in, rather than the control inside it.
async fn box_of(world: &WebWorld, label: &str) -> Result<BoundingBox, String> {
    let page = world.page();
    said(
        page.locator("label.field-box")
            // Looked for inside the box, which is where a filter looks.
            .filter(FilterOptions::default().has(page.get_by_label(label, true)))
            .bounding_box()
            .await,
    )?
    .ok_or_else(|| format!("{label} is not on the page."))
}

#[then(expr = "{string} and {string} are on the same row")]
async fn are_on_the_same_row(world: &mut WebWorld, one: String, other: String) {
    eventually(world, || async {
        let first = box_of(world, &one).await?.y.round();
        let second = box_of(world, &other).await?.y.round();
        if (first - second).abs() < f64::EPSILON {
            Ok(())
        } else {
            Err(format!(
                "{one} is {first} pixels down and {other} {second}."
            ))
        }
    })
    .await;
}

#[then(expr = "{string} is to the left of {string}")]
async fn is_to_the_left_of(world: &mut WebWorld, one: String, other: String) {
    eventually(world, || async {
        let first = box_of(world, &one).await?.x;
        let second = box_of(world, &other).await?.x;
        if first < second {
            Ok(())
        } else {
            Err(format!(
                "{one} starts {} pixels across and {other} {}.",
                first.round(),
                second.round()
            ))
        }
    })
    .await;
}
