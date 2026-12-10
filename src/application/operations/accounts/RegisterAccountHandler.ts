import { Website } from "../../../domain/common/Website.js";
import { Account } from "../../../domain/aggregates/accounts/Account.js";
import { AccountId } from "../../../domain/aggregates/accounts/AccountId.js";
import { EmailAddress } from "../../../domain/aggregates/accounts/value-objects/EmailAddress.js";
import type { AggregateRepository } from "../../common/AggregateRepository.js";
import { accountOf } from "./accountOf.js";
import { CommandHandler } from "../../common/CommandHandler.js";
import type { RequestType } from "../../common/Mediator.js";
import type { LinkPurpose, Links } from "../../services/Links.js";
import type { EmailAddressHasher } from "../../services/EmailAddressHasher.js";
import type { EmailQueue } from "../../services/EmailQueue.js";
import type { EmailsWritten } from "../../services/EmailsWritten.js";
import type { HandledRequests } from "../../services/HandledRequests.js";
import type { ReservesAddress } from "./accountsByAddress.js";
import { RegisterAccount } from "./RegisterAccount.js";
import { AN_HOUR, shiftedBy } from "../../common/moments.js";
import { inboxIsFull } from "./emailsAnHour.js";
import { CONFIRMATION_LINK_WORKS_FOR_HOURS } from "./confirmationLinks.js";

// What registering writes, and what link each carries: the purpose the link is
// made for, or nothing where the email carries none of registering's own. Said
// here, once, rather than worked out from the kind's name where the email is
// queued, so that the next kind added has to say what it carries.
//
// The purpose rather than a yes or no, because the purpose is signed into the
// link and a link made for one thing is refused for another. A kind added with
// only "it has a link" would be given whatever purpose the last one used, and
// the email would point its reader at the wrong page.
const emails: Readonly<Record<Kind, { readonly link?: LinkPurpose }>> = {
  "Email.ConfirmAddress": { link: "confirm-email-address" },
  "Email.ConfirmAddressAgain": { link: "confirm-email-address" },
  "Email.AlreadyRegistered": {},
};

type Kind =
  | "Email.ConfirmAddress"
  | "Email.ConfirmAddressAgain"
  | "Email.AlreadyRegistered";

/**
 * Registering an account.
 *
 * Everything it does happens in one transaction: the account's events, the
 * email queued about them, the record of having written to the account, and
 * the request id that says this registration has been carried out. Either all
 * of it is kept or none is, so an account is never left without its email, nor
 * an email sent about an account that was not recorded.
 *
 * The shape of the work is the same whoever the address belongs to, because
 * the answer must not say: the address is reserved, and one email is queued,
 * whoever holds it. Nothing slow is done for one kind of address and not for
 * another. There is no password here to hash, and no outside service to ask,
 * since the name and the password are asked for with confirming.
 */
export class RegisterAccountHandler extends CommandHandler<
  RegisterAccount,
  void
> {
  readonly handles: RequestType<RegisterAccount> = RegisterAccount;

  constructor(
    private readonly accounts: AggregateRepository<Account, AccountId>,
    private readonly byAddress: ReservesAddress,
    private readonly addresses: EmailAddressHasher,
    private readonly queue: EmailQueue,
    private readonly written: EmailsWritten,
    private readonly handled: HandledRequests,
    private readonly links: Links,
  ) {
    super();
  }

  async handle(command: RegisterAccount): Promise<void> {
    // Claimed before anything is done, so that a retry arriving while the
    // first is still in flight waits on its row and then finds it taken,
    // rather than both of them registering. Remembered as a registration's,
    // so that an id another kind of request claimed is not taken for one: the
    // id is whatever the address the form was sent to says. The address is not
    // in it, because nothing has asked yet whether it is an address, and what
    // is remembered is to stay short. The Rust site writes it the same way.
    const asked = `register-account:${command.requestId}`;
    if (!(await this.handled.claim(asked, command.requestedAt))) {
      return;
    }

    const address = EmailAddress.from(command.emailAddress);

    // The id is minted before the address is reserved, because it is what the
    // reservation is made in the name of: whoever the reservation comes back
    // naming is whoever holds the address, and this registration made the
    // account only if that is the id it just minted.
    const id = AccountId.create();
    const holder = await this.byAddress.reserve(address, id);

    if (holder.equals(id)) {
      await this.registerNew(command, id, address);
      return;
    }
    await this.writeToTheAccount(command, holder);
  }

  // A new account, and the link that confirms it. Nothing is counted against
  // the limit before this, because an account nobody had cannot have been
  // written to; the email is counted after it, so the next registration for
  // the address counts this one.
  private async registerNew(
    command: RegisterAccount,
    id: AccountId,
    address: EmailAddress,
  ): Promise<void> {
    const account = Account.register(
      id,
      address,
      this.addresses.hash(address),
      command.requestedAt,
    );
    await this.accounts.save(account);
    await this.write(command, id, address, "Email.ConfirmAddress");
  }

  // An address somebody already has. Nothing about the account changes, and
  // the only thing that happens is that its owner is written to.
  private async writeToTheAccount(
    command: RegisterAccount,
    id: AccountId,
  ): Promise<void> {
    // The read model found it, so its stream is there.
    const account = await accountOf(this.accounts, id);

    // Counting holds the account until this transaction ends, so registrations
    // arriving at once are counted one after another: side by side, each would
    // count before any had recorded, and all of them would send.
    if (await inboxIsFull(this.written, { account: id }, command.requestedAt))
      return;

    // To the address the account holds, never the one this registration typed:
    // an address differing only in case is the same address, but not every
    // mail host thinks so, and the owner may not read the casing a stranger
    // used.
    await this.write(
      command,
      id,
      account.emailAddress,
      account.confirmed
        ? "Email.AlreadyRegistered"
        : "Email.ConfirmAddressAgain",
    );
  }

  // Queues one email and counts it. A link is made for the kinds that say
  // they carry one; what each kind is made of is the writer's to say.
  private async write(
    command: RegisterAccount,
    account: AccountId,
    to: EmailAddress,
    kind: Kind,
  ): Promise<void> {
    const purpose = emails[kind].link;
    const until = shiftedBy(
      command.requestedAt,
      CONFIRMATION_LINK_WORKS_FOR_HOURS * AN_HOUR,
    );

    await this.queue.queue({
      kind,
      to: to.toString(),
      account,
      language: command.language,
      website: command.website,
      fill:
        purpose === undefined
          ? {}
          : {
              link: this.links.make(
                Website.addressedTo(command.website),
                purpose,
                account,
                until,
              ),
            },
      ...(purpose === undefined ? {} : { linkWorksUntil: until }),
      queuedAt: command.requestedAt,
    });
    await this.written.record({ account }, kind, command.requestedAt);
  }
}
