//! Ticket-local definitions stay in the ticket body. The partial index bounds
//! candidate reads; SQLite maintains it on every body edit, rename and deletion.
use super::*;
use crate::filter::Filter;
use crate::types::ScopedComponent;
use std::collections::{BTreeMap, BTreeSet};

const CANDIDATES: &str = "(instr(body,'local-only') > 0 OR instr(body,'needed-by') > 0) AND instr(body,'component') > 0";

pub(super) fn index(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(&format!("CREATE INDEX IF NOT EXISTS ticket_scoped_components ON tickets(id) WHERE {CANDIDATES}"))
}

fn problem(s: impl Into<String>) -> StoreError {
    StoreError::Filter(s.into())
}

/// Parse attributes as tokens so a legacy quoted preview value cannot grant scope.
pub(super) fn scope(mut options: &str) -> Result<Option<String>, StoreError> {
    if !options.contains("needed-by") && !options.contains("local-only") {
        return Ok(None);
    }
    let mut found = None;
    while !options.is_empty() {
        let end = options.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(options.len());
        if end == 0 {
            return Err(problem("invalid component attribute"));
        }
        let key = &options[..end];
        options = &options[end..];
        let value = if let Some(rest) = options.strip_prefix('=') {
            if let Some(q @ ('\'' | '"')) = rest.chars().next() {
                let end = rest[1..].find(q).ok_or_else(|| problem("unclosed component attribute"))? + 1;
                options = &rest[end + 1..];
                if !options.is_empty() && !options.starts_with(char::is_whitespace) {
                    return Err(problem("separate component attributes with whitespace"));
                }
                Some(&rest[1..end])
            } else {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                options = &rest[end..];
                Some(&rest[..end])
            }
        } else {
            None
        };
        options = options.trim_start();
        let rule = match (key, value) {
            ("local-only", None) => "local-only".to_string(),
            ("needed-by", Some(s)) if !s.trim().is_empty() => format!("needed-by={s}"),
            ("local-only" | "needed-by", _) => return Err(problem("expected local-only or needed-by=\"<filter>\"")),
            _ => continue,
        };
        if found.replace(rule).is_some() {
            return Err(problem("declare only one component scope"));
        }
    }
    Ok(found)
}

