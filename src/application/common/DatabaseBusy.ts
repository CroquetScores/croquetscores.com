import { Refused } from "../../domain/common/Refused.js";

/** Every reason a connection can be refused for want of one being free. */
export type DatabaseBusyErrorCode = "Database.Busy";

/** How the pool of connections stood when a request gave up waiting. */
export interface PoolStanding {
  /** How many connections the pool holds, in use or not. */
  readonly connections: number;
  /** How many of them are free. */
  readonly free: number;
  /** How many other requests are waiting for one. */
  readonly waiting: number;
}

/**
 * A request waited for a connection to the database and was given none,
 * because every one was in use. The database is there, and answering; the site
 * has more asked of it than it holds connections for. It is said apart from
 * `Database.Unreachable` so that the reader is told to try again shortly and
 * the administrator is not told the database is down, and it carries how the
 * pool stood, which is what tells whoever reads the log whether the limit is
 * too low or something is holding connections.
 */
export class DatabaseBusy extends Refused<DatabaseBusyErrorCode> {
  constructor(
    readonly standing: PoolStanding,
    cause: unknown,
  ) {
    super(
      "Database.Busy",
      "Every connection to the database was in use.",
      cause,
    );
  }
}
