//! The lines the words of an element are drawn on, for the steps that hold where a list's dates
//! break on a phone (`search.feature`, `website_player.feature`). The page is drawn with no markup
//! for a line, so each character's box says which line it is on: those whose tops are within half
//! a character's height of each other are one line, read in the order they are drawn, so that a
//! month in another font is not taken for a line of its own. A character that is not drawn, as a
//! year a phone leaves out, has no width and is on no line.
use playwright_rs::Locator;

/// Each line of `element`'s words as it is drawn, from the top.
///
/// # Panics
///
/// Where the element cannot be measured.
pub async fn lines_drawn(element: &Locator) -> Vec<String> {
    element
        .evaluate::<Vec<String>, ()>(
            r"(element) => {
              const lines = new Map();
              const walk = (node) => {
                if (node.nodeType === 3) {
                  const text = node.textContent;
                  for (let at = 0; at < text.length; at++) {
                    const range = document.createRange();
                    range.setStart(node, at);
                    range.setEnd(node, at + 1);
                    const box = range.getBoundingClientRect();
                    if (box.width === 0) continue;
                    const near = [...lines.keys()].find(
                      (top) => Math.abs(top - box.top) < box.height / 2,
                    );
                    const top = near === undefined ? box.top : near;
                    lines.set(top, (lines.get(top) || '') + text.charAt(at));
                  }
                  return;
                }
                for (const child of node.childNodes) walk(child);
              };
              walk(element);
              return [...lines.entries()]
                .sort((one, other) => one[0] - other[0])
                .map((line) => line[1].trim())
                .filter((line) => line !== '');
            }",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The lines could not be measured: {failure}"))
}
