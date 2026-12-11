<!-- SURFACE-10: the sheet — every component of ui/src, in every state it
     has, in both schemes, at #/sheet (svelte/1). Each is placed by its bound
     mark (FRAME-29: `plexus-ui:<name>`, whatever its profile), with props
     from the seeded tickets: the ticket is `#/sheet/:id`'s, else the first
     `tickets.list { limit: 1 }` answers. Two columns, the theme's wrappers
     `data-plexus-theme="light"` and `"dark"`, side by side; in each, a
     component under a heading naming it, its states as tiles:
       plain     — as it is;
       hover, focus, selected, checked, disabled — held without the pointer:
                   the sheet marks the tile's first row and first control
                   (never a bound mark, `[data-slot]`; a component that holds
                   another element names it, HOLDS) `data-sheet="<state>"`,
                   and each component's sheet draws
                   `[data-sheet~=<state>]` as its `:hover`, `:focus-visible`,
                   selected, pressed or `:disabled` (APP-114's aliases);
       loading   — the mark's `data-sheet="loading"` (the prop `sheet`),
                   which the component draws as its skeleton;
       empty, refused — real answers: a filter no ticket matches, a filter
                   the language refuses, a ticket that is not there.
     A component with no state shows as it is. The layouts and the pages
     are drawn small. A store with no ticket the reader can see says so. -->
<script module>
  export const uses = ["tickets.list"];
</script>

<script>
  import { live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte";
  import ComponentInventory from "plexus-ui:component-inventory";
  import AppNavigation from "plexus-ui:app-navigation";
  import AppTop from "plexus-ui:app-top";
  import BoardFrame from "plexus-ui:board-frame";
  import BoardLayoutSv from "plexus-ui:board-layout-sv";
  import BoardRowsSv from "plexus-ui:board-rows-sv";
  import BulkBar from "plexus-ui:bulk-bar";
  import FilterLineSv from "plexus-ui:filter-line-sv";
  import FilterChips from "plexus-ui:filter-chips";
  import FiltersSaved from "plexus-ui:filters-saved";
  import HelloList from "plexus-ui:hello-list";
  import JumpPaletteSv from "plexus-ui:jump-palette-sv";
  import KeysGlobal from "plexus-ui:keys-global";
  import ImageZoom from "plexus-ui:image-zoom";
  import TicketMenu from "plexus-ui:ticket-menu";
  import KeysHelp from "plexus-ui:keys-help";
  import NoteQuick from "plexus-ui:note-quick";
  import NavChildrenSv from "plexus-ui:nav-children-sv";
  import NavCounts from "plexus-ui:nav-counts";
  import NavFacets from "plexus-ui:nav-facets";
  import NavFlatSv from "plexus-ui:nav-flat-sv";
  import NavGroupSv from "plexus-ui:nav-group-sv";
  import NavRowSv from "plexus-ui:nav-row-sv";
  import NavTreeSv from "plexus-ui:nav-tree-sv";
  import OrgsList from "plexus-ui:orgs-list";
  import PageActions from "plexus-ui:page-actions";
  import PageBlockers from "plexus-ui:page-blockers";
  import PageBulk from "plexus-ui:page-bulk";
  import PageCounts from "plexus-ui:page-counts";
  import PageEdit from "plexus-ui:page-edit";
  import PageFacets from "plexus-ui:page-facets";
  import PageFilters from "plexus-ui:page-filters";
  import PageNew from "plexus-ui:page-new";
  import PageOrgs from "plexus-ui:page-orgs";
  // ACCESS-71: the users page, its list and the words for a member it shares with page-orgs.
  import PageUsers from "plexus-ui:page-users";
  import UsersList from "plexus-ui:users-list";
  import MemberWords from "plexus-ui:member-words";
  // ACCESS-77: View as, and the band across a tab opened as a member.
  import ViewAs from "plexus-ui:view-as";
  import ViewAsBanner from "plexus-ui:view-as-banner";
  import ViewNotice from "plexus-ui:view-notice";
  import ViewsRecord from "plexus-ui:views-record";
  import AuditLog from "plexus-ui:audit-log";
  import MemberViews from "plexus-ui:member-views";
  // ACCESS-74: the grant editor both member pages open.
  import GrantEditor from "plexus-ui:grant-editor";
  import AgentConnect from "plexus-ui:agent-connect";
  // ACCESS-67: asking an organization for a role, and an admin deciding on it.
  import AccessRequests from "plexus-ui:access-requests";
  import AccessAsk from "plexus-ui:access-ask";
  import PageList from "plexus-ui:page-list";
  import WaitingNote from "plexus-ui:waiting-note";
  import StartHere from "plexus-ui:start-here";
  // V2-31: the quota pages.
  import PageQuota from "plexus-ui:page-quota";
  import PageUsage from "plexus-ui:page-usage";
  import PageViews from "plexus-ui:page-views";
  import PageAudit from "plexus-ui:page-audit";
  import QuotaTable from "plexus-ui:quota-table";
  import OpenUploads from "plexus-ui:open-uploads";
  import QuotaUsage from "plexus-ui:quota-usage";
  // V2-68: the whole system's, on #/usage for an admin of *.
  import QuotaTotal from "plexus-ui:quota-total";
  // V2-70: consumption over time.
  import QuotaHistory from "plexus-ui:quota-history";
  import PageReady from "plexus-ui:page-ready";
  // APP-118: the Gantt chart and its page.
  import GanttChart from "plexus-ui:gantt-chart";
  import PageGantt from "plexus-ui:page-gantt";
  import PageComponents from "plexus-ui:page-components";
  import AgentFollow from "plexus-ui:agent-follow";
  import StudioOpen from "plexus-ui:studio-open";
  import PageStudio from "plexus-ui:page-studio";
  import PageReleases from "plexus-ui:page-releases";
  // EDITOR-32: every kept file, and where it is used.
  import PageMedia from "plexus-ui:page-media";
  import PageShared from "plexus-ui:page-shared";
  import SharedThing from "plexus-ui:shared-thing";
  import PageSearch from "plexus-ui:page-search";
  import PageShell from "plexus-ui:page-shell";
  import PageTicket from "plexus-ui:page-ticket";
  import PageWaves from "plexus-ui:page-waves";
  import SearchPage from "plexus-ui:search-page";
  import TicketActions from "plexus-ui:ticket-actions";
  import TicketBody from "plexus-ui:ticket-body";
  import TicketView from "plexus-ui:ticket-view";
  import MermaidDiagram from "plexus-ui:mermaid-diagram";
  import CodeCard from "plexus-ui:code-card";
  import MMockup from "plexus-ui:m-mockup";
  import MLive from "plexus-ui:m-live";
  import MPage from "plexus-ui:m-page";
  import MDetails from "plexus-ui:m-details";
  import TagComponents from "plexus-ui:tag-components";
  import TicketPills from "plexus-ui:ticket-pills";
  import ComponentDef from "plexus-ui:component-def";
  import CodePaint from "plexus-ui:code-paint";
  import CodeRust from "plexus-ui:code-rust";
  import CodeJavascript from "plexus-ui:code-javascript";
  import CodePython from "plexus-ui:code-python";
  import CodeJson from "plexus-ui:code-json";
  import CodeYaml from "plexus-ui:code-yaml";
  import CodeGo from "plexus-ui:code-go";
  import CodeHtml from "plexus-ui:code-html";
  import CodeCss from "plexus-ui:code-css";
  import CodeLegacy from "plexus-ui:code-legacy";
  // CODE-3: a repository in a body, its parts, and its page.
  import CodeIde from "plexus-ui:code-ide";
  import CodeIdeTree from "plexus-ui:code-ide-tree";
  import CodeIdeTabs from "plexus-ui:code-ide-tabs";
  import CodeIdeView from "plexus-ui:code-ide-view";
  import CodeIdeFollow from "plexus-ui:code-ide-follow";
  import CodeIdeKept from "plexus-ui:code-ide-kept";
  import FlowTrace from "plexus-ui:flow-trace";
  import PageCode from "plexus-ui:page-code";
  // LAYERS-20: the kiln in a worker — its component, and its generated part (a module with no view).
  import KilnLive from "plexus-ui:kiln-live";
  import MengerTile from "plexus-ui:menger-tile";
  import HeldKinds from "plexus-ui:held-kinds";
  import KilnActivation from "plexus-ui:kiln-activation";
  import TicketChipSv from "plexus-ui:ticket-chip-sv";
  import TicketLinks from "plexus-ui:ticket-links";
  import PageT from "plexus-ui:page-t";
  import PageTKey from "plexus-ui:page-t-key";
  import PageNamed from "plexus-ui:page-named";
  import TicketByName from "plexus-ui:ticket-by-name";
  import TicketCollision from "plexus-ui:ticket-collision";
  import TicketCommits from "plexus-ui:ticket-commits";
  import TicketCreate from "plexus-ui:ticket-create";
  import TicketEdit from "plexus-ui:ticket-edit";
  import TweetWriter from "plexus-ui:tweet-writer";
  import ImagePick from "plexus-ui:image-pick";
  import SpecOutline from "plexus-ui:spec-outline";
  import SpecTasks from "plexus-ui:spec-tasks";
  import TagSource from "plexus-ui:tag-source";
  import EditorBody from "plexus-ui:editor-body";
  import NoteMargin from "plexus-ui:note-margin";
  import NoteSlot from "plexus-ui:note-slot";
  import MediaDraw from "plexus-ui:media-draw";
  import MediaPicker from "plexus-ui:media-picker";
  import TarExplorer from "plexus-ui:tar-explorer";
  import ShareControl from "plexus-ui:share-control";
  import MediaIngest from "plexus-ui:media-ingest";
  import EditorScreen from "plexus-ui:editor-screen";
  import PageEditor from "plexus-ui:page-editor";
  import TicketHead from "plexus-ui:ticket-head";
  import TicketHistory from "plexus-ui:ticket-history";
  import SearchSelect from "plexus-ui:search-select";
  import ThemePicker from "plexus-ui:theme-picker";
  import TicketPicker from "plexus-ui:ticket-picker";
  import TicketRelations from "plexus-ui:ticket-relations";
  import TicketRevisions from "plexus-ui:ticket-revisions";
  import RevisionLabel from "plexus-ui:revision-label";
  import TicketQuestions from "plexus-ui:ticket-questions";
  import EditorPlace from "plexus-ui:editor-place";
  import NoteFoldMenu from "plexus-ui:note-fold-menu";
  import TicketFamily from "plexus-ui:ticket-family";
  import QueuePage from "plexus-ui:queue-page";
  import PageQueue from "plexus-ui:page-queue";
  import ThreadConversation from "plexus-ui:thread-conversation";
  import PageThreads from "plexus-ui:page-threads";
  import NoteDiscussionIndex from "plexus-ui:note-discussion-index";
  import CommentPin from "plexus-ui:comment-pin";
  import IframeBrowser from "plexus-ui:iframe-browser";
  import LegacyBrowser from "plexus-ui:browser-in-browser";
  import WasmBrowser from "plexus-ui:wasm-browser";
  import BrowserSession from "plexus-ui:browser-session";
  import CanvasContent from "plexus-ui:canvas-content";
  import CommentSource from "plexus-ui:comment-source";
  import CommentComposer from "plexus-ui:comment-composer";
  import CommentWords from "plexus-ui:comment-words";
  import TicketSubtasks from "plexus-ui:ticket-subtasks";
  import UiVersions from "plexus-ui:ui-versions";
  import UiVariants from "plexus-ui:ui-variants";
  import WorkBlocker from "plexus-ui:work-blocker";
  import WorkBlockers from "plexus-ui:work-blockers";
  import WorkReady from "plexus-ui:work-ready";
  import WorkReadyRow from "plexus-ui:work-ready-row";
  import WorkWaves from "plexus-ui:work-waves";
  // APP-120…142: the frame the app's pages are drawn in, the watchers app-top carries, a body's one renderer and
  // its parts, a note's canvas and marker, and a chat's thread; ACCESS-75: the mockup studio.
  import AppFrame from "plexus-ui:app-frame";
  import ErrorCopy from "plexus-ui:error-copy";
  import FaultWatch from "plexus-ui:fault-watch";
  import MotionWatch from "plexus-ui:motion-watch";
  import BodyRenderer from "plexus-ui:body-renderer";
  import BodyContent from "plexus-ui:body-content";
  import BodyBlocks from "plexus-ui:body-blocks";
  import QuestionCard from "plexus-ui:question-card";
  import MessageArtifact from "plexus-ui:message-artifact";
  import ImageViewer from "plexus-ui:image-viewer";
  import ConfirmContent from "plexus-ui:confirm-content";
  import CommentFiles from "plexus-ui:comment-files";
  import PageCommentMarks from "plexus-ui:page-comment-marks";
  import CommentThread from "plexus-ui:comment-thread";
  import LiveCanvas from "plexus-ui:live-canvas";
  import NoteMarker from "plexus-ui:note-marker";
  import MockupStudio from "plexus-ui:mockup-studio";

  let { id = null } = $props();

  // The ticket the parts are drawn for: the route's, else the first the store lists.
  const first = live({ snapshot: "tickets.list", params: { limit: 1, summary: true, fields: ["id"] }, key: "id" });
  const tid = $derived(id ?? first.rows.find((r) => r.id)?.id ?? null);

  const EMPTY = "status Ready and status Draft"; // a filter no ticket answers
  const REFUSED = "status Nope"; // a filter the language refuses
  const NONE = "ZZZZ-999999"; // a ticket that is not there

  // The held states, and what of a tile the sheet marks for each: the first
  // of every kind of row and control in it.
  // CODE-3: code-ide-tree's tree, as code-ide makes it from code.tree.
  const CODE_TREE = { truncated: false, kids: {
    "": [{ path: "src", name: "src", kind: "dir", bytes: 0 }, { path: "ui", name: "ui", kind: "dir", bytes: 0 }, { path: "Cargo.toml", name: "Cargo.toml", kind: "file", bytes: 40 }, { path: "README.md", name: "README.md", kind: "file", bytes: 30 }],
    src: [{ path: "src/cones.rs", name: "cones.rs", kind: "file", bytes: 400 }, { path: "src/lib.rs", name: "lib.rs", kind: "file", bytes: 40 }, { path: "src/log.rs", name: "log.rs", kind: "file", bytes: 120 }],
    ui: [{ path: "ui/routes.json", name: "routes.json", kind: "file", bytes: 30 }],
  } };
  // LAYERS-35: flow-trace's hops, as tag-source hands a tag's children: two lanes, one hop both reach.
  const hop = (lane, at, label, ms, text, same) => ({ tag: "flow-step", attrs: [["lane", lane], ["at", at], ["label", label], ["ms", ms], ...(same ? [["same", same]] : [])], text });
  const FLOW = [
    hop("person", "person", "presses Fire", "0", "presses the button named Fire"),
    hop("person", "component", "fire(6)", "1.5", "the panel calls fire\n\n{\"cone\":6}", "fire"),
    hop("agent", "agent", "kiln.act", "0", "asks the server to fire it"),
    hop("agent", "surface", "finds the button", "3", "the surface finds the button"),
    hop("agent", "component", "fire(6)", "4", "the panel calls fire\n\n{\"cone\":6}", "fire"),
  ];
  const HOLD = {
    hover: ["[data-id]", "a[href]", "button:not([disabled])", "input", "select", "[role=option]", "[role=button]", "li", "summary", "label"],
    focus: ["[data-id]", "a[href]", "button:not([disabled])", "input", "select", "textarea", "[role=option]", "[tabindex]", "summary"],
    selected: ["[data-id]", "[role=option]", "li", "a[href]", "[aria-pressed]"],
    checked: ["[data-id]", "[aria-pressed]", "[aria-checked]", "input[type=checkbox]", "[role=radio]", "button"],
    disabled: ["button", "input", "select", "textarea"],
  };

  // Each component: its group, its props for a ticket, the states it draws
  // (its sheet's held ones — tests/apart.rs holds each to its alias — then
  // what props or the loading mark give), and whether it is drawn small.
  const F = (t) => ({});
  const ID = (t) => ({ id: t });
  const fil = { empty: { filter: EMPTY }, refused: { filter: REFUSED } };
  const gone = { empty: { id: NONE } };
  // The palettes' held rows: the second hit, hovered or selected — never
  // the first, which the palette selects itself.
  const HITS = { hover: ["li:nth-child(2) > .palette-hit"], focus: [".palette-input"], selected: ["li:nth-child(2) > .palette-hit"] };
  // V2-20: every kind of question in every state, and a queue with every
  // urgency and a snooze: the sheet's own rows, so a store that asks nothing
  // still shows them.
  const Q = (id, kind, state, more = {}) => ({ id, kind, state, question: `A ${kind} question, ${state}?`, options: [], answer: null, history: [], ...more });
  const OPTIONS = [{ value: "a", label: "Archive", recommended: true }, { value: "b", label: "Delete", recommended: false }];
  const QUESTIONS = (t) => [
    Q("c-open", "choice", "open", { ticket: t, options: OPTIONS, recommendation: "Archive: holds are real." }),
    Q("c-said", "choice", "answered", { ticket: t, options: OPTIONS, answer: { value: { type: "choice", option: "a" }, rationale: "holds", name: "the owner" } }),
    Q("m-open", "multi", "open", { ticket: t, options: OPTIONS }),
    Q("m-said", "multi", "answered", { ticket: t, options: OPTIONS, answer: { value: { type: "multi", options: ["b"] } } }),
    Q("t-open", "text", "open", { ticket: t }),
    Q("t-said", "text", "answered", { ticket: t, answer: { value: { type: "text", text: "ship it" } } }),
    Q("closed", "choice", "closed", { ticket: t, options: OPTIONS, answer: { value: { type: "choice", option: "b" } } }),
    Q("gone", "text", "withdrawn", { ticket: t }),
  ];
  const AT = 1_800_000_000;
  const ROW = (id, urgency, reason, more = {}) => ({ id, ticket: { id, title: `the ticket ${id}` }, entry: { ticket: id, urgency, reason, queued_unix: AT - 7200, ...more } });
  const QUEUED = [
    ROW("SHEET-1", "blocking", "idle until it is answered", { input: "landing" }),
    ROW("SHEET-2", "now", "something waits", { inputs: ["a", "b"] }),
    ROW("SHEET-3", "today", "before the day is out"),
    ROW("SHEET-4", "today", "asleep for an hour", { snoozed_until_unix: AT + 3600 }),
    ROW("SHEET-5", "whenever", "when there is time", { queued_unix: AT }),
  ];
  const HOLD_Q = { hover: [".tq-opt"], focus: [".tq-opt"], selected: [".tq-opt"], checked: [".tq-opt"] };
  const HOLD_ROW = { hover: [".q-row"], focus: [".q-id"], selected: [".q-row"] };
  const U = (member, name, scope, role, more = {}) => ({ type: "entry", member, names: [name], scope, role, operator: false, has_key: false, ...more });
  const USERS = { entries: [
    U("u-ada", "Ada Example", "*", "admin", { operator: true, identity: { username: "ada", email: "ada@example.com", provider: "workos", method: "githuboauth" } }),
    U("u-ben", "Ben Example", "hypermemetic:", "editor", { identity: { email: "ben@example.com", provider: "workos", method: "magicauth" } }),
    U("u-ben", "Ben Example", "hypermemetic:DOCS", "viewer", { identity: { email: "ben@example.com", provider: "workos", method: "magicauth" } }),
    U("u-key", "deploy-bot", "*", "deployer", { has_key: true }),
    U("u-team", "Team release-crew", "under SHEET-1", "editor"),
    U("u-all", "Everyone signed in", "hypermemetic:DOCS", "viewer"),
  ], waiting: [{ type: "waiting", principal: "oidc:workos/user_sheet", name: "Cleo Example", provider: "workos", since: AT, note: "I'm on the kiln team, I need the KILN tickets", noted_at: AT }] };
  const GRANTING = { orgs: ["hypermemetic", "acme"], groups: [{ shortcode: "DOCS", address: "hypermemetic:DOCS" }, { shortcode: "KILN", address: "hypermemetic:KILN" }],
    member: "u-ben", grant: { member: "u-ben", scope: "hypermemetic:DOCS", role: "viewer" } };
  const R = (id, name, role, note, at, more = {}) => ({ id, member: "m-" + id, name, org: "hypermemetic", role, note, state: "open", asked_at: at, ...more });
  const ASKED = [R(41, "Ada Example", "agent_user", "to attach my laptop", AT), R(38, "Ben Example", "agent_user", null, AT - 86400, { holds: "editor" })];
  const ASKED_MINE = [R(41, null, "agent_user", "to attach my laptop", AT), R(29, null, "editor", "to fix the release notes", AT - 86400, { state: "declined", decided_at: AT - 3600, decided_by_name: "Cleo Example", decision_note: "Ask on DOCS instead." }),
    R(17, null, "viewer", null, AT - 864000, { state: "granted", decided_at: AT - 860000, granted_scope: "hypermemetic:DOCS" }), R(12, null, "deployer", null, AT - 900000, { state: "withdrawn", decided_at: AT - 899000 })];
  // APP-131: a pin's thread as live-canvas hands it — its comment, and one response.
  const THREAD = { id: "sheet-c1", replyCount: 1, answers: {}, text: "The title should stand larger.", by: "Ada Example", at: AT * 1000, number: 1, about: "on the desk", missing: "" };
  const THREAD_REPLIES = [{ id: "sheet-r1", text: "Done: **28px**, as the other titles.", by: "an agent", at: AT * 1000 + 60_000, answers: {} }];
  // ACCESS-75: a studio of two options.
  const STUDIO = "<mockup-studio widths=\"390\">\n<!-- option: A · Requests first -->\n<p>Requests first</p>\n<!-- option: B · Members first -->\n<p>Members first</p>\n</mockup-studio>";
  const SHEET = [
    ["the board", [
      ["board-rows-sv", BoardRowsSv, F, ["hover", "focus", "selected", "checked"], fil],
      ["component-inventory", ComponentInventory, () => ({}), [], {}],
      ["app-navigation", AppNavigation, () => ({ embedded:true, route:"#/threads", pages:[{name:"Threads",href:"#/threads"}] }), ["hover","focus"], {}],
      ["app-top", AppTop, (t) => ({ here: "board" }), ["hover", "focus"], {}],
      ["board-layout-sv", BoardLayoutSv, F, ["hover", "focus"], { refused: { filter: REFUSED } }],
      ["filter-line-sv", FilterLineSv, (t) => ({ filter: "status Ready" }), ["hover", "focus"], { refused: { filter: REFUSED } }],
      ["filter-chips", FilterChips, (t) => ({ filter: "changed within 7d and status in (Ready, Coding) and (kind gap or label urgent) · order changed" }), ["hover", "focus", "checked"], {}],
      ["bulk-bar", BulkBar, (t) => ({ ids: t }), ["hover", "focus", "disabled"], { loading: { sheet: "loading" } }, false, { disabled: ["[data-action=dry-run]"] }],
      ["keys-help", KeysHelp, F, [], {}],
      // The global keys, drawn as their list: every page-wide chord and the action it emits.
      ["keys-global", KeysGlobal, (t) => ({ sheet: "list" }), [], {}],
      // EDITOR-31: an image in a body, opened large — the modal as a click on one draws it.
      ["image-zoom", ImageZoom, (t) => ({ sheet: "open" }), ["hover", "focus"], {}],
      // SHELL.176-8: the right-click menu, open on a sample ticket with its status group and a section.
      ["ticket-menu", TicketMenu, (t) => ({ sheet: "open" }), ["hover", "focus", "checked", "disabled"], {}, false, { hover: [".tm-item"], focus: [".tm-item"], checked: [".tm-opt"], disabled: [".tm-item"] }],
      ["ticket-chip-sv", TicketChipSv, ID, ["hover", "focus"], gone],
      // V2-42: a ticket's link, from the one helper (by name here: the sheet's id has no uid in hand).
      ["ticket-links", TicketLinks, ID, [], {}],
      // UI-20: the loading tile at 128 px, never ready here — it draws after 200 ms and loops (the page's one
      // WebGL context goes to the first; another is drawn flat).
      ["menger-tile", MengerTile, () => ({ size: "128" }), [], {}],
    ]],
    ["the nav", [
      ["nav-tree-sv", NavTreeSv, F, ["hover", "focus", "checked"], fil, false, { checked: ["[data-nav-mode=flat]"] }],
      ["nav-flat-sv", NavFlatSv, F, ["hover", "focus"], fil],
      ["nav-children-sv", NavChildrenSv, (t) => ({ parent: t }), ["hover", "focus"], { empty: { parent: NONE } }],
      // v1's tree: a shortcode as its root's row, and the row both draw with.
      ["nav-group-sv", NavGroupSv, (t) => ({ g: { shortcode: code(t), epic: code(t), root: t, root_row: { title: `the ticket ${t}`, status: "Ready", kind: "scope" }, done: 3, total: 12, docs: 0, host: null } }), ["hover", "focus"], {}],
      ["nav-row-sv", NavRowSv, (t) => ({ id: t, href: ticketHref({ id: t }, "#/"), title: `the ticket ${t}`, kind: "build", status: "Coding", expandable: true, children: 3 }), ["hover", "focus"], {}],
      ["nav-facets", NavFacets, (t) => ({ filter: "status Ready" }), ["hover", "focus", "selected"], fil],
      ["nav-counts", NavCounts, (t) => ({ filter: "status Ready", label: "ready" }), ["hover", "focus"], fil],
      ["filters-saved", FiltersSaved, F, ["hover", "focus"], {}],
    ]],
    ["the palette and the search", [
      ["jump-palette-sv", JumpPaletteSv, (t) => ({ sheet: code(t) }), ["hover", "focus", "selected"], { empty: { sheet: "zzqqxxjj" } }, false, HITS],
      ["note-quick", NoteQuick, (t) => ({ sheet: "fire twice a week" }), ["focus", "disabled"], {}, false, { focus: [".note-body"], disabled: [".note-keep"] }],
      // STUDIO-12: its jump button is app-top's now — disabled is the pager's prev, on a query the bodies answer.
      ["search-page", SearchPage, (t) => ({ q: t }), ["hover", "focus", "disabled", "selected"], { disabled: { q: "ready" }, loading: { q: t0(), sheet: "loading" }, empty: { q: "zzqqxxjj" }, refused: { q: "ready", filter: REFUSED } }, true, { disabled: ["[data-action=prev]"] }],
    ]],
    ["the ticket", [
      ["ticket-head", TicketHead, ID, ["hover", "focus"], gone],
      // V2-50: the collision page and a name's resolution, by the sheet's id (one ticket: no rows; its empty, a name none fits).
      ["ticket-collision", TicketCollision, ID, [], gone],
      ["ticket-by-name", TicketByName, ID, [], {}],
      ["ticket-body", TicketBody, ID, [], gone],
      ["ticket-view", TicketView, (t) => ({ title: t, status: "Ready", body: "## A ticket\n\nDrawn from its **props**, no call.\n\n- a list\n- of two\n\n<m-summary>\n\n<m-field data-field=\"standing\">**A house card**, drawn as the editor draws it.</m-field>\n\n<m-stat value=\"2\" tone=\"pass\">blocks</m-stat>\n\n</m-summary>\n" }), [], { empty: { body: "" } }],
      // EDITOR-9: a mermaid fence drawn by Pele, and one it refuses.
      ["mermaid-diagram", MermaidDiagram, (t) => ({ source: "flowchart LR\n  A[a click] --> B[the caret]" }), [], { refused: { source: "flowchart TD\n  A[open --> \n" } }],
      // EDITOR-9: code — the card every fence draws as, its painter, and a painter per language.
      ["code-card", CodeCard, (t) => ({ code: "fn main() {\n    println!(\"{}\", 42);\n}", info: "rust", path: "src/main.rs", why: "the entry" }), ["hover", "focus"], {}],
      // EDITOR-14, COMPS-3: a page in a body, framed — two widths, so the width switch shows.
      ["m-mockup", MMockup, (t) => ({ source: "<m-mockup label=\"a page\" widths=\"390,1440\"><!doctype html><title>a page</title><p>a page in a frame</p></m-mockup>" }), [], {}],
      // APP-110, COMPS-3: the test app at a route — here with no --live-origin, so it says so.
      ["m-live", MLive, (t) => ({ source: "<m-live route=\"#/\" label=\"the board on test\"></m-live>" }), [], {}],
      // STUDIO-37: a component's drafts — the live hello-list framed at two widths; no draft is tagged `sheet`, so it says none.
      ["ui-variants", UiVariants, (t) => ({ of: "hello-list", tag: "sheet", ticket: t, input: "sheet-say", widths: "800 390" }), ["hover", "focus", "disabled"], {}],
      // EDITOR-14, COMPS-3: a body of raw HTML, framed whole — its markdown and its HTML in one frame.
      ["m-page", MPage, (t) => ({ source: "## A raw body\n\n<div class=\"note\" style=\"padding:8px;border:1px solid\">raw HTML, framed</div>\n\nAnd **markdown** around it." }), [], {}],
      // COMPS-4: a tag's table (no markup of its own), and a ```component definition's line under its block.
      // EDITOR-22: a fold's line (ticket-view places it in a body; here alone): closed, and open as `checked`.
      ["m-details", MDetails, (t) => ({ summary: `The kiln is **loaded**; \`cone 6\` next.`, status: "running", ticket: t }), ["hover", "focus", "checked"], { checked: { summary: "Fired once, glazed twice.", status: "done", open: true } }],
      ["tag-components", TagComponents, (t) => ({}), [], {}],
      ["ticket-pills", TicketPills, (t) => ({}), [], {}],
      ["component-def", ComponentDef, (t) => ({ name: "x-hello", source: "<p class=\"x-hello\">hello</p>\n" }), [], { html: { name: "x-card", source: "<div>a card</div>\n", html: true } }],
      ["code-paint", CodePaint, (t) => ({ code: "plain text, no language" }), [], {}],
      ["code-rust", CodeRust, (t) => ({ code: "fn main() { let x: u32 = 1; }" }), [], {}],
      ["code-javascript", CodeJavascript, (t) => ({ code: "const n = 1; // a comment", lang: "typescript" }), [], {}],
      ["code-python", CodePython, (t) => ({ code: "def f(x):\n    return x + 1  # one more" }), [], {}],
      ["code-json", CodeJson, (t) => ({ code: "{ \"id\": 1, \"ok\": true }" }), [], {}],
      ["code-yaml", CodeYaml, (t) => ({ code: "name: menger\nports: [4455, 4456]" }), [], {}],
      ["code-go", CodeGo, (t) => ({ code: "func main() { fmt.Println(1) }" }), [], {}],
      ["code-html", CodeHtml, (t) => ({ code: "<p class=\"x\">hi</p>" }), [], {}],
      ["code-css", CodeCss, (t) => ({ code: ".x { color: red; }" }), [], {}],
      ["code-legacy", CodeLegacy, (t) => ({ code: "cargo test -p menger --test apart  # a selection", lang: "shell" }), [], {}],
      // CODE-3: a repository in a body — the sheet's own, drawn with no call — and its parts alone.
      ["code-ide", CodeIde, () => ({ sheet: "sample", repo: "hypermemetic-ai/kiln", ref: "main", dir: "src", open: "src/cones.rs#L5-L10, src/log.rs", height: "360px" }), ["hover", "focus"], { loading: { sheet: "loading" } }, false, { hover: [".row", ".ctl"], focus: [".row", "input[data-finder]"] }],
      ["code-ide-tree", CodeIdeTree, () => ({ tree: CODE_TREE, open: ["src"], shown: "src/cones.rs", tabs: ["src/cones.rs", "src/log.rs"], crumb: "starts in src/" }), ["hover", "focus"], { loading: { sheet: "loading" }, empty: { query: "zzqq" } }, false, { hover: [".row"], focus: [".row"] }],
      ["code-ide-tabs", CodeIdeTabs, () => ({ tabs: [{ path: "src/cones.rs", mark: [5, 10] }, { path: "src/log.rs", mark: null }], shown: "src/cones.rs", gone: [] }), ["hover", "focus", "selected"], {}, false, { hover: [".tab"], focus: [".tab"], selected: ["[role=tab][aria-selected=false]"] }],
      ["code-ide-follow", CodeIdeFollow, () => ({ sheet: "sample" }), ["focus", "disabled"], {}, false, { focus: ["input[data-field=follow-who]"], disabled: ["input[data-action=follow]"] }],
      // LAYERS-35: a project kept as one file (a module alone: it draws nothing), and a flow traced — the sheet's own hops, no call.
      ["code-ide-kept", CodeIdeKept, F, [], {}],
      ["flow-trace", FlowTrace, () => ({ intention: "Fire the kiln to cone 6", recorded: "kiln@abc1234", children: FLOW }), ["hover", "focus"], { empty: { children: [] } }, false, { hover: [".step"], focus: [".step"] }],
      // LAYERS-20: the kiln — the sheet's own firing, refusal and heat, no kiln started; its generated part draws nothing.
      ["kiln-live", KilnLive, () => ({ sheet: "sample" }), ["hover", "focus", "disabled"], { loading: { sheet: "loading" } }, false, { hover: ["[data-action=fire]"], focus: ["[data-action=fire]"], disabled: ["[data-action=heat]"] }],
      ["kiln-activation", KilnActivation, F, [], {}],
      // LAYERS-31: the kinds of held child — the built one, and a sketch as `sketch`.
      ["held-kinds", HeldKinds, () => ({}), ["hover", "selected"], { sketch: { kind: "keyed" } }, false, { hover: ["[data-kind-tab=interface]"], selected: ["[data-kind-tab=interface]"] }],
      ["code-ide-view", CodeIdeView, () => ({ text: "fn main() {\n    let cone = \"6\";\n    println!(\"{}\", cone);\n}\n", key: "sheet:src/main.rs", path: "src/main.rs", mark: [2, 2] }), [], {}],
      ["ticket-relations", TicketRelations, ID, ["hover", "focus"], { loading: { sheet: "loading" } }],
      ["ticket-subtasks", TicketSubtasks, ID, ["hover", "focus"], { loading: { sheet: "loading" } }],
      ["ticket-commits", TicketCommits, ID, ["hover", "focus"], {}],
      ["ticket-history", TicketHistory, ID, ["hover"], { loading: { sheet: "loading" }, ...gone }],
      ["ticket-revisions", TicketRevisions, ID, ["hover", "focus", "selected"], { loading: { sheet: "loading" }, ...gone }],
      // SURFACE-24: what a revision is, as both lists of them name it — its title as it stood, its message.
      ["revision-label", RevisionLabel, (t) => ({ r: { ticket: t, rev: 9, title: `the ticket ${t}, iteration 5`, message: "restored title, body from revision 5" } }), [], { empty: { r: { rev: 1, title: "a revision with no message" } } }],
      ["ticket-edit", TicketEdit, ID, ["hover", "focus", "disabled", "checked"], { checked: { sheet: "open" }, loading: { sheet: "loading" } }, false, { checked: ["[role=radio][aria-checked=false]"] }],
      // COMPS-16: a thread as its own tag's content — two posts, one of two paragraphs and one over 280 — as the
      // sheet's ticket's first writer (a save there refuses: that body holds none); drawn only, with no ticket.
      ["tweet-writer", TweetWriter, (t) => ({ ticket: t, n: "0", source: `<tweet-writer>\n<tweet-post>The first post's words.\n\nA second paragraph.</tweet-post>\n<tweet-post>${"x".repeat(285)}</tweet-post>\n</tweet-writer>` }), ["hover", "focus"], { empty: { source: "<tweet-writer>\n</tweet-writer>" } }],
      // EDITOR-30: a choice between images as a radio — three options, their images none here, drawn only (no ticket:
      // nothing is saved, and it says so); checked held on an unpicked one.
      ["image-pick", ImagePick, (t) => ({ source: "<image-pick>\n<m-decision id=\"study\">\n<m-question>Which study goes on to film?</m-question>\n<m-option name=\"A\">**Sunk.** A hairline and a shadow under the top edge.</m-option>\n<m-option name=\"B\">**Sunk all round.** A soft shadow inside all four edges.</m-option>\n<m-option name=\"C\">**Flat.** A hairline alone.</m-option>\n</m-decision>\n</image-pick>" }), ["hover", "focus", "checked"], { empty: { source: "<image-pick>\n</image-pick>" } }, false,
        { hover: [".ip-opt[aria-checked=false]"], focus: [".ip-opt[aria-checked=false]"], checked: ["[role=radio][aria-checked=false]"] }],
      // An OpenSpec change held by its tag and drawn: its counts, a question, its sections as tabs, and (the
      // requirements chosen) one capability of two requirements, one with no scenario.
      ["spec-outline", SpecOutline, (t) => ({ source: "<spec-outline>\n# The kiln\n\n## Requirements\n\n### firing\n\n#### Requirement: A firing can be paused\n\nThe kiln SHALL hold its temperature.\n\n##### Scenario: paused at the hold\n- **WHEN** a firing is paused\n- **THEN** it holds\n\n#### Requirement: A firing is logged\n\n## Design\n\n### Open Questions\n\n1. **Gas or electric.** Which first?\n\n## Tasks\n\n- [x] 1. Wire the kiln\n- [ ] 2. Fire it\n</spec-outline>" }), ["hover", "focus", "selected"], {}, false, { selected: ["[role=tab][aria-selected=false]"] }],
      // A task list drawn as tasks: one done of two, the boxes shown only (nothing is told of a tick here).
      ["spec-tasks", SpecTasks, (t) => ({ text: "- [x] 1. Wire the kiln\n- [ ] 2. Fire it" }), ["hover", "focus", "checked", "disabled"], {}, false, { hover: [".tasks-box"], focus: [".tasks-box"], checked: ["[role=checkbox][aria-checked=false]"] }],
      ["tag-source", TagSource, (t) => ({}), [], {}],
      // V2-30: a note's margin, alone — its threads as a list (a ticket's id: none).
      ["note-margin", NoteMargin, ID, [], {}],
      ["ticket-family", TicketFamily, ID, [], {}],
      ["editor-place", EditorPlace, (t) => ({}), [], {}],
      ["note-fold-menu", NoteFoldMenu, (t) => ({}), [], {}],
      // NOTES-4: a note's slot, alone — no note of that id here: empty, its ‹ › and its rows hovered when filled.
      ["note-slot", NoteSlot, (t) => ({ note: "zzqqxxjj" }), ["hover", "focus"], {}],
      // EDITOR-8: the rendering as the editor; hover and focus held on its revisions link (EDITOR-9: a block has no highlight).
      ["editor-body", EditorBody, ID, ["hover", "focus"], { loading: { sheet: "loading" }, ...gone }, false, { hover: [".revs"], focus: [".revs"] }],
      // EDITOR-10: what a doc absorbed, drawn — a file that is none here stays its link; the ingest draws nothing of its own.
      ["media-draw", MediaDraw, () => ({ body: `[deck.pdf](media:${"0".repeat(64)})\n\nA doc absorbs anything from outside.` }), [], {}],
      ["media-ingest", MediaIngest, F, [], {}],
      // NOTES-21, NOTES-22: the picker drawn open, an archive closed, a public note's control open.
      ["media-picker", MediaPicker, (t) => ({ sheet: "open" }), ["hover", "focus", "disabled", "checked"], {}, false, { hover: ["[data-action=close]"], focus: ["[data-action=close]"], disabled: ["[data-action=upload]"], checked: ["[data-kind-chip=all]"] }],
      ["tar-explorer", TarExplorer, (t) => ({ href: "" }), [], {}],
      ["share-control", ShareControl, (t) => ({ sheet: "open" }), ["hover", "focus", "disabled"], {}, false, { hover: [".b"], focus: [".b"], disabled: [".b"] }],
      // EDITOR-8: the writing screen, small; selected held on a note of the list, disabled on *new*.
      ["editor-screen", EditorScreen, ID, ["hover", "focus", "selected", "disabled"], { loading: { sheet: "loading" }, empty: { id: NONE } }, true, { hover: [".note"], focus: [".id"], selected: [".note"], disabled: ["[data-action=new]"] }],
      ["ticket-actions", TicketActions, ID, ["hover", "focus", "disabled", "checked"], { loading: { sheet: "loading" } }],
      ["work-blockers", WorkBlockers, ID, [], { loading: { sheet: "loading" } }],
      ["work-blocker", WorkBlocker, (t) => ({ id: t, side: "blocker" }), ["hover", "focus"], { loading: { sheet: "loading" } }],
    ]],
    ["the writes", [
      ["ticket-create", TicketCreate, (t) => ({ parent: t }), ["hover", "focus", "disabled", "checked"], { loading: { sheet: "loading" } }, true, { checked: [".tab"], disabled: [".go"] }],
      ["search-select", SearchSelect, () => ({ label: "Role", options: ["viewer", "editor", "admin"], value: "viewer" }), ["focus"], {}],
      ["ticket-picker", TicketPicker, (t) => ({ name: "sheet", label: "a ticket" }), ["hover", "focus"], {}],
    ]],
    ["the queue", [
      ["ticket-questions", TicketQuestions, (t) => ({ id: t, sample: JSON.stringify(QUESTIONS(t)) }), ["hover", "focus", "selected", "checked"], { loading: { sheet: "loading", sample: null }, empty: { id: NONE, sample: null } }, false, HOLD_Q],
      ["queue-page", QueuePage, () => ({ sample: JSON.stringify(QUEUED) }), ["hover", "focus", "selected"], { loading: { sheet: "loading", sample: "[]" }, empty: { sample: "[]" } }, true, HOLD_ROW],
    ]],
    ["the order of work", [
      ["work-ready", WorkReady, F, ["hover", "focus"], { loading: { sheet: "loading" }, ...fil }],
      ["work-ready-row", WorkReadyRow, ID, ["hover", "focus"], {}],
      ["gantt-chart", GanttChart, (t) => ({ filter: "status Ready" }), ["hover", "focus", "checked"], { loading: { sheet: "loading" }, ...fil }, false, { hover: [".g-seg", ".g-label"], focus: [".g-seg", ".g-label"], checked: ["[aria-pressed=false]"] }],
      ["work-waves", WorkWaves, ID, ["hover", "focus", "checked"], { loading: { id: t0(), sheet: "loading" } }, true],
    ]],
    ["the admin pages", [
      ["orgs-list", OrgsList, F, ["hover"], { loading: { sheet: "loading" } }],
      // ACCESS-71: made-up members, as the directory answers them (an entry a grant), and one waiting.
      // ACCESS-74: and a removal asked, Add access open, a waiting person being given a role — ACCESS-75: each in the panel, drawn in the flow.
      ["users-list", UsersList, () => ({ sample: JSON.stringify(USERS) }), ["hover", "focus", "disabled"], { loading: { sheet: "loading", sample: null }, empty: { sample: "[]" },
        confirm: { sheet: "confirm" }, adding: { sheet: "adding" }, granting: { sheet: "granting" } }, false, { hover: [".u-row"], focus: [".u-find"], disabled: [".u-ask button"] }],
      // ACCESS-74: a role on a member's shortcode being changed, made-up organizations; a new grant for them.
      ["grant-editor", GrantEditor, () => ({ sample: JSON.stringify(GRANTING) }), ["focus", "disabled"], { loading: { sheet: "loading", sample: null },
        adding: { sample: JSON.stringify({ ...GRANTING, grant: null }) } }, false, { focus: ["button"], disabled: ["button"] }],
      // ACCESS-67: made-up requests — two to decide (the second already holds editor there), and one person's own in every state.
      ["access-requests", AccessRequests, () => ({ sample: JSON.stringify(ASKED) }), ["hover", "focus", "disabled"], { loading: { sheet: "loading", sample: null }, empty: { sample: "[]" } }, false, { hover: ["[data-action=approve]"], focus: ["[data-action=decline]"], disabled: ["[data-action=approve]"] }],
      ["access-ask", AccessAsk, () => ({ sample: JSON.stringify({ orgs: ["hypermemetic"], mine: ASKED_MINE }) }), ["hover", "focus", "disabled"], { loading: { sheet: "loading", sample: null }, empty: { sample: JSON.stringify({ orgs: ["hypermemetic"], mine: [] }) } }, false, { hover: ["[data-action=withdraw]"], focus: ["[data-field=ask-note]"], disabled: ["[data-action=ask]"] }],
      ["member-words", MemberWords, () => ({ identity: JSON.stringify({ provider: "workos", method: "githuboauth" }) }), [], {}],
      // ACCESS-77: a member's View as (calls nothing here), and the band a view-as tab draws, made up.
      ["view-as", ViewAs, () => ({ member: "m-sample", name: "Ada Reader", sample: "1" }), ["hover", "focus", "disabled"], {}, false, { hover: ["button"], focus: ["button"], disabled: ["button"] }],
      ["view-as-banner", ViewAsBanner, () => ({ sample: JSON.stringify({ name: "Ada Reader", until: 1796750000 }) }), ["hover", "focus", "disabled"], {}, true, { hover: ["button"], focus: ["button"], disabled: ["button"] }],
      // ACCESS-77: the notice to a person viewed, where the view went, the record of calls and a member's views — made up, calling nothing.
      ["view-notice", ViewNotice, () => ({ sample: JSON.stringify({ id: "v1", viewer: "Olive Admin", member: "m-sample", member_name: "Ada Reader", began: 1796748000, expires_at: 1796749800, ended_at: 1796748420, ended: "exited", acknowledged_at: null, calls: [] }) }), ["hover", "focus", "disabled"], {}, true, { hover: ["button"], focus: ["button"], disabled: ["button"] }],
      ["views-record", ViewsRecord, () => ({ sample: JSON.stringify({ views: [{ ...{ id: "v1", viewer: "Olive Admin", member: "m-sample", member_name: "Ada Reader", began: 1796748000, expires_at: 1796749800, ended_at: 1796748420, ended: "exited", acknowledged_at: null, calls: [] }, calls: [{ id: 1, at_ms: 1796748010000, member: "m-sample", name: "Ada Reader", acting: "Olive Admin", view: "v1", door: "socket", method: "tickets.get", named: [{ name: "id", value: "DOCS-1" }], write: false, outcome: "answered", error_kind: null, ended_ms: 1796748010050 }, { id: 2, at_ms: 1796748030000, member: "m-sample", name: "Ada Reader", acting: "Olive Admin", view: "v1", door: "socket", method: "tickets.set_status", named: [{ name: "id", value: "DOCS-1" }, { name: "status", value: "Ready" }], write: true, outcome: "refused", error_kind: "forbidden", ended_ms: null }] }] }) }), ["hover", "focus"], {}, false, { hover: ["button"], focus: ["button"] }],
      ["audit-log", AuditLog, () => ({ sample: JSON.stringify({ calls: [{ id: 1, at_ms: 1796748010000, member: "m-sample", name: "Ada Reader", acting: "Olive Admin", view: "v1", door: "socket", method: "tickets.get", named: [{ name: "id", value: "DOCS-1" }], write: false, outcome: "answered", error_kind: null, ended_ms: 1796748010050 }, { id: 2, at_ms: 1796748030000, member: "m-sample", name: "Ada Reader", acting: "Olive Admin", view: "v1", door: "socket", method: "tickets.set_status", named: [{ name: "id", value: "DOCS-1" }, { name: "status", value: "Ready" }], write: true, outcome: "refused", error_kind: "forbidden", ended_ms: null }] }) }), ["hover", "focus", "disabled"], {}, false, { hover: ["button"], focus: ["input"], disabled: ["button"] }],
      ["member-views", MemberViews, () => ({ member: "m-sample", sample: JSON.stringify({ views: [{ id: "v1", viewer: "Olive Admin", member: "m-sample", member_name: "Ada Reader", began: 1796748000, expires_at: 1796749800, ended_at: 1796748420, ended: "exited", acknowledged_at: null, calls: [] }] }) }), ["hover", "focus"], {}, false, { hover: ["a"], focus: ["a"] }],
      // ACCESS-73: someone who holds nothing, with the note they left; empty: none left yet.
      ["waiting-note", WaitingNote, () => ({ sample: JSON.stringify({ note: "I'm on the kiln team, I need the KILN tickets", at: AT }) }), ["hover", "focus", "disabled"], { empty: { sample: "{}" } }, false, { hover: ["button"], focus: ["textarea"], disabled: ["button"] }],
      // ACCESS-80: connect an agent by its pairing code — one found; none: no agent shows that code.
      ["agent-connect", AgentConnect, () => ({ sample: JSON.stringify({ code: "MMG4-2KLG", found: [{ name: "kiln-bot", note: "kiln-bot on the laptop", since: AT }] }) }), ["hover", "focus", "disabled"], { none: { sample: JSON.stringify({ code: "MMG4-2KLG", found: [] }) } }, false, { hover: ["button"], focus: ["input"], disabled: ["button"] }],
      // DOCS-14: the start page a new person reads first, under the notice above.
      ["start-here", StartHere, () => ({ sample: JSON.stringify({ title: "Start here", body: "# Start here\n\nThe programs you need, and the shape of a command:\n\n```sh\nsynapse --url wss://app.menger.sh/ws --as kiln-bot menger tickets health\n```" }) }), [], {}],
      // APP-119: the app's pages, the top bar's menu and the palette's `>` read from it.
      ["page-list", PageList, F, ["hover", "focus"], {}],
      ["open-uploads", OpenUploads, F, [], {}],
      ["quota-usage", QuotaUsage, F, [], { loading: { sheet: "loading" } }],
      ["quota-total", QuotaTotal, F, ["hover", "focus"], { loading: { sheet: "loading" } }],
      ["quota-history", QuotaHistory, F, ["hover", "focus"], { loading: { sheet: "loading" } }],
      ["quota-table", QuotaTable, F, ["hover", "focus", "disabled"], { loading: { sheet: "loading" } }],
      ["ui-versions", UiVersions, F, ["hover", "focus", "disabled"], { loading: { sheet: "loading" } }, true],
    ]],
    // STUDIO-12: the pages — each route's page (svelte/1, SV-4), placing its components by their marks (#/sheet's own, page-sheet, aside: it places this).
    ["the pages", [
      ["page-ticket", PageTicket, ID, [], { loading: { sheet: "loading" }, ...gone }, true],
      // V2-42: a ticket by its uid; V2-50: the sheet's id is no uid, so it draws "not a uid".
      ["page-t", PageT, (t) => ({ uid: t }), [], {}, true],
      // V2-50: the key's page under page-t, and a name of several segments (#/sheet's own address names none: not found).
      ["page-t-key", PageTKey, (t) => ({ key: t }), [], {}, true],
      ["page-named", PageNamed, ID, [], {}, true],
      ["page-queue", PageQueue, F, [], {}, true],
      ["thread-conversation", ThreadConversation, F, [], {}, true],
      ["page-threads", PageThreads, F, ["hover", "focus"], {}, true],
      ["page-new", PageNew, (t) => ({ parent: t }), [], {}, true],
      ["page-search", PageSearch, (t) => ({ q: t }), [], { empty: { q: "zzqqxxjj" } }, true],
      ["page-ready", PageReady, F, [], fil, true],
      ["page-gantt", PageGantt, (t) => ({ filter: "status Ready" }), [], fil, true],
      ["page-waves", PageWaves, ID, [], {}, true],
      ["page-filters", PageFilters, F, [], {}, true],
      ["page-orgs", PageOrgs, F, [], {}, true],
      ["page-users", PageUsers, F, [], {}, true],
      ["page-usage", PageUsage, F, [], {}, true],
      // ACCESS-77: where views as you went, and the record of calls (each reads the live record).
      ["page-views", PageViews, F, [], {}, true],
      ["page-audit", PageAudit, F, [], {}, true],
      ["page-quota", PageQuota, F, [], {}, true],
      ["page-components", PageComponents, () => ({ sheet: "loading" }), [], {}, true],
      ["agent-follow", AgentFollow, () => ({ sheet: "sample" }), [], {}],
      ["theme-picker", ThemePicker, () => ({ sheet: "sample" }), ["hover", "focus"], {}],
      ["studio-open", StudioOpen, F, [], {}],
      ["page-studio", PageStudio, () => ({ sheet: "loading" }), [], {}, true],
      ["page-releases", PageReleases, F, [], {}, true],
      ["shared-thing", SharedThing, (t) => ({ sheet: "loading" }), ["focus"], {}, false, { focus: ["[data-action=sign-in]"] }],
      ["page-shared", PageShared, () => ({ sheet: "loading" }), [], {}, true],
      ["page-media", PageMedia, F, [], { loading: { sheet: "loading" } }, true],
      ["page-code", PageCode, () => ({ owner: "hypermemetic-ai", name: "kiln", sheet: "sample" }), [], { loading: { sheet: "loading" } }, true],
      ["page-bulk", PageBulk, (t) => ({ ids: t }), [], {}, true],
      ["page-blockers", PageBlockers, ID, [], {}, true],
      ["page-edit", PageEdit, ID, [], {}, true],
      ["page-editor", PageEditor, ID, [], {}, true],
      ["page-actions", PageActions, ID, [], {}, true],
      ["page-facets", PageFacets, (t) => ({ filter: "status Ready" }), [], fil, true],
      ["page-counts", PageCounts, (t) => ({ filter: "status Ready" }), [], fil, true],
    ]],
    // APP-120…142, the margin redesign: each drawn alone, with the sheet's own props — no note, chat or failure of the store's.
    ["the margin", [
      // The frame drawn at a route of its own (at #/sheet the address's page would be this sheet).
      ["app-frame", AppFrame, () => ({ route: "#/filters" }), [], {}, true],
      // The watchers app-top carries, each as it shows on a page; on the sheet nothing is watched.
      ["error-copy", ErrorCopy, () => ({ sheet: "sample" }), [], {}],
      ["fault-watch", FaultWatch, () => ({ sheet: "sample" }), [], {}],
      ["motion-watch", MotionWatch, () => ({ sheet: "sample" }), [], {}],
      // APP-137: a body's one renderer, its pieces, and a task's row as the pieces draw it.
      ["body-renderer", BodyRenderer, () => ({ body: "## A message\n\nIts **words**, drawn as a ticket's body is:\n\n- a list\n- of two\n" }), [], {}],
      ["body-content", BodyContent, (t) => ({ body: `Words around ${t}, and a task:\n\n- [ ] 1. Wire the kiln\n- [x] 2. Fire it\n` }), [], {}],
      ["body-blocks", BodyBlocks, () => ({ row: { i: 0, label: "Wire the **kiln**", done: false, indent: 0, num: "1" } }), [], {}],
      // APP-131: a question in a message, open; a picture's box and its viewer, open; a choice beside its press.
      ["question-card", QuestionCard, (t) => ({ i: Q("c-open", "choice", "open", { ticket: t, options: OPTIONS }) }), [], {}],
      ["message-artifact", MessageArtifact, () => ({ kind: "code" }), [], {}],
      ["image-viewer", ImageViewer, () => ({ sheet: "open" }), [], {}],
      ["confirm-content", ConfirmContent, () => ({ sheet: "inline", at: { x: 0, y: 0 }, words: "Delete this comment and its 2 responses?" }), [], {}],
      // APP-127, APP-131: a pin's thread, its comment and a response.
      ["note-discussion-index", NoteDiscussionIndex, F, [], {}],
      ["comment-pin", CommentPin, F, [], {}],
      ["iframe-browser", IframeBrowser, () => ({src:"https://example.org"}), ["focus","disabled"], {}, true],
      ["wasm-browser", WasmBrowser, F, ["focus","disabled"], {}, true],
      ["browser-in-browser", LegacyBrowser, F, ["focus","disabled"], {}, true],
      ["browser-session", BrowserSession, F, ["focus"], {}, true],
      ["canvas-content", CanvasContent, () => ({ content: { kind: "html", html: "<p>A canvas element</p>" } }), [], {}, true],
      ["comment-source", CommentSource, () => ({ quote: "A selection from the page" }), [], {}, true],
      ["comment-composer", CommentComposer, () => ({ value: "Comment on the page", edit: () => {}, choose: () => {}, send: () => {} }), ["hover", "focus", "disabled"], {}, true],
      ["comment-words", CommentWords, () => ({ text: "See APP-1 first.\n\nA second line, and a [link](https://example.com)." }), ["hover", "focus"], {}, true],
      ["comment-files", CommentFiles, () => ({ choose: () => {} }), [], {}, true],
      ["page-comment-marks", PageCommentMarks, () => ({ enabled: false }), [], {}, true],
      ["comment-thread", CommentThread, () => ({ channel: "sheet.thread", entry: JSON.stringify(THREAD), replies: JSON.stringify(THREAD_REPLIES) }), [], {}, true],
      // APP-122: a note's canvas and its marker, for a note that is not there.
      ["live-canvas", LiveCanvas, () => ({ note: "zzqqxxjj", config: "{}" }), [], {}, true],
      ["note-marker", NoteMarker, () => ({ note: "zzqqxxjj", props: "{}" }), [], {}],
      // ACCESS-75: two options at one width, each in its frame.
      ["mockup-studio", MockupStudio, () => ({ source: STUDIO }), [], {}, true],
    ]],
    ["the layouts", [
      ["board-frame", BoardFrame, F, [], {}, true],
      ["page-shell", PageShell, F, [], {}, true],
      ["hello-list", HelloList, F, [], {}],
    ]],
  ];
  // A ticket's shortcode: a query the palettes answer with many hits.
  function code(t) { return t.replace(/-[0-9.]+$/, ""); }
  // What a component holds for a state, where HOLD's first-of-each is not it.
  const HOLDS = Object.fromEntries(SHEET.flatMap(([, entries]) => entries.filter((e) => e[6]).map((e) => [e[0], e[6]])));
  // A placeholder the ticket fills in, read when the tiles are drawn.
  function t0() { return "@ticket"; }
  const fill = (p, t) => Object.fromEntries(Object.entries(p).map(([k, v]) => [k, v === "@ticket" ? t : v]));

  /** The tiles of one component for ticket `t`. */
  function tiles(entry, t) {
    const [name, , base, held, given] = entry;
    const props = base(t);
    const out = [{ state: "plain", props, hold: null }];
    for (const s of held) out.push({ state: s, props: given[s] ? { ...props, ...fill(given[s], t) } : props, hold: s });
    for (const s of ["loading", "empty", "refused"]) if (given[s]) out.push({ state: s, props: { ...props, ...fill(given[s], t) }, hold: null });
    // ACCESS-74: a member page's open states — a removal asked, an editor open — drawn by the props they give.
    for (const s of ["confirm", "adding", "granting"]) if (given[s]) out.push({ state: s, props: { ...props, ...fill(given[s], t) }, hold: null });
    return out;
  }

  // The held states: the first row and control of each held tile marked
  // data-sheet="<state>", again whenever a component draws anew.
  let root = $state(null);
  function hold() {
    for (const frame of root.querySelectorAll("[data-sheet-hold]")) {
      const state = frame.dataset.sheetHold;
      const name = frame.closest("[data-sheet-component]")?.dataset.sheetComponent;
      // Never a bound mark ([data-slot]): the alias belongs on a row or a control inside.
      for (const sel of HOLDS[name]?.[state] ?? HOLD[state]) {
        if (frame.querySelector(`:is(${sel}):not([data-slot])[data-sheet~="${state}"]`)) continue;
        const el = frame.querySelector(`:is(${sel}):not([data-slot])`);
        if (el) el.setAttribute("data-sheet", state);
      }
    }
  }
  $effect(() => {
    if (!root) return;
    hold();
    const seen = new MutationObserver(hold);
    seen.observe(root, { childList: true, subtree: true });
    return () => seen.disconnect();
  });
</script>

<main class="sheet" data-surface="sheet-page" data-sheet-id={tid} bind:this={root}>
  <header class="sheet-head">
    <h1>the sheet</h1>
    <p>Every component of the bundle, in every state it has, in both schemes{tid ? ` — drawn for ${tid}` : ""}.</p>
  </header>
  {#if tid}
    <div class="schemes">
      {#each ["light", "dark"] as scheme (scheme)}
        <div class="scheme" data-plexus-theme={scheme} data-sheet-scheme={scheme}>
          <h2 class="scheme-name">{scheme}</h2>
          {#each SHEET as [group, entries] (group)}
            <h3 class="group">{group}</h3>
            {#each entries as entry (entry[0])}
              {@const C = entry[1]}
              <section class="comp" data-sheet-component={entry[0]} data-small={entry[5] ? "true" : "false"}>
                <h4 class="comp-name">{entry[0]}</h4>
                <div class="tiles">
                  {#each tiles(entry, tid) as tile (tile.state)}
                    <figure class="tile" data-sheet-state={tile.state}>
                      <figcaption>{tile.state}</figcaption>
                      <div class="frame" data-sheet-hold={tile.hold}>
                        <C {...tile.props}/>
                      </div>
                    </figure>
                  {/each}
                </div>
              </section>
            {/each}
          {/each}
        </div>
      {/each}
    </div>
  {:else if first.status === "live"}
    <p class="waiting" data-empty>No ticket to draw the sheet for: the store holds none you can read. Create one, or open #/sheet/ID.</p>
  {:else}
    <p class="waiting" data-loading>asking the store for a ticket…</p>
  {/if}
</main>

<style>
  .sheet { min-height: 100vh; padding: 16px; background: var(--bg); color: var(--ink); font-family: var(--font-text); font-size: var(--text-size); }
  .sheet-head h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); }
  .sheet-head p { margin: 4px 0 12px; color: var(--muted); }
  .schemes { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); border: var(--border) solid var(--line); border-radius: var(--radius-lg); overflow: hidden; }
  .scheme { min-width: 0; padding: 12px 14px 20px; background: var(--bg); color: var(--ink); }
  .scheme + .scheme { border-left: var(--border) solid var(--line); }
  .scheme-name { margin: 0 0 8px; font-size: 15px; font-weight: var(--weight-bold); }
  .group { margin: 18px 0 4px; font-size: 13px; font-weight: var(--weight-medium); letter-spacing: .06em; text-transform: uppercase; color: var(--muted); }
  .comp { padding: 8px 0 10px; border-top: var(--border) solid var(--line); }
  .comp-name { margin: 0 0 6px; font-size: 13px; font-weight: var(--weight-strong); color: var(--accent); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 8px; }
  .tile { margin: 0; min-width: 0; overflow: hidden; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .tile figcaption { padding: 2px 8px; font-size: 13px; color: var(--muted); background: var(--card); border-bottom: var(--border) solid var(--line); }
  .tile[data-sheet-state=loading] figcaption, .tile[data-sheet-state=empty] figcaption { color: var(--ink); }
  .tile[data-sheet-state=refused] figcaption { color: var(--warn); }
  .frame { position: relative; height: 200px; overflow: hidden; contain: layout paint; background: var(--bg); }
  .frame > :global([data-component]) { display: block; height: 100%; zoom: .85; }
  .comp[data-small=true] .frame { height: 260px; }
  .comp[data-small=true] .frame > :global([data-component]) { height: 200%; zoom: .5; }
  .waiting { color: var(--muted); }
  @media (max-width: 1100px) {
    .schemes { grid-template-columns: minmax(0, 1fr); }
    .scheme + .scheme { border-left: 0; border-top: var(--border) solid var(--line); }
  }
</style>
