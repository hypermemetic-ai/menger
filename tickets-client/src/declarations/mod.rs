//! Each macro holds one Plexus activation declaration. The server expands it in
//! its implementation module, where its storage helpers are in scope. Clients
//! expand the same declaration with the server implementation disabled.
mod tickets;
mod orgs;
mod inputs;
mod commits;
mod nav;
mod filters;
mod work;
mod subtasks;
mod revisions;
