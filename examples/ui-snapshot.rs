//! Move one channel's component definitions and composition between Menger UI stores.
use anyhow::{bail, ensure, Context, Result};
use clap::{Parser, Subcommand};
use plexus_ui_service::store::{files_of_bundle, hash_of};
use plexus_ui_service::{live_pointer, Keep, NewVersion, UiStore};
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Save a consistent view of a running or stopped UI database into a new directory.
    Export {
        ui_db: PathBuf,
        directory: PathBuf,
        #[arg(long, default_value = "default")]
        channel: String,
        /// Also keep an exact version pinned by external data, such as a note.
        #[arg(long = "include-version")]
        extra: Vec<String>,
    },
    /// Verify a trusted repository snapshot and create a new UI database.
    Restore { directory: PathBuf, ui_db: PathBuf },
}

#[derive(Serialize, Deserialize)]
struct Version {
    manifest: String,
    commit: Option<String>,
    pushed_by: String,
    pushed_at: i64,
    uploaded: String,
    signer: Option<String>,
    signature: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    format: u32,
    channel: String,
    versions: BTreeMap<String, Version>,
    rows: BTreeMap<String, Vec<Value>>,
}

// Only the current configuration travels. The framework creates the destination
// schema and file index. SQL identifiers below are compile-time constants.
const TABLES: &[(&str, &str, &str)] = &[
    ("ui_pointer", "name hash", "name"),
    (
        "ui_slots",
        "layout slot component version_hash follow",
        "layout,slot",
    ),
    ("ui_routes", "pattern component set_by set_at", "pattern"),
    (
        "ui_authored",
        "author name profile version source uses by_name at seq signer signature",
        "author,name",
    ),
    ("ui_labels", "hash label", "hash"),
    ("ui_tags", "hash tag", "hash,tag"),
];

fn read_rows(
    db: &Connection,
    table: &str,
    fields: &str,
    order: &str,
    channel: &str,
) -> Result<Vec<Value>> {
    let pairs = fields
        .split_whitespace()
        .map(|f| format!("'{f}',{f}"))
        .collect::<Vec<_>>()
        .join(",");
    let filter = if table == "ui_pointer" {
        " WHERE name=?1 OR name GLOB 'bundle:*'"
    } else {
        ""
    };
    let mut stmt = db.prepare(&format!(
        "SELECT json_object({pairs}) FROM {table}{filter} ORDER BY {order}"
    ))?;
    let live = live_pointer(channel);
    let mut rows = if filter.is_empty() {
        stmt.query([])?
    } else {
        stmt.query([live])?
    };
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push(serde_json::from_str(&row.get::<_, String>(0)?)?);
    }
    Ok(out)
}

fn checked_hash(hash: &str) -> Result<&str> {
    ensure!(
        hash.len() == 64
            && hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "invalid full version hash: {hash}"
    );
    Ok(hash)
}

fn field<'a>(row: &'a Value, name: &str) -> Result<&'a str> {
    row[name]
        .as_str()
        .with_context(|| format!("missing {name}"))
}

