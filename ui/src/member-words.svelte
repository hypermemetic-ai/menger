<!-- ACCESS-71: a member in words, in one place — moved here from page-orgs (ACCESS-69) so
     that the permissions page and the users page (users-list) say the same. The directory
     answers a grant an entry (`members.directory`: `member`, `names`, `has_key`, `identity
     { username, email, provider, method }`); a member is its entries grouped by `member`.
     What a component imports from here:

       import { memberLabel, signIn, providerWords, memberKind } from "./member-words.svelte";

     `signIn` names the method in words (WorkOS's `githuboauth`: "GitHub"), the provider beside
     it when it is another name ("GitHub, through WorkOS"); a word it does not know is said as
     the service spelled it. As a component it is one sign-in, said: its `identity` prop is the
     directory's identity as JSON text. -->
<script module>
  export const uses = [];

  export const METHODS = { githuboauth: "GitHub", googleoauth: "Google", microsoftoauth: "Microsoft", appleoauth: "Apple",
    password: "Password", magicauth: "Email code", emailcode: "Email code", emailverification: "Email code",
    sso: "Single sign-on", passkey: "Passkey" };
  export const PROVIDERS = { workos: "WorkOS", auth0: "Auth0", idp: "Plexus IdP" };
  const plain = (word) => String(word).toLowerCase().replace(/[^a-z0-9]/g, "");

  /** A member's heading: its first name, else what it is. */
  export const memberLabel = (member) => member.names?.[0] ?? member.identity?.username ?? member.identity?.email ?? (member.has_key ? "Unnamed key" : "Unnamed member");

  /** A login provider in words: `workos` → WorkOS; another as the service spelled it. */
  export const providerWords = (provider) => (provider ? PROVIDERS[plain(provider)] ?? provider : "");

  /** How a sign-in is said: the method in words, the provider beside it when it is another name. */
  export function howWords(seen) {
    const method = seen?.method ? METHODS[plain(seen.method)] ?? seen.method : "";
    const provider = providerWords(seen?.provider);
    return method && provider && plain(method) !== plain(provider) ? method + ", through " + provider : method || provider;
  }

  /** What the directory said of how `member` signs in — `{ username, email, how }` — or null when it said
   *  nothing. A username that is the member's heading, or the email beside it, is not said twice. */
  export function signIn(member) {
    const seen = member.identity;
    if (!seen) return null;
    const how = howWords(seen);
    const username = seen.username && seen.username !== memberLabel(member) && seen.username !== seen.email ? seen.username : "";
    return username || seen.email || how ? { username, email: seen.email ?? "", how } : null;
  }

  /** What a member is: `key`, `team`, `everyone` or `person`. The directory names a team `Team <name>` and
   *  everyone `Everyone signed in`, and neither signs in, so neither has an identity. */
  export function memberKind(member) {
    if (member.has_key) return "key";
    if (member.identity) return "person";
    const names = member.names ?? [];
    if (names.length === 1 && names[0] === "Everyone signed in") return "everyone";
    if (names.length === 1 && names[0].startsWith("Team ")) return "team";
    return "person";
  }
</script>

<script>
  let { identity = null } = $props();
  const how = $derived.by(() => { try { return howWords(JSON.parse(identity ?? "null")); } catch { return ""; } });
</script>

<span class="member-words" data-field="sign-in">{how}</span>

<style>
  .member-words { color: var(--muted); font-family: var(--font-text); font-size: var(--text-size); }
</style>
