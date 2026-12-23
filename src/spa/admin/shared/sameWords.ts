// Capital letters and spaces round a name are not worth a refusal in a name
// that is typed. The admin's form that is typed into says so with this rule,
// and the site reads an address with the same rule, written again
// (src/crates/web/src/public/accounts/api_keys.rs), kept the same by hand.
export const sameWords = (one: string, other: string): boolean =>
  one.trim().toLowerCase() === other.trim().toLowerCase();