impl Snapshot {
    fn references(&self) -> Result<BTreeSet<String>> {
        let mut hashes = BTreeSet::new();
        let live = live_pointer(&self.channel);
        for row in &self.rows["ui_pointer"] {
            let name = field(row, "name")?;
            ensure!(
                name == live || name.starts_with("bundle:"),
                "unexpected pointer {name}"
            );
            hashes.insert(field(row, "hash")?.to_owned());
        }
        for row in &self.rows["ui_slots"] {
            hashes.insert(field(row, "version_hash")?.to_owned());
        }
        for row in &self.rows["ui_authored"] {
            let version = field(row, "version")?;
            match field(row, "profile")? {
                "html/1" | "element/1" => ensure!(
                    hash_of(field(row, "source")?.as_bytes()) == version,
                    "authored source hash mismatch"
                ),
                "rhx/1" => {
                    hashes.insert(version.to_owned());
                }
                profile => bail!("unknown personal component profile {profile}"),
            }
        }
        Ok(hashes)
    }
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn export(db: &Path, directory: &Path, channel: String, extra: Vec<String>) -> Result<()> {
    ensure!(
        !directory.try_exists()?,
        "snapshot directory already exists: {}",
        directory.display()
    );
    let mut conn = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let tx = conn.transaction()?;
    let mut snapshot = Snapshot {
        format: 1,
        channel,
        versions: BTreeMap::new(),
        rows: BTreeMap::new(),
    };
    for &(table, fields, order) in TABLES {
        snapshot.rows.insert(
            table.into(),
            read_rows(&tx, table, fields, order, &snapshot.channel)?,
        );
    }
    ensure!(
        snapshot.rows["ui_pointer"]
            .iter()
            .any(|r| r["name"] == live_pointer(&snapshot.channel)),
        "no live UI on channel {}",
        snapshot.channel
    );
    let mut hashes = snapshot.references()?;
    hashes.extend(extra);
    for table in ["ui_tags", "ui_labels"] {
        snapshot
            .rows
            .get_mut(table)
            .unwrap()
            .retain(|r| r["hash"].as_str().is_some_and(|h| hashes.contains(h)));
    }

    let stage = tempfile::tempdir_in(parent(directory))?;
    fs::create_dir(stage.path().join("bundles"))?;
    for hash in hashes {
        checked_hash(&hash)?;
        let sql = "SELECT bundle, manifest, commit_hash, pushed_by, pushed_at,
                          COALESCE(uploaded, hash), signer, signature
                   FROM ui_versions WHERE hash = ?1";
        let (bytes, version) = tx
            .query_row(sql, [&hash], |row| {
                let version = Version {
                    manifest: row.get(1)?,
                    commit: row.get(2)?,
                    pushed_by: row.get(3)?,
                    pushed_at: row.get(4)?,
                    uploaded: row.get(5)?,
                    signer: row.get(6)?,
                    signature: row.get(7)?,
                };
                Ok((row.get::<_, Vec<u8>>(0)?, version))
            })
            .with_context(|| format!("reading kept version {hash}"))?;
        ensure!(hash_of(&bytes) == hash, "stored bytes differ from {hash}");
        fs::write(
            stage.path().join("bundles").join(format!("{hash}.tar")),
            &bytes,
        )?;
        // Read-only source view for Git. Only regular files below src/ can become paths.
        for (file, body) in files_of_bundle(&bytes) {
            if let Some(relative) = file.strip_prefix("src/") {
                let path = Path::new(relative);
                ensure!(
                    !relative.is_empty()
                        && path.components().all(|c| matches!(c, Component::Normal(_))),
                    "invalid source path {file}"
                );
                let out = stage.path().join("sources").join(&hash).join(path);
                fs::create_dir_all(parent(&out))?;
                fs::write(out, body)?;
            }
        }
        snapshot.versions.insert(hash, version);
    }
    tx.commit()?;
    let mut manifest = serde_json::to_string_pretty(&snapshot)?;
    manifest.push('\n');
    fs::write(stage.path().join("snapshot.json"), manifest)?;
    fs::rename(stage.path(), directory)?;
    println!(
        "Exported {} bundles to {}",
        snapshot.versions.len(),
        directory.display()
    );
    Ok(())
}

fn restore(directory: &Path, target: &Path) -> Result<()> {
    ensure!(
        !target.try_exists()?,
        "destination already exists: {}",
        target.display()
    );
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = target.as_os_str().to_owned();
        sidecar.push(suffix);
        ensure!(
            !Path::new(&sidecar).try_exists()?,
            "destination has a SQLite {suffix} file"
        );
    }
    let snapshot: Snapshot = serde_json::from_slice(&fs::read(directory.join("snapshot.json"))?)?;
    ensure!(
        snapshot.format == 1,
        "unsupported snapshot format {}",
        snapshot.format
    );
    for &(table, _, _) in TABLES {
        ensure!(
            snapshot.rows.contains_key(table),
            "snapshot missing {table}"
        );
    }
    ensure!(
        snapshot.rows.len() == TABLES.len(),
        "unexpected snapshot tables"
    );
    for h in snapshot.references()? {
        ensure!(
            snapshot.versions.contains_key(&h),
            "missing referenced version {h}"
        );
    }
    ensure!(
        snapshot.rows["ui_pointer"]
            .iter()
            .any(|r| r["name"] == live_pointer(&snapshot.channel)),
        "snapshot missing its live pointer"
    );

    let stage = tempfile::tempdir_in(parent(target))?;
    let file = stage.path().join("ui.db");
    let store = UiStore::open_channel(&file, &snapshot.channel)?;
    for (hash, meta) in snapshot.versions {
        checked_hash(&hash)?;
        let bundle = fs::read(directory.join("bundles").join(format!("{hash}.tar")))?;
        ensure!(hash_of(&bundle) == hash, "bundle hash mismatch for {hash}");
        let keep = Keep {
            live: false,
            aside_moves_name: false,
            signer: meta.signer,
            signature: meta.signature,
            ..Keep::default()
        };
        store.push_kept(
            NewVersion {
                bundle,
                manifest: meta.manifest,
                commit: meta.commit,
                pushed_by: meta.pushed_by,
                pushed_at: meta.pushed_at,
            },
            &meta.uploaded,
            &keep,
        )?;
    }
    drop(store);
    let mut db = Connection::open(&file)?;
    db.pragma_update(None, "foreign_keys", true)?;
    let tx = db.transaction()?;
    for &(table, fields, _) in TABLES {
        let columns = fields.split_whitespace().collect::<Vec<_>>();
        let values = columns
            .iter()
            .map(|f| format!("json_extract(?1,'$.{f}')"))
            .collect::<Vec<_>>()
            .join(",");
        let mut insert = tx.prepare(&format!(
            "INSERT INTO {table}({}) VALUES ({values})",
            columns.join(",")
        ))?;
        for row in &snapshot.rows[table] {
            insert.execute(params![row.to_string()])?;
        }
    }
    tx.commit()?;
    // Finish WAL writes before installing the one self-contained file. A hard link
    // creates the destination atomically and fails if another restore got there first.
    db.close().map_err(|(_, e)| e)?;
    fs::hard_link(&file, target)?;
    println!(
        "Restored {} (start Menger with --ui-channel {})",
        target.display(),
        snapshot.channel
    );
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Export {
            ui_db,
            directory,
            channel,
            extra,
        } => export(&ui_db, &directory, channel, extra),
        Command::Restore { directory, ui_db } => restore(&directory, &ui_db),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plexus_ui_service::store::OwnComponent;
    use serde_json::json;

