import { say } from "../shared/words.js";

// The section bar of the administrator's pages (administrator_sections.feature):
// back to the tournaments, and on to the accounts, to the page where the
// world ranking players are imported, to the documents the import refused,
// to the server's log, and to the page where database access is seen and set,
// and to the tournaments played in countries the world rankings do not list,
// to the limits of the keys apps act with, and last to the page where players
// are anonymised.
// Tournaments is never marked
// here, since the tournaments are not one of the administrator's pages; and
// the administrator's pages at /admin/administrator itself are neither
// section, so nothing is marked there.
//
// Its links are plain links, which the admin follows in place as it does
// every link to one of its pages (App.tsx).

interface Props {
  /** The section being read, if the page is one of them. */
  readonly reading?:
    | "accounts"
    | "world-rankings"
    | "logs"
    | "database-status"
    | "countries"
    | "api-keys"
    | "anonymise"
    | undefined;
}

export const AdministratorSections = ({
  reading,
}: Props): React.JSX.Element => (
  <nav
    className="site-sections"
    aria-label={say("admin.administrator.sections.label")}
  >
    <div className="page">
      <ul>
        <li>
          {/* /admin/ rather than /admin, which is only sent on to it. */}
          <a href="/admin/">
            {say("admin.administrator.sections.tournaments")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/accounts"
            aria-current={reading === "accounts" ? "page" : undefined}
          >
            {say("admin.administrator.sections.accounts")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/import-world-ranking-players"
            aria-current={reading === "world-rankings" ? "page" : undefined}
          >
            {say("admin.administrator.sections.worldRankings")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/logs"
            aria-current={reading === "logs" ? "page" : undefined}
          >
            {say("admin.administrator.sections.logs")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/database-status"
            aria-current={reading === "database-status" ? "page" : undefined}
          >
            {say("admin.administrator.sections.databaseStatus")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/countries"
            aria-current={reading === "countries" ? "page" : undefined}
          >
            {say("admin.administrator.sections.countries")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/api-keys"
            aria-current={reading === "api-keys" ? "page" : undefined}
          >
            {say("admin.administrator.sections.apiKeys")}
          </a>
        </li>
        <li>
          <a
            href="/admin/administrator/anonymise-player"
            aria-current={reading === "anonymise" ? "page" : undefined}
          >
            {say("admin.administrator.sections.anonymise")}
          </a>
        </li>
      </ul>
    </div>
  </nav>
);
