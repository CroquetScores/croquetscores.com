// The request id a form carries in the address it is sent to, so that a form
// sent twice — pressed twice, or gone back to and sent again — is carried out
// once. Every page that mints one takes it back here.
import { randomUUID } from "node:crypto";

// The shape `randomUUID` mints, and no more: a brace or a prefix that a reader
// of UUIDs would take is not one the page made. The Rust site holds it to the
// same shape, so that the two answer alike.
const minted =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** An id made afresh, in the shape a form is given one. */
export const mintRequestId = (): string => randomUUID();

/**
 * The id `given` in the form's address where it is one the page made, and an
 * id of its own otherwise.
 *
 * The address is anybody's to write, and what is carried out is written down
 * against the id. One of any length would be written down at that length, past
 * what the database will keep in a key; and one in the shape of something else
 * the site writes down, such as the link a new password was set with, could be
 * taken for it. An id that is missing, blank, given twice, or in any other
 * shape is nobody's retry, and the request is carried out as one of its own.
 */
export const requestIdFrom = (given: unknown): string =>
  typeof given === "string" && minted.test(given) ? given : mintRequestId();
