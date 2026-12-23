// A row of a list dragged into another place by a handle, with a mouse, a
// finger or a pen alike ({competition_slug}/view/tabs/players/). Pointer Events give
// one path for all three; the HTML drag and drop API was not used, since some
// mobile browsers do not fire it for a finger, and the picture it drags cannot
// be drawn the same way everywhere.
//
// Only the handle starts a drag, since the rest of a row is pressed for what
// it offers and, on a phone, swiped to scroll the page. It is written apart
// from any one tab, since the tournament's Players tab, a team's players and
// the Competitions tab put rows in order with Up and Down too.

import { useCallback, useEffect, useRef, useState } from "react";

/** What is being dragged, as the list is drawn while it is. */
interface Drawn {
  /** The row's index among those that can be dragged. */
  readonly from: number;
  /** The index it would be put at, were it let go now. */
  readonly to: number;
  /** How far it has been moved, in pixels down the page. */
  readonly moved: number;
  /** Its height, which is how far the rows it passes move aside. */
  readonly height: number;
}

/** What a press on a handle knows, kept between the events that follow it. */
interface Held {
  readonly from: number;
  readonly pointer: number;
  readonly handle: HTMLElement;
  /** Where it was pressed, measured down the page rather than the window. */
  readonly pressedAt: number;
  /** The middle of each row, measured down the page, when it was pressed. */
  readonly middles: readonly number[];
  readonly height: number;
  /** Where the pointer is in the window, for scrolling near its edges. */
  at: number;
  lifted: boolean;
  to: number;
}

// Moved less than this, a press is a press and not a drag, so that a hand
// that shakes does not move anybody.
const LIFT = 4;
// Held this near the top or bottom of the window, the page scrolls, so that a
// row can be dragged further than one screen of a phone.
const EDGE = 40;
const SCROLL = 8;
const SCROLL_EVERY = 16;

// How long the rows passed take to slide aside.
const SLIDE = "transform 150ms ease";

/**
 * Lets the rows of the list `list` holds be dragged into another place. Each
 * of its children is a row, in the order given to `handle` and `style`, and
 * `put` is told the index a row was let go at, only where that is not the
 * index it began at. `rows` names the rows in their order: a drag under way
 * when they change is given up, since the indexes it holds would name other
 * rows. Nothing can be dragged while `ready` is false, as while a move is
 * still being made, so that the next is worked out from the list as it is.
 */
