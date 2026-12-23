//! What cuts a competition's grid or draw into pieces that fit the paper just before the page is
//! printed, and puts the page back once it is (`competition_print.feature`).
//!
//! A browser prints what runs past the edge of the paper as nothing, and goes on with none of it on
//! a page beside, so a block with many players or a knockout with many rounds loses its right-hand
//! side. Style cannot cut a table or a row of rounds between columns, so just before the page is
//! printed this cuts each that is wider than the paper into pieces that each fit it, one after
//! another, and once it is printed puts the page back. The browser sends the events either side of
//! laying the page out for the printer, and the page it prints is the one as they leave it.
//!
//! A block's grid has the column of players' names again at the left of every piece, since a score
//! with no name beside it says whose it is to no one, and is never cut between columns one heading
//! spans, as its carry forward's does, since apart from that heading they say nothing. A knockout is
//! cut between one round and the next, and a round is never cut. The pieces start on pages of their own (site.css).
//!
//! What the paper is wide enough for is the stylesheet's --print-width, which is less than the
//! narrowest paper a page is likely to be printed on, with the margins it leaves, since the page
//! cannot ask the printer what it has. The browser's own scaling is not looked at: a reader who
//! shrinks the page to print has more room than this takes, which loses them nothing but a page.
//!
//! Written beside the page it is for, as the print button's script is, and not in a file of its
//! own, so that there is nothing to be fetched before the page can be printed.

/// The script, as it is written into the page.
pub const PRINT_PIECES_SCRIPT: &str = r#"          <script>
            (function () {
              var each = Array.prototype.forEach;
              var made = [];
              var hidden = [];

              var widthOf = function (element) {
                return element.getBoundingClientRect().width;
              };

              var paperWidth = function () {
                var ruler = document.createElement("div");
                ruler.style.cssText =
                  "position:absolute;visibility:hidden;width:var(--print-width)";
                document.body.appendChild(ruler);
                var width = widthOf(ruler);
                ruler.remove();
                return width;
              };

              // The places of what is in the widths, in runs that each fit the
              // room with what is taken before them, a run of at least one.
              var runsOf = function (widths, taken, room) {
                var runs = [];
                var run = [];
                var used = taken;
                widths.forEach(function (width, at) {
                  if (run.length > 0 && used + width > room) {
                    runs.push(run);
                    run = [];
                    used = taken;
                  }
                  run.push(at);
                  used += width;
                });
                if (run.length > 0) runs.push(run);
                return runs;
              };

              // The pieces are put after what they are cut from, which is not
              // printed. Printed ones are marked, to be taken away again.
              var putAfter = function (whole, pieces) {
                whole.setAttribute("data-print-split", "");
                hidden.push(whole);
                var after = whole;
                pieces.forEach(function (piece) {
                  piece.classList.add("print-piece");
                  after.parentNode.insertBefore(piece, after.nextSibling);
                  made.push(piece);
                  after = piece;
                });
              };

              // A grid is drawn with a cell to every column of every row, a
              // cell that spans counting for each column it spans, as the
              // heading of a block's carry forward does. One that is not, as a
              // cell that spans rows, is left whole: cut by its columns it
              // would put cells in the wrong ones, or fail, and a wide page
              // that is cut off is no worse than before.
              var spanOf = function (row) {
                return Array.prototype.reduce.call(row.cells, function (sum, cell) {
                  return cell.rowSpan === 1 ? sum + cell.colSpan : NaN;
                }, 0);
              };

              var isSquare = function (table) {
                var count = spanOf(table.rows[0]);
                return Array.prototype.every.call(table.rows, function (row) {
                  return spanOf(row) === count;
                });
              };

              // The column each cell of the row starts at.
              var startsOf = function (row) {
                var at = 0;
                return Array.prototype.map.call(row.cells, function (cell) {
                  var start = at;
                  at += cell.colSpan;
                  return start;
                });
              };

              // The grid's columns in the groups that are never cut apart: a
              // column alone, or every column a cell spans, so that a heading
              // over several columns, as the carry forward's, is never cut
              // from them, as a knockout's round is never cut. Each group is
              // the columns it holds, from the first.
              var groupsOf = function (table) {
                var ends = [];
                each.call(table.rows, function (row) {
                  var starts = startsOf(row);
                  each.call(row.cells, function (cell, at) {
                    var end = starts[at] + cell.colSpan;
                    ends[starts[at]] = Math.max(ends[starts[at]] || 0, end);
                  });
                });
                var groups = [];
                var column = 0;
                while (column < ends.length) {
                  var end = ends[column];
                  var group = [];
                  for (; column < end; column += 1) {
                    end = Math.max(end, ends[column] || 0);
                    group.push(column);
                  }
                  groups.push(group);
                }
                return groups;
              };

              var cutGrid = function (table, room) {
                if (!isSquare(table)) return;
                // Widths are read from a row with a cell to each column, which
                // the last always is, being a player's.
                var last = table.rows[table.rows.length - 1];
                var widths = Array.prototype.map.call(last.cells, widthOf);
                var groups = groupsOf(table);
                var names = groups[0];
                var rest = groups.slice(1);
                var sum = function (columns) {
                  return columns.reduce(function (total, column) {
                    return total + widths[column];
                  }, 0);
                };
                var runs = runsOf(rest.map(sum), sum(names), room);
                if (runs.length < 2) return;
                var pieces = runs.map(function (run) {
                  var kept = {};
                  names.forEach(function (column) {
                    kept[column] = true;
                  });
                  run.forEach(function (at) {
                    rest[at].forEach(function (column) {
                      kept[column] = true;
                    });
                  });
                  var copy = table.cloneNode(false);
                  each.call(table.children, function (section) {
                    var keptSection = section.cloneNode(false);
                    each.call(section.rows, function (row) {
                      var line = row.cloneNode(false);
                      var starts = startsOf(row);
                      each.call(row.cells, function (cell, at) {
                        if (kept[starts[at]]) line.appendChild(cell.cloneNode(true));
                      });
                      keptSection.appendChild(line);
                    });
                    copy.appendChild(keptSection);
                  });
                  var scroll = document.createElement("div");
                  scroll.className = "block-grid-scroll";
                  scroll.appendChild(copy);
                  return scroll;
                });
                putAfter(table.parentNode, pieces);
              };

              var cutDraw = function (draw, room) {
                var rounds = Array.prototype.slice.call(draw.children);
                var runs = runsOf(rounds.map(widthOf), 0, room);
                if (runs.length < 2) return;
                var pieces = runs.map(function (at) {
                  var copy = draw.cloneNode(false);
                  at.forEach(function (round) {
                    var kept = rounds[round].cloneNode(true);
                    // The whole keeps the names the page's links go to.
                    each.call(kept.querySelectorAll("[id]"), function (named) {
                      named.removeAttribute("id");
                    });
                    kept.removeAttribute("id");
                    copy.appendChild(kept);
                  });
                  return copy;
                });
                putAfter(draw, pieces);
              };

              var putBack = function () {
                made.forEach(function (piece) {
                  piece.remove();
                });
                hidden.forEach(function (whole) {
                  whole.removeAttribute("data-print-split");
                });
                made = [];
                hidden = [];
              };

              window.addEventListener("beforeprint", function () {
                putBack();
                var room = paperWidth();
                each.call(document.querySelectorAll("main table.block-grid"), function (table) {
                  cutGrid(table, room);
                });
                each.call(document.querySelectorAll("main .knockout"), function (draw) {
                  cutDraw(draw, room);
                });
              });
              window.addEventListener("afterprint", putBack);
            })();
          </script>"#;