    fn push(store: &UiStore, name: Option<&str>, component: &str) -> Result<String> {
        let mut manifest = json!({
            "abi": "engine/1", "contract": "unknown",
            "components": { (component): { "profile": "svelte/1" } },
            "slots": { "board": { "nav": component } }
        });
        if let Some(name) = name {
            manifest["name"] = json!(name);
        }
        let manifest = manifest.to_string();
        let mut entries = vec![
            ("manifest.json", manifest.as_str()),
            ("src/card.svelte", component),
        ];
        if name.is_none() {
            entries.push(("index.html", component));
        }
        let mut tar = tar::Builder::new(Vec::new());
        for (path, value) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(value.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, path, value.as_bytes())?;
        }
        let bundle = tar.into_inner()?;
        let hash = hash_of(&bundle);
        let version = NewVersion {
            bundle,
            manifest,
            commit: None,
            pushed_by: "test".into(),
            pushed_at: 1,
        };
        Ok(store.push_uploaded(version, &hash, name.is_none())?.version)
    }

    #[test]
    fn restores_one_channel_including_a_follower_behind_its_named_head() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("source.db");
        let source = UiStore::open_channel(&db, "test")?;
        let other = UiStore::open_channel(&db, "prod")?;
        let other_live = push(&other, None, "prod-only")?;
        let external_pin = push(&source, None, "note-card")?;
        source.tag(&external_pin, Some("note-card"), &["notes".into()], &[])?;
        let live = push(&source, None, "app")?;
        let pin = push(&source, Some("cards"), "card")?;
        source.slots_set("board", "nav", "card", None, Some("cards"))?;
        let head = push(&source, Some("cards"), "next")?;
        source.routes_set("#/home", "app", "owner")?;
        let text = "<p>personal</p>";
        source.own_put(
            "author",
            "Author",
            &[OwnComponent {
                name: "personal".into(),
                profile: "html/1".into(),
                source: text.into(),
                version: hash_of(text.as_bytes()),
                uses: vec![],
                signer: "fixture".into(),
                signature: "fixture".into(),
            }],
        )?;
        source.set_preview("author", Some(&other_live))?;
        let snapshot = dir.path().join("snapshot");
        export(&db, &snapshot, "test".into(), vec![external_pin.clone()])?;
        let destination = dir.path().join("destination.db");
        restore(&snapshot, &destination)?;
        let copy = UiStore::open_channel(&destination, "test")?;
        assert_eq!(copy.pointer()?.unwrap().hash, live);
        assert!(copy.bundle(&other_live)?.is_none());
        assert_eq!(copy.bundle(&external_pin)?, source.bundle(&external_pin)?);
        assert!(copy.preview_of("author")?.is_none());
        assert_eq!(copy.named("cards")?.unwrap(), head);
        assert_eq!(copy.slots_list(None)?[0].version, pin);
        assert_eq!(copy.slots_list(None)?, source.slots_list(None)?);
        assert_eq!(copy.routes_list()?, source.routes_list()?);
        assert_eq!(
            copy.own_get("author", "personal")?,
            source.own_get("author", "personal")?
        );
        assert_eq!(copy.files_of(&live)?, source.files_of(&live)?);
        let second = dir.path().join("second");
        export(&destination, &second, "test".into(), vec![external_pin])?;
        assert_eq!(
            fs::read(snapshot.join("snapshot.json"))?,
            fs::read(second.join("snapshot.json"))?
        );
        assert!(restore(&snapshot, &destination).is_err());
        let tar = snapshot.join("bundles").join(format!("{live}.tar"));
        fs::write(tar, b"corrupted in transit")?;
        let failed = dir.path().join("failed.db");
        assert!(restore(&snapshot, &failed)
            .unwrap_err()
            .to_string()
            .contains("bundle hash mismatch"));
        assert!(!failed.exists());
        Ok(())
    }
}
