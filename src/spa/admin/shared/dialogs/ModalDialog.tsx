import { type ReactNode, useEffect, useId, useRef } from "react";

import { HelpLink } from "../help/HelpLink.js";
import { say } from "../words.js";
import "./modalDialog.css";

// A modal dialog (docs/STYLE.md §5c): over the page it was opened from, with
// nothing outside it that can be pressed or reached by the keyboard, a Cancel
// button of its own, and no address. It is a <dialog> opened with showModal(),
// so that the browser makes the page beneath unreachable and closes it on
// Escape, rather than scripting of the admin's own that could get either
// wrong. It is drawn as a dialog is: its title, what it says, and its buttons
// stacked, the one that does what it is for first and Cancel last. One that
// only tells the reader something has its one button alone, and Escape does
// what that does.

interface Props {
  readonly title: string;
  readonly children: ReactNode;
  /** The words on the button that does what the dialog is for. */
  readonly action: string;
  /** What the button that does that says, when it is pointed at. */
  readonly hover: string;
  readonly act: () => void;
  /** Closing it by Cancel or Escape, which keeps nothing. */
  readonly cancel: () => void;
  /**
   * A second thing the dialog can do, as a button after the first and before
   * Cancel, where there are two ways to do what it is for and neither is the
   * other with something added on. Enter does the first, as it does without
   * this.
   */
  readonly alternative?: {
    readonly action: string;
    readonly hover: string;
    readonly act: () => void;
  };
  /** Whether what the first button does is still being done. */
  readonly busy?: boolean;
  /**
   * Whether the first button can be pressed: not while what it needs has not
   * been written, so that it is not sent to be refused.
   */
  readonly ready?: boolean;
  /** Whether the one button is all it has, with no Cancel. */
  readonly alone?: boolean;
  /** Whether it is as wide as the window less the gutter, not a form's width. */
  readonly wide?: boolean;
  /**
   * Where the help for this dialog is, when it has some: a help icon in the
   * title bar leads there, in another tab so that what was typed stays.
   */
  readonly help?: string;
}

export const ModalDialog = ({
  title,
  children,
  action,
  hover,
  act,
  cancel,
  alternative,
  busy,
  ready = true,
  alone = false,
  wide = false,
  help,
}: Props): React.JSX.Element => {
  const dialog = useRef<HTMLDialogElement>(null);
  // Its own, since one dialog can be open over another.
  const titled = useId();

  useEffect(() => {
    const opened = dialog.current;
    // Whatever opened it has the focus now, and has it back once it closes,
    // so that the reader is where they were.
    const opener =
      document.activeElement instanceof HTMLElement
        ? document.activeElement
        : undefined;
    opened?.showModal();
    return () => {
      opened?.close();
      opener?.focus();
    };
  }, []);

  return (
    <dialog
      className={
        wide ? "modal-dialog modal-dialog-wide dialog" : "modal-dialog dialog"
      }
      ref={dialog}
      aria-labelledby={titled}
      onKeyDown={(event) => {
        // The keyboard goes round what the dialog has to press and nowhere
        // else: a browser would otherwise take it from the last out to its own
        // address bar, which is outside the dialog.
        if (event.key !== "Tab") return;
        const pressable = [
          ...(dialog.current?.querySelectorAll<HTMLElement>(
            "input, select, textarea, button, a[href]",
          ) ?? []),
        ].filter((element) => !element.hasAttribute("disabled"));
        const first = pressable[0];
        const last = pressable.at(-1);
        if (event.shiftKey && document.activeElement === first) {
          event.preventDefault();
          last?.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
          event.preventDefault();
          first?.focus();
        }
      }}
      onCancel={(event) => {
        // Escape does what Cancel does, and the page says it is closed rather
        // than the browser alone.
        event.preventDefault();
        if (alone) act();
        else cancel();
      }}
    >
      <h2
        className={
          help === undefined
            ? "dialog-title"
            : "dialog-title dialog-title-with-help"
        }
        id={titled}
      >
        {title}
      </h2>
      {/* A form, so that Enter in a field does what the first button does. */}
      <form
        className="dialog-form"
        noValidate
        aria-busy={busy === true}
        onSubmit={(event) => {
          event.preventDefault();
          if (ready) act();
        }}
      >
        <div className="dialog-content stack">{children}</div>
        <div className="dialog-buttons">
          {/* One that only tells sends nothing, so its button only closes it. */}
          {alone ? (
            <button
              className="button button-submit"
              type="button"
              title={hover}
              onClick={act}
            >
              {action}
            </button>
          ) : (
            <button
              className="button button-submit"
              type="submit"
              title={hover}
              disabled={!ready}
            >
              {action}
            </button>
          )}
          {alone || alternative === undefined ? null : (
            <button
              className="button button-submit"
              type="button"
              title={alternative.hover}
              onClick={alternative.act}
            >
              {alternative.action}
            </button>
          )}
          {alone ? null : (
            <button
              className="button"
              type="button"
              title={say("admin.hover.modal.cancel")}
              onClick={cancel}
            >
              {say("admin.modal.cancel")}
            </button>
          )}
        </div>
      </form>
      {/* After the form, so that the keyboard begins in the form and not on
          the help; drawn in the title bar by its style. */}
      {help === undefined ? null : <HelpLink to={help} />}
    </dialog>
  );
};