export const useDragToPlace = (
  list: React.RefObject<HTMLElement | null>,
  rows: string,
  ready: boolean,
  put: (from: number, to: number) => void,
): {
  /** What the handle of the row at `index` is given to start a drag. */
  readonly handle: (index: number) => React.HTMLAttributes<HTMLElement>;
  /** How the row at `index` is drawn while a row is dragged. */
  readonly style: (index: number) => React.CSSProperties | undefined;
  /** Whether the row at `index` is the one being dragged. */
  readonly dragging: (index: number) => boolean;
} => {
  const [drawn, setDrawn] = useState<Drawn | undefined>();
  const held = useRef<Held | undefined>(undefined);
  const scrolling = useRef<number | undefined>(undefined);
  // Read by the handlers rather than closed over, so that a drag let go after
  // the list was drawn again tells the latest `put`.
  const putLatest = useRef(put);
  const readyLatest = useRef(ready);
  useEffect(() => {
    putLatest.current = put;
    readyLatest.current = ready;
  }, [put, ready]);

  const stop = useCallback((): void => {
    const was = held.current;
    held.current = undefined;
    if (scrolling.current !== undefined) {
      window.clearInterval(scrolling.current);
      scrolling.current = undefined;
    }
    if (was?.handle.hasPointerCapture(was.pointer) === true) {
      was.handle.releasePointerCapture(was.pointer);
    }
    setDrawn(undefined);
  }, []);

  // Where the row would go: past each other row whose middle its own middle
  // has reached, up or down, so that a row let go with its middle on another's
  // takes that one's place.
  const follow = (): void => {
    const now = held.current;
    if (now === undefined) return;
    const moved = now.at + window.scrollY - now.pressedAt;
    if (!now.lifted && Math.abs(moved) < LIFT) return;
    now.lifted = true;
    const middle = (now.middles[now.from] ?? 0) + moved;
    now.to =
      now.from -
      now.middles.filter((other, index) => index < now.from && other >= middle)
        .length +
      now.middles.filter((other, index) => index > now.from && other <= middle)
        .length;
    setDrawn({
      from: now.from,
      to: now.to,
      moved,
      height: now.height,
    });
  };

  // Given up with Escape: nothing is sent and the row goes back.
  useEffect(() => {
    const escaped = (event: KeyboardEvent): void => {
      if (event.key === "Escape" && held.current !== undefined) stop();
    };
    window.addEventListener("keydown", escaped);
    return () => {
      window.removeEventListener("keydown", escaped);
      stop();
    };
  }, [stop]);

  // The rows changed under the drag, as when the list asked for again comes
  // back: what it was dragging may now be somewhere else, or gone.
  useEffect(() => {
    stop();
  }, [rows, stop]);

  const handle = (index: number): React.HTMLAttributes<HTMLElement> => ({
    onPointerDown: (event) => {
      // The main button of a mouse alone; a finger and a pen have only one.
      if (event.pointerType === "mouse" && event.button !== 0) return;
      if (
        held.current !== undefined ||
        list.current === null ||
        !readyLatest.current
      ) {
        return;
      }
      // Not the start of selecting the text it is pressed beside.
      event.preventDefault();
      const rows = [...list.current.children].map((row) =>
        row.getBoundingClientRect(),
      );
      const row = rows[index];
      if (row === undefined) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      held.current = {
        from: index,
        pointer: event.pointerId,
        handle: event.currentTarget,
        pressedAt: event.clientY + window.scrollY,
        middles: rows.map(
          ({ top, height }) => top + height / 2 + window.scrollY,
        ),
        height: row.height,
        at: event.clientY,
        lifted: false,
        to: index,
      };
      scrolling.current = window.setInterval(() => {
        const now = held.current;
        if (now?.lifted !== true) return;
        const by =
          now.at < EDGE
            ? -SCROLL
            : now.at > window.innerHeight - EDGE
              ? SCROLL
              : 0;
        if (by === 0) return;
        window.scrollBy(0, by);
        follow();
      }, SCROLL_EVERY);
    },
    onPointerMove: (event) => {
      const now = held.current;
      if (now?.pointer !== event.pointerId) return;
      now.at = event.clientY;
      follow();
    },
    onPointerUp: (event) => {
      const now = held.current;
      if (now?.pointer !== event.pointerId) return;
      stop();
      // Let go where it began is no move at all, so nothing is sent.
      if (now.lifted && now.to !== now.from) {
        putLatest.current(now.from, now.to);
      }
    },
    // Taken away by the browser, as by a call coming in: as Escape.
    onPointerCancel: (event) => {
      if (held.current?.pointer === event.pointerId) stop();
    },
    // The handle let go of the pointer without its being lifted, as when the
    // handle is taken off the page: nothing else would end the drag.
    onLostPointerCapture: (event) => {
      if (held.current?.pointer === event.pointerId) stop();
    },
  });

  // The rows passed slide aside while a row is held, and not once it is let
  // go, when the list is drawn in its new order at once: sliding then would
  // carry them from where they were held to a place a row away from it.
  const slide = window.matchMedia("(prefers-reduced-motion: reduce)").matches
    ? {}
    : { transition: SLIDE };

  const style = (index: number): React.CSSProperties | undefined => {
    if (drawn === undefined) return undefined;
    const { from, to, moved, height } = drawn;
    if (index === from) {
      return { transform: `translateY(${String(moved)}px)` };
    }
    // The rows it has passed move aside, into the room it left.
    if (from < to && index > from && index <= to) {
      return { ...slide, transform: `translateY(${String(-height)}px)` };
    }
    if (to < from && index >= to && index < from) {
      return { ...slide, transform: `translateY(${String(height)}px)` };
    }
    return slide;
  };

  return {
    handle,
    style,
    dragging: (index) => drawn?.from === index,
  };
};
