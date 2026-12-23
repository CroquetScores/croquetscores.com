import { useState } from "react";

import { ModalDialog } from "../../../../../../shared/dialogs/ModalDialog.js";
import {
  standardHelp,
  teamsHelp,
} from "../../../../../../shared/help/helpAddress.js";
import { knows, say } from "../../../../../../shared/words.js";
import { type NoteListed, NotePanel } from "./notePanel.js";
import { idInAddress, refusalOf } from "../../../../../../shared/api.js";
import "../../../../../../shared/lists/listed.css";
import { useListed } from "../../../../../../shared/lists/useListed.js";
import { Pencil } from "../../../../../../shared/icons/Pencil.js";
import { TrashCan } from "../../../../../../shared/icons/TrashCan.js";

// The Notes tab (notes_tab.feature): the notes a tournament's managers wrote
// for its readers, the most recently written first, each by its title and
// offering Edit and Delete. Add Note, a note's title and Edit show the note
// panel in place of the list. Delete asks first, since a note deleted is gone
// for good, and a delete refused says why above the list. Whenever the panel
// keeps a note, or a delete is asked for, the list is asked for again.

interface Props {
  /** The tournament's id. */
  readonly tournament: string;
  /** Whether it is played by teams, whose help is a page of its own. */
  readonly playedByTeams: boolean;
}

export const NotesTab = ({
  tournament,
  playedByTeams,
}: Props): React.JSX.Element => {
  const [acting, setActing] = useState(false);
  // What the panel is shown for: to add, or to edit a note, or nothing, when
  // the list is shown instead.
  const [writing, setWriting] = useState<"adding" | NoteListed | undefined>();
  // The note a manager is asked about before it is deleted.
  const [deleting, setDeleting] = useState<NoteListed | undefined>();
  // What the tournament refused of the last delete, by its code.
  const [refused, setRefused] = useState<string | undefined>();
  const at = `/api/v1/tournaments/${idInAddress(tournament)}/notes`;

  const { listed, asking, answered, askAgain } = useListed<NoteListed>(
    at,
    "notes",
  );

  // The panel shown to add or to edit a note, and a delete refused before it
  // no longer said, since what the reader does now is something else.
  const write = (what: "adding" | NoteListed): void => {
    setRefused(undefined);
    setWriting(what);
  };

  // Asked again whether or not it was done, since the list is to say what the
  // notes are now; and where it was refused, why.
  const remove = async (note: NoteListed): Promise<void> => {
    setActing(true);
    setRefused(undefined);
    try {
      const response = await fetch(`${at}/${idInAddress(note.id)}/delete`, {
        method: "POST",
      });
      if (!response.ok) {
        setRefused(await refusalOf(response));
      }
    } catch {
      setRefused("Unknown");
    } finally {
      askAgain();
      setActing(false);
    }
  };

  const row = (note: NoteListed): React.JSX.Element => (
    <li key={note.id} className="listed-item">
      <span className="listed-who">
        {/* A title is the manager's own words, shown as the characters they
            are: React writes it as text, so no Markdown in it is drawn. */}
        <button
          type="button"
          className="listed-name"
          title={say("admin.hover.notes.edit")}
          onClick={() => {
            write(note);
          }}
        >
          {note.title}
        </button>
      </span>
      <span className="listed-options">
        {/* Edit before Delete, so that putting a note right is offered ahead
            of doing away with it. */}
        <button
          type="button"
          className="button"
          data-action="edit"
          title={say("admin.hover.notes.edit")}
          aria-label={say("admin.notes.edit")}
          onClick={() => {
            write(note);
          }}
        >
          <Pencil />
        </button>
        <button
          type="button"
          className="button"
          data-action="delete"
          title={say("admin.hover.notes.delete")}
          aria-label={say("admin.notes.delete")}
          onClick={() => {
            setDeleting(note);
          }}
        >
          <TrashCan />
        </button>
      </span>
    </li>
  );

  return (
    <section
      className="stack notes-tab"
      aria-busy={acting || answered !== asking}
    >
      {writing === undefined ? (
        <>
          {/* Above the list rather than beneath it, where a long one would push
          it off a phone's screen. */}
          <p>
            <button
              type="button"
              className="button"
              title={say("admin.hover.notes.add")}
              onClick={() => {
                write("adding");
              }}
            >
              {say("admin.notes.add")}
            </button>
          </p>
          {refused === undefined ? null : (
            <p className="listed-refused" data-refused={refused}>
              {say(knows(refused) ? refused : "admin.notes.otherwise")}
            </p>
          )}
          {listed === undefined ? null : listed.length === 0 ? (
            <p className="listed-none">{say("admin.notes.none")}</p>
          ) : (
            <ul className="listed" data-listed="in-use">
              {listed.map(row)}
            </ul>
          )}
        </>
      ) : (
        <NotePanel
          tournament={tournament}
          note={writing === "adding" ? undefined : writing}
          kept={askAgain}
          close={() => {
            setWriting(undefined);
          }}
        />
      )}
      {deleting === undefined ? null : (
        <ModalDialog
          help={(playedByTeams ? teamsHelp : standardHelp)(
            "notes",
            "deleting-a-note",
          )}
          title={say("admin.notes.deleteTitle")}
          action={say("admin.notes.delete")}
          hover={say("admin.hover.notes.delete")}
          act={() => {
            const note = deleting;
            setDeleting(undefined);
            void remove(note);
          }}
          cancel={() => {
            setDeleting(undefined);
          }}
        >
          <p>{say("admin.notes.deleteQuestion", { title: deleting.title })}</p>
          <p>{say("admin.notes.delete.explanation")}</p>
        </ModalDialog>
      )}
    </section>
  );
};
