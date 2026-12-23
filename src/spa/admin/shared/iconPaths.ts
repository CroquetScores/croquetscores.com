// The outlines of the pictures drawn as buttons and links in the admin
// (Pencil.tsx, TrashCan.tsx), which draws them as elements. The public pages
// draw the same outlines as markup, from their own copy in
// src/crates/web/src/public/tournaments/commentary.rs, which is kept the same
// by hand. Only the outline, on a 24 by 24 square, so that this file names
// nothing of either and either can take it in; each draws it in the colour of
// the link or button it is in.

export const pencilPath =
  "M3 17.25V21h3.75L17.8 9.94l-3.75-3.75L3 17.25Zm17.7-10.2a1 1 0 0 0 0-1.42l-2.33-2.33a1 1 0 0 0-1.42 0l-1.83 1.83 3.75 3.75 1.83-1.83Z";

export const trashCanPath =
  "M6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12ZM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4Z";

export const printerPath =
  "M19 8H5a3 3 0 0 0-3 3v6h4v4h12v-4h4v-6a3 3 0 0 0-3-3Zm-3 11H8v-5h8v5Zm3-7a1 1 0 1 1 0-2 1 1 0 0 1 0 2ZM18 3H6v4h12V3Z";
