//! Local CLI only. Share the desktop's v1 records, lock file and atomic replacement protocol.
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

const LIMIT: usize = 32 * 1024 * 1024;
const FILE: &str = "workspace.json";

#[derive(Args)]
pub struct Storage {
    /// Use a separate private library directory instead of DMT desktop's library.
    #[arg(long, global = true)]
    dir: Option<PathBuf>,
    /// Allow first creation of the desktop workspace. Migrate older desktop data first.
    #[arg(long, global = true)]
    init: bool,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Show capacity, available disk space and counts without exposing individual records.
    Status {
        /// Include the absolute local storage path.
        #[arg(long)]
        show_path: bool,
    },
    /// Save profiles for selected files. Existing fingerprints keep their original profiles.
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Save a validated offer locally. Does not grant rights or publish it.
    AddOffer { file: PathBuf },
    /// Write a validated backup to a new file.
    Backup { output: PathBuf },
    /// Preserve unreadable workspace bytes in a new file, without modifying the workspace.
    Recover { output: PathBuf },
    /// Preview replacement from a trusted backup.
    Restore {
        backup: PathBuf,
        /// Replace all profiles and offers.
        #[arg(long)]
        apply: bool,
        /// For damaged records only: save the old bytes to a new file before replacement.
        #[arg(long, requires = "apply")]
        preserve_invalid: Option<PathBuf>,
    },
    /// Preview removal of records only. Never deletes original files.
    Clean {
        #[arg(value_enum)]
        scope: Scope,
        /// Commit the removal.
        #[arg(long)]
        apply: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Scope {
    Unlisted,
    Profiles,
    Offers,
    All,
}

#[derive(Deserialize, Serialize)]
struct Workspace {
    #[serde(default = "version")]
    version: u8,
    files: Vec<Value>,
    offers: Vec<Value>,
}
fn version() -> u8 {
    1
}

fn bounded(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => ensure!(meta.is_file(), "Expected a regular workspace file"),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let mut buf = Vec::new();
    File::open(path)?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut buf)?;
    ensure!(
        buf.len() <= LIMIT,
        "Workspace exceeds 32 MiB; preserve the file manually"
    );
    Ok(Some(buf))
}

fn write(path: &Path, bytes: &[u8], replace: bool) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    if replace {
        temp.persist(path)
            .context("Cannot replace workspace; check disk space and permissions")?;
    } else {
        temp.persist_noclobber(path)
            .context("Choose a new backup filename in a writable directory")?;
    }
    #[cfg(unix)]
    if let Ok(directory) = File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

fn integer(v: &Value, min: u64, max: u64) -> Result<u64> {
    v.as_u64()
        .filter(|n| (min..=max).contains(n))
        .context("Invalid profile statistic")
}

// Only retain the fields DMT uses. In particular, never copy arbitrary content from backups.
fn checked_profile(p: &Value) -> Result<Value> {
    let hash = p["hash"].as_str().context("Missing fingerprint")?;
    ensure!(
        hash.len() == 64
            && hash
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "Invalid fingerprint"
    );
    ensure!(
        p["name"].as_str().is_some_and(|s| !s.is_empty()),
        "Missing filename"
    );
    let bytes = integer(&p["bytes"], 1, 64 * 1024 * 1024)?;
    let mut out = json!({"name":p["name"],"hash":hash,"bytes":bytes,"count":null,"columns":null,"score":null});
    if p["scores"].is_null() {
        ensure!(
            ["score", "count", "columns"].iter().all(|k| p[k].is_null()),
            "Incomplete table"
        );
        let kind = if p["type"].is_null() {
            "File"
        } else {
            p["type"].as_str().context("Invalid file type")?
        };
        ensure!(
            matches!(kind, "Photo" | "Audio" | "Video" | "Text" | "File"),
            "Invalid file type"
        );
        out["type"] = json!(kind);
        for k in ["seconds", "width", "height", "lines", "characters"] {
            if let Some(v) = p.get(k) {
                ensure!(
                    v.is_null() || v.as_f64().is_some_and(|n| n >= 0.),
                    "Invalid media statistic"
                );
                out[k] = v.clone();
            }
        }
    } else {
        let count = integer(&p["count"], 1, 100000)?;
        let cols = integer(&p["columns"], 2, 256)?;
        ensure!(
            count * cols <= 1000000 && bytes <= 8 * 1024 * 1024,
            "Invalid table size"
        );
        integer(&p["score"], 0, 100)?;
        integer(&p["missing"], 0, count * cols)?;
        integer(&p["duplicates"], 0, count)?;
        integer(&p["irregular"], 0, count)?;
        ensure!(
            p["scores"].as_array().is_some_and(|a| a.len() == 3
                && a.iter()
                    .all(|v| v.as_f64().is_some_and(|n| (0.0..=100.0).contains(&n)))),
            "Invalid scores"
        );
        for k in [
            "count",
            "columns",
            "score",
            "missing",
            "duplicates",
            "irregular",
            "scores",
        ] {
            out[k] = p[k].clone();
        }
    }
    Ok(out)
}

impl Workspace {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let mut db: Self =
            serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes))
                .context("Invalid workspace JSON")?;
        ensure!(db.version == 1, "Unsupported DMT workspace version");
        let mut seen = HashSet::new();
        for p in &mut db.files {
            *p = checked_profile(p)?;
            ensure!(
                seen.insert(p["hash"].clone()),
                "Duplicate profile fingerprint"
            );
        }
        for offer in &mut db.offers {
            *offer = dmt_cli::offer(offer)?;
        }
        Ok(db)
    }
    fn encoded(&self) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec(self)?;
        ensure!(
            bytes.len() <= LIMIT,
            "Workspace exceeds 32 MiB. Back up and clean records first."
        );
        Ok(bytes)
    }
    fn offered(&self) -> HashSet<&str> {
        self.offers
            .iter()
            .filter_map(|o| o["hash"].as_str())
            .collect()
    }
    fn summary(&self) -> Value {
        let offered = self.offered();
        let unlisted = self
            .files
            .iter()
            .filter(|p| !offered.contains(p["hash"].as_str().unwrap()))
            .count();
        let indexed: u64 = self
            .files
            .iter()
            .map(|p| p["bytes"].as_u64().unwrap())
            .sum();
        json!({"profiles":self.files.len(),"offers":self.offers.len(),"unlisted":unlisted,"indexed_bytes":indexed})
    }
    fn import(&mut self, files: Vec<PathBuf>) -> Result<()> {
        let mut seen: HashSet<_> = self.files.iter().map(|p| p["hash"].clone()).collect();
        let mut new = Vec::new();
        let mut bytes = self.encoded()?.len();
        for path in files {
            let mut p = dmt_cli::profile(&path, None)?;
            if !seen.insert(p["hash"].clone()) {
                continue;
            }
            p["name"] = json!(
                path.file_name()
                    .and_then(|n| n.to_str())
                    .context("Expected a UTF-8 filename")?
            );
            let p = checked_profile(&p)?;
            bytes += serde_json::to_vec(&p)?.len();
            ensure!(bytes <= LIMIT, "Workspace exceeds 32 MiB");
            new.push(p);
        }
        new.append(&mut self.files);
        self.files = new;
        Ok(())
    }
}

