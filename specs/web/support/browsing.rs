//! The browser, and how a step reads and works a page in it: what is on the page and where it is
//! drawn, and what a reader does with a mouse.
pub mod browser;
pub mod buttons;
pub mod dragging;
pub mod drawn_lines;
pub mod evaluate_with;
pub mod headings;
pub mod icons;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod ids;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod matching;
pub mod network;
pub mod ordinals;
#[allow(
    dead_code,
    reason = "gathered here for the steps that each wrote their own, which are moved onto it after \
              support is; to be taken away once they are"
)]
pub mod page_reads;
pub mod placed;
pub mod press_outside;
pub mod struck_through;