// Substitute relative predicates only at a word boundary outside quoted filter
// values. The resulting expression is parsed by the ordinary ticket language.
fn relative(text: &str, parent: bool, sibling: bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let c = rest.chars().next().unwrap();
        if c == '"' || c == '\'' {
            let mut escaped = false;
            let mut end = rest.len();
            for (i, ch) in rest[c.len_utf8()..].char_indices() {
                if ch == c && !escaped {
                    end = i + 2 * c.len_utf8();
                    break;
                }
                escaped = ch == '\\' && !escaped;
            }
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        if c.is_alphanumeric() || matches!(c, '-' | '_') {
            let n = rest.find(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '-' | '_'))).unwrap_or(rest.len());
            let word = &rest[..n];
            rest = &rest[n..];
            if matches!(word, "parent-of" | "sibling-of") && rest.starts_with(char::is_whitespace) {
                if let Some(tail) = rest.trim_start().strip_prefix("origin") {
                    if tail.is_empty() || tail.starts_with(|c: char| c.is_whitespace() || c == ')') {
                        let yes = if word == "parent-of" { parent } else { sibling };
                        out.push_str(if yes { "(blocked or not blocked)" } else { "(blocked and not blocked)" });
                        rest = tail;
                        continue;
                    }
                }
            }
            out.push_str(word);
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

fn definitions(body: &str) -> Result<Vec<ScopedComponent>, StoreError> {
    let mut defs = Vec::new();
    if !body.contains("local-only") && !body.contains("needed-by") {
        return Ok(defs);
    }
    let mut names = BTreeSet::new();
    let mut conflicts = BTreeSet::new();
    let mut result = Ok(());
    carried::visit(body, |name, options, profile, source| {
        if !names.insert(name.to_owned()) {
            conflicts.insert(name.to_owned());
        }
        match scope(options) {
            Ok(Some(scope)) if profile != carried::PROFILE_RHX => defs.push(ScopedComponent {
                name: name.into(),
                profile: profile.into(),
                version: revisions::hash(&source),
                source,
                scope,
                origin: Default::default(),
            }),
            Ok(Some(_)) => result = Err(problem(format!("{name}: scoped definitions require html or an element template"))),
            Err(e) => result = Err(problem(format!("{name}: {e}"))),
            _ => {}
        }
    });
    result?;
    if let Some(d) = defs.iter().find(|d| conflicts.contains(&d.name)) {
        return Err(problem(format!("duplicate scoped definition {}", d.name)));
    }
    Ok(defs)
}

fn scope_lens(cache: &Cache, org: Option<&crate::address::OrgId>, text: &str, parent: bool, sibling: bool) -> Result<Lens, StoreError> {
    let f = Filter::parse(&relative(text, parent, sibling)).map_err(|e| problem(e.to_string()))?;
    if f.groups.is_empty() {
        return Err(problem("needed-by requires a ticket predicate"));
    }
    let f = f
        .resolve(&mut |name| {
            org.and_then(|org| cache.saved.get(org.as_str(), name))
                .map(|row| row.filter.clone())
                .or_else(|| crate::saved_filters::default_text(name).map(str::to_owned))
        })
        .map_err(|e| problem(e.to_string()))?;
    Lens::reach(&f)
}

pub(super) fn validate(cache: &Cache, org: Option<&crate::address::OrgId>, body: &str) -> Result<(), StoreError> {
    for d in definitions(body)? {
        if let Some(text) = d.scope.strip_prefix("needed-by=") {
            crate::limits::check_filter(text).map_err(problem)?;
            scope_lens(cache, org, text, false, false).map_err(|e| problem(format!("{}: {e}", d.name)))?;
        }
    }
    Ok(())
}

impl Store {
    /// Resolve a placement in one reader's ticket reach. A definition on the
    /// placement wins. Two eligible shared definitions make that name ambiguous.
    pub async fn scoped_components(&self, who: &(impl Reader + ?Sized), id: &str) -> Result<(Vec<ScopedComponent>, Vec<String>), StoreError> {
        let seen = seen::Seen::of(who)?;
        let _serial = self.serial().await;
        let rows = self
            .readers
            .read(|conn| {
                let mut stmt = conn.prepare_cached(&format!("SELECT id,uid,body FROM tickets WHERE {CANDIDATES}"))?;
                let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
                Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
            })
            .await?;
        let cache = self.tickets.read().expect("store lock poisoned");
        let sees = seen.sees(&cache);
        let target = sees.resolve(id)?;
        let placed = cache.get(&target).ok_or_else(|| StoreError::NotFound(id.into()))?;
        let mut own = BTreeMap::new();
        let mut shared = BTreeMap::new();
        let mut ambiguous = BTreeSet::new();
        for (key, uid, body) in rows {
            let Some(origin) = cache.get(&key).filter(|r| r.uid.as_str() == uid && sees.id(&key)) else {
                continue;
            };
            let Ok(defs) = definitions(&body) else {
                continue;
            }; // fail closed on pre-existing malformed fences
            for mut d in defs {
                d.origin = origin.uid;
                if key == target {
                    own.insert(d.name.clone(), d);
                    continue;
                }
                let Some(text) = d.scope.strip_prefix("needed-by=") else {
                    continue;
                };
                let Some(org) = cache.shortcodes.org(&origin.shortcode) else { continue };
                if Some(org) != cache.shortcodes.org(&placed.shortcode) {
                    continue;
                }
                let parent = origin.parent.as_deref();
                let Ok(lens) = scope_lens(&cache, Some(org), text, parent == Some(target.as_str()), parent.is_some() && parent == placed.parent.as_deref())
                else {
                    continue;
                };
                let Ok(view) = lensed::lens_view(&cache, &lens) else { continue };
                if !view.contains(&placed.shortcode, placed.seq) {
                    continue;
                }
                let name = d.name.clone();
                if shared.insert(name.clone(), d).is_some() {
                    ambiguous.insert(name);
                }
            }
        }
        ambiguous.retain(|n| !own.contains_key(n));
        shared.extend(own);
        shared.retain(|n, _| !ambiguous.contains(n));
        Ok((shared.into_values().collect(), ambiguous.into_iter().collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests_reach::{new, single};

    fn fence(rule: &str, text: &str) -> String {
        format!("```component x-report html {rule}\n{text}\n```")
    }

    #[tokio::test]
    async fn saved_filters_belong_to_the_definitions_organization() {
        use crate::access::{Editor, On};
        use crate::address::OrgId;
        use crate::members::Scope;
        let s = Store::new();
        s.create_org(SYS, "acme", None).await.unwrap();
        let other = OrgId::new("acme").unwrap();
        s.save_filter(On::<Editor>::for_tests(Scope::Org(other.clone())), &other, "Reports", "kind build", "key:test".into()).await.unwrap();
        let scoped = fence("needed-by='saved \"Reports\"'", "chart");
        s.create(SYS, new("DEF", Kind::Scope, None, &[], "")).await.unwrap();
        assert!(s.create(SYS, new("DEF", Kind::Build, Some("DEF-1"), &[], &scoped)).await.is_err());
        assert!(s.amend(SYS.permit("DEF-1"), None, Some(scoped.clone())).await.is_err());
        let home = OrgId::hypermemetic();
        s.save_filter(On::<Editor>::for_tests(Scope::Org(home.clone())), &home, "Reports", "kind build", "key:test".into()).await.unwrap();
        s.amend(SYS.permit("DEF-1"), None, Some(scoped)).await.unwrap();
        s.create(SYS, new("DEF", Kind::Build, Some("DEF-1"), &[], "")).await.unwrap();
        assert_eq!(s.scoped_components(SYS, "DEF-2").await.unwrap().0[0].source, "chart\n");
    }

    #[tokio::test]
    async fn placement_follows_origin_grants_names_and_moves() {
        let s = Store::new();
        let share = "needed-by=\"parent-of origin or sibling-of origin\"";
        for (kind, parent, body) in [
            (Kind::Scope, None, String::new()),
            (Kind::Build, Some("DEF-1"), fence(share, "first")),
            (Kind::Build, Some("DEF-1"), String::new()),
            (Kind::Build, Some("DEF-1"), fence(share, "second")),
        ] {
            s.create(SYS, new("DEF", kind, parent, &[], &body)).await.unwrap();
        }
        let rows = s.scoped_components(SYS, "DEF-2").await.unwrap();
        assert!(rows.1.is_empty());
        assert_eq!(rows.0[0].source, "first\n");
        for id in ["DEF-1", "DEF-3"] {
            assert_eq!(s.scoped_components(SYS, id).await.unwrap().1, ["x-report"]);
        }
        assert!(s.scoped_components(&single("DEF-3"), "DEF-3").await.unwrap().0.is_empty());
        assert!(s.scoped_components(&single("DEF-3"), "DEF-2").await.is_err());
        s.amend(SYS.permit("DEF-4"), None, Some(fence("local-only", "mine"))).await.unwrap();
        assert_eq!(s.scoped_components(SYS, "DEF-3").await.unwrap().0[0].origin, rows.0[0].origin);
        s.set_parent(SYS.moving("DEF-3", "DEF-4")).await.unwrap();
        assert!(s.scoped_components(SYS, "DEF-3").await.unwrap().0.is_empty());
        s.amend(SYS.permit("DEF-2"), None, Some(fence("needed-by=\"under DEF-1 and kind build\"", "updated"))).await.unwrap();
        assert_eq!(s.scoped_components(SYS, "DEF-3").await.unwrap().0[0].source, "updated\n");
        for invalid in ["needed-by=\"nonsense\"", "local-only needed-by=ready", "needed-by=\"\""] {
            assert!(s.amend(SYS.permit("DEF-2"), None, Some(fence(invalid, "bad"))).await.is_err());
        }
        assert!(carried::read(&fence(share, "first")).is_empty());
        assert_eq!(carried::read(&fence("title=\"local-only demo\"", "first")).len(), 1);
    }
}