impl Storage {
    pub fn run(self) -> Result<Value> {
        let explicit = self.dir.is_some();
        let dir = match self.dir {
            Some(dir) => std::path::absolute(dir)?,
            None => dirs::data_local_dir()
                .context("No application data directory")?
                .join("ai.ipto.dmt.desktop")
                .join("library"),
        };
        let path = dir.join(FILE);
        let raw = bounded(&path)?;
        let export_copy = |output: &Path, data: &[u8]| -> Result<()> {
            if let Some(parent) = std::path::absolute(output)?.parent() {
                ensure!(
                    !dir.exists() || parent.canonicalize()? != dir.canonicalize()?,
                    "Choose a backup destination outside the workspace directory"
                );
            }
            write(output, data, false)
        };
        if let Action::Recover { output } = &self.command {
            let bytes = raw.as_deref().context("No workspace to recover")?;
            export_copy(output, bytes)?;
            return Ok(json!({"recovered_bytes":bytes.len(),"validated":false}));
        }
        let mut invalid = false;
        let empty = || Workspace {
            version: 1,
            files: vec![],
            offers: vec![],
        };
        let mut db = match raw.as_deref().map(Workspace::parse).transpose() {
            Ok(data) => data.unwrap_or_else(empty),
            Err(_) if matches!(self.command, Action::Restore { .. }) => {
                invalid = true;
                empty()
            }
            Err(e) => {
                return Err(e.context(
                    "Cannot open workspace. Use storage recover to preserve the original.",
                ));
            }
        };
        let before = if invalid { Value::Null } else { db.summary() };
        let mut preserve = None;
        let apply = match self.command {
            Action::Status { show_path } => {
                let mut report = before;
                let size = raw.as_ref().map_or(0, Vec::len);
                let free = dir
                    .ancestors()
                    .find(|p| p.is_dir())
                    .and_then(|p| fs2::available_space(p).ok());
                report["exists"] = json!(raw.is_some());
                report["workspace_bytes"] = json!(size);
                report["limit_bytes"] = json!(LIMIT);
                report["free_disk_bytes"] = json!(free);
                report["low_space"] =
                    json!(size >= LIMIT * 4 / 5 || free.is_some_and(|n| n < 2 * LIMIT as u64));
                if show_path {
                    report["path"] = json!(path);
                }
                return Ok(report);
            }
            Action::Backup { output } => {
                ensure!(raw.is_some(), "No workspace to back up");
                let bytes = db.encoded()?;
                export_copy(&output, &bytes)?;
                return Ok(json!({"backup_bytes":bytes.len(),"records":before}));
            }
            Action::Import { files } => {
                db.import(files)?;
                true
            }
            Action::AddOffer { file } => {
                let offer = dmt_cli::offer(&dmt_cli::document(&file)?)?;
                if !db.offers.contains(&offer) {
                    db.offers.insert(0, offer);
                }
                true
            }
            Action::Restore {
                backup,
                apply,
                preserve_invalid,
            } => {
                db = Workspace::parse(&bounded(&backup)?.context("Backup not found")?)?;
                ensure!(
                    !invalid || !apply || preserve_invalid.is_some(),
                    "Unreadable workspace: specify --preserve-invalid NEW_FILE to keep a recovery copy"
                );
                preserve = preserve_invalid;
                apply
            }
            Action::Clean { scope, apply } => {
                ensure!(raw.is_some(), "No workspace to clean");
                match scope {
                    Scope::All => db = empty(),
                    Scope::Profiles => db.files.clear(),
                    Scope::Offers => db.offers.clear(),
                    Scope::Unlisted => {
                        let offered: HashSet<_> = db.offers.iter().map(|o| &o["hash"]).collect();
                        db.files.retain(|p| offered.contains(&p["hash"]));
                    }
                }
                apply
            }
            Action::Recover { .. } => unreachable!(),
        };
        let bytes = db.encoded()?;
        if apply {
            ensure!(
                raw.is_some() || explicit || self.init,
                "No desktop workspace. Open the updated desktop to migrate older records first, or use --init for a new library."
            );
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(&dir)?;
            let lock = File::options()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(dir.join("workspace.lock"))?;
            fs2::FileExt::try_lock_exclusive(&lock).context("Storage is busy. Try again.")?;
            ensure!(
                bounded(&path)? == raw,
                "Workspace changed. Review storage status and try again."
            );
            if invalid {
                export_copy(preserve.as_ref().unwrap(), raw.as_deref().unwrap())?;
            }
            write(&path, &bytes, true)?;
        }
        Ok(
            json!({"applied":apply,"before":before,"after":db.summary(),"after_bytes":bytes.len(),"needs_recovery_copy":invalid}),
        )
    }
}
