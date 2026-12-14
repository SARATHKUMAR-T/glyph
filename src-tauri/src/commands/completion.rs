//! Local data sources for the terminal's ghost-text auto-complete (see
//! `src/lib/terminal/completion` on the frontend, which does the ranking):
//! the user's shell history files plus Glyph's own command log, files and
//! folders under the pane's working directory, and `~/.ssh/config` hosts.
//! Everything stays on this machine.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::terminal::manager::TerminalManager;

/// Most distinct commands handed to the frontend (newest kept).
const MAX_HISTORY_ENTRIES: usize = 20_000;
/// Glyph's own command log is trimmed back to this many lines once it
/// grows past `LOG_TRIM_BYTES`.
const LOG_KEEP_LINES: usize = 5_000;
const LOG_TRIM_BYTES: u64 = 1024 * 1024;
/// Most folders remembered per command (for the same-folder ranking bonus).
const MAX_CWDS_PER_COMMAND: usize = 8;
/// Most matches `completion_paths` returns.
const MAX_PATH_ENTRIES: usize = 200;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub command: String,
    /// How many times it appears across all history sources.
    pub count: u32,
    /// Position of its newest use; higher is more recent.
    pub last: u32,
    /// Folders it was run in, newest last (only known for commands run in
    /// Glyph — shell history files don't record them).
    pub cwds: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct LogLine {
    /// Command line.
    c: String,
    /// Working directory, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    d: Option<String>,
    /// Unix seconds.
    #[serde(default)]
    t: u64,
}

type SourceStamps = Vec<(PathBuf, Option<SystemTime>)>;

#[derive(Default)]
pub struct CompletionState {
    log_path: Mutex<Option<PathBuf>>,
    cache: Mutex<Option<(SourceStamps, Arc<Vec<HistoryEntry>>)>>,
}

impl CompletionState {
    pub fn set_log_path(&self, path: PathBuf) {
        if let Ok(mut slot) = self.log_path.lock() {
            *slot = Some(path);
        }
    }

    fn log_path(&self) -> Option<PathBuf> {
        self.log_path.lock().ok().and_then(|slot| slot.clone())
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Shell history files, oldest-considered first: entries from later files
/// count as more recent when merged.
fn shell_history_files() -> Vec<(PathBuf, HistoryFormat)> {
    let mut files = Vec::new();
    if let Some(home) = home_dir() {
        files.push((home.join(".bash_history"), HistoryFormat::Plain));
        files.push((home.join(".zsh_history"), HistoryFormat::Zsh));
        files.push((home.join(".local/share/fish/fish_history"), HistoryFormat::Fish));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        files.push((
            PathBuf::from(appdata).join("Microsoft/Windows/PowerShell/PSReadLine/ConsoleHost_history.txt"),
            HistoryFormat::Plain,
        ));
    }
    files
}

#[derive(Clone, Copy)]
enum HistoryFormat {
    Plain,
    Zsh,
    Fish,
}

/// bash / PowerShell: one command per line; bash's `#<timestamp>` lines
/// (written with HISTTIMEFORMAT set) are skipped.
fn parse_plain_history(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !(line.starts_with('#') && line[1..].chars().all(|c| c.is_ascii_digit())))
        .map(str::to_string)
        .collect()
}

/// zsh: plain lines or extended `: <start>:<elapsed>;<command>` lines; a
/// line ending in `\` continues the command on the next line.
fn parse_zsh_history(text: &str) -> Vec<String> {
    let mut commands = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let line = match pending.take() {
            Some(mut previous) => {
                previous.push('\n');
                previous.push_str(line);
                previous
            }
            None => strip_zsh_extended_prefix(line).to_string(),
        };
        if let Some(stripped) = line.strip_suffix('\\') {
            pending = Some(stripped.to_string());
            continue;
        }
        commands.push(line);
    }
    if let Some(rest) = pending {
        commands.push(rest);
    }
    commands
}

fn strip_zsh_extended_prefix(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix(": ") {
        if let Some(semicolon) = rest.find(';') {
            let stamp = &rest[..semicolon];
            if stamp.chars().all(|c| c.is_ascii_digit() || c == ':') {
                return &rest[semicolon + 1..];
            }
        }
    }
    line
}

/// fish: YAML-ish `- cmd: <command>` records, with `\\` and `\n` escapes.
fn parse_fish_history(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("- cmd: "))
        .map(|command| {
            let mut out = String::with_capacity(command.len());
            let mut chars = command.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some('n') => out.push('\n'),
                        Some('\\') => out.push('\\'),
                        Some(other) => {
                            out.push('\\');
                            out.push(other);
                        }
                        None => out.push('\\'),
                    }
                } else {
                    out.push(c);
                }
            }
            out
        })
        .collect()
}

fn parse_glyph_log(text: &str) -> Vec<(String, Option<String>)> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<LogLine>(line).ok())
        .map(|entry| (entry.c, entry.d))
        .collect()
}

/// Folds commands (oldest first) into distinct, ranked entries. Multi-line
/// and blank commands are dropped: a ghost-text suggestion is one line.
fn merge_history(commands: impl IntoIterator<Item = (String, Option<String>)>) -> Vec<HistoryEntry> {
    let mut entries: Vec<HistoryEntry> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut position: u32 = 0;
    for (command, cwd) in commands {
        let command = command.trim();
        if command.is_empty() || command.contains('\n') {
            continue;
        }
        position += 1;
        let slot = *index.entry(command.to_string()).or_insert_with(|| {
            entries.push(HistoryEntry { command: command.to_string(), count: 0, last: 0, cwds: Vec::new() });
            entries.len() - 1
        });
        let entry = &mut entries[slot];
        entry.count += 1;
        entry.last = position;
        if let Some(cwd) = cwd {
            entry.cwds.retain(|existing| existing != &cwd);
            entry.cwds.push(cwd);
            if entry.cwds.len() > MAX_CWDS_PER_COMMAND {
                entry.cwds.remove(0);
            }
        }
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.last));
    entries.truncate(MAX_HISTORY_ENTRIES);
    entries
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

fn load_history(sources: &[(PathBuf, HistoryFormat)], log: Option<&Path>) -> Vec<HistoryEntry> {
    let mut commands: Vec<(String, Option<String>)> = Vec::new();
    for (path, format) in sources {
        // History files aren't guaranteed UTF-8 (zsh metafies bytes).
        let Ok(bytes) = fs::read(path) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let parsed = match format {
            HistoryFormat::Plain => parse_plain_history(&text),
            HistoryFormat::Zsh => parse_zsh_history(&text),
            HistoryFormat::Fish => parse_fish_history(&text),
        };
        commands.extend(parsed.into_iter().map(|command| (command, None)));
    }
    if let Some(log) = log {
        if let Ok(text) = fs::read_to_string(log) {
            commands.extend(parse_glyph_log(&text));
        }
    }
    merge_history(commands)
}

/// Every history entry, newest first. Cached; re-read only when one of the
/// source files changes.
#[tauri::command(async)]
pub fn completion_history(state: State<'_, CompletionState>) -> Vec<HistoryEntry> {
    let sources = shell_history_files();
    let log = state.log_path();
    let mut stamps: SourceStamps = sources.iter().map(|(path, _)| (path.clone(), modified(path))).collect();
    if let Some(log) = &log {
        stamps.push((log.clone(), modified(log)));
    }

    if let Ok(cache) = state.cache.lock() {
        if let Some((cached_stamps, entries)) = cache.as_ref() {
            if *cached_stamps == stamps {
                return entries.as_ref().clone();
            }
        }
    }

    let entries = Arc::new(load_history(&sources, log.as_deref()));
    if let Ok(mut cache) = state.cache.lock() {
        *cache = Some((stamps, entries.clone()));
    }
    entries.as_ref().clone()
}

/// Appends a command run in Glyph (with its folder) to Glyph's own log.
#[tauri::command(async)]
pub fn completion_record(state: State<'_, CompletionState>, command: String, cwd: Option<String>) -> Result<(), String> {
    let command = command.trim();
    if command.is_empty() || command.contains('\n') {
        return Ok(());
    }
    let Some(path) = state.log_path() else { return Ok(()) };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let line = LogLine {
        c: command.to_string(),
        d: cwd.filter(|d| !d.is_empty()),
        t: SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
    };
    let mut json = serde_json::to_string(&line).map_err(|e| e.to_string())?;
    json.push('\n');
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
    drop(file);

    if fs::metadata(&path).map(|m| m.len() > LOG_TRIM_BYTES).unwrap_or(false) {
        if let Ok(text) = fs::read_to_string(&path) {
            let lines: Vec<&str> = text.lines().collect();
            let keep = &lines[lines.len().saturating_sub(LOG_KEEP_LINES)..];
            let _ = fs::write(&path, format!("{}\n", keep.join("\n")));
        }
    }
    Ok(())
}

/// Whether the shell is idle at its prompt (no foreground job) and its
/// current folder — what the auto-complete needs before suggesting.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionContext {
    pub shell_idle: bool,
    pub cwd: Option<String>,
}

#[tauri::command(rename_all = "camelCase", async)]
pub fn completion_context(manager: State<'_, TerminalManager>, session_id: String) -> Result<CompletionContext, String> {
    let foreground = manager.foreground_command(&session_id).map_err(|e| e.to_string())?;
    let cwd = manager.get_terminal_cwd(&session_id).unwrap_or(None);
    Ok(CompletionContext { shell_idle: foreground.is_none(), cwd })
}

/// Splits a typed path into the folder to list (resolved against `cwd`,
/// with `~` expanded) and the typed text that stays in front of each match.
fn resolve_partial(partial: &str, cwd: &Path, home: Option<&Path>) -> Option<(PathBuf, String, String)> {
    let (typed_dir, name_prefix) = match partial.rfind('/') {
        Some(slash) => (&partial[..=slash], &partial[slash + 1..]),
        None => ("", partial),
    };
    let dir = if typed_dir.is_empty() {
        cwd.to_path_buf()
    } else if typed_dir == "~/" || typed_dir.starts_with("~/") {
        home?.join(&typed_dir[2..])
    } else if Path::new(typed_dir).is_absolute() {
        PathBuf::from(typed_dir)
    } else {
        cwd.join(typed_dir)
    };
    Some((dir, typed_dir.to_string(), name_prefix.to_string()))
}

fn list_matches(dir: &Path, typed_dir: &str, name_prefix: &str, dirs_only: bool) -> Vec<String> {
    let Ok(read) = fs::read_dir(dir) else { return Vec::new() };
    let show_hidden = name_prefix.starts_with('.');
    let mut matches: Vec<String> = read
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(name_prefix) || (!show_hidden && name.starts_with('.')) {
                return None;
            }
            // Follows symlinks, so a link to a folder completes as one.
            let is_dir = entry.path().is_dir();
            if dirs_only && !is_dir {
                return None;
            }
            Some(format!("{typed_dir}{name}{}", if is_dir { "/" } else { "" }))
        })
        .collect();
    matches.sort();
    matches.truncate(MAX_PATH_ENTRIES);
    matches
}

/// Files and folders matching a partly typed path, each returned as the
/// full replacement for what was typed (folders end in `/`).
#[tauri::command(rename_all = "camelCase", async)]
pub fn completion_paths(
    manager: State<'_, TerminalManager>,
    session_id: String,
    partial: String,
    dirs_only: bool,
) -> Vec<String> {
    let home = home_dir();
    let cwd = manager
        .get_terminal_cwd(&session_id)
        .ok()
        .flatten()
        .map(PathBuf::from)
        .or_else(|| home.clone())
        .unwrap_or_else(|| PathBuf::from("/"));
    match resolve_partial(&partial, &cwd, home.as_deref()) {
        Some((dir, typed_dir, name_prefix)) => list_matches(&dir, &typed_dir, &name_prefix, dirs_only),
        None => Vec::new(),
    }
}

fn parse_ssh_hosts(text: &str) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let mut parts = line.split_whitespace();
        let Some(keyword) = parts.next() else { continue };
        if !keyword.eq_ignore_ascii_case("host") {
            continue;
        }
        for host in parts {
            if host.contains(['*', '?', '!']) || hosts.iter().any(|h| h == host) {
                continue;
            }
            hosts.push(host.to_string());
        }
    }
    hosts
}

/// `Host` aliases from `~/.ssh/config`, wildcard patterns left out.
#[tauri::command(async)]
pub fn completion_ssh_hosts() -> Vec<String> {
    home_dir()
        .and_then(|home| fs::read_to_string(home.join(".ssh/config")).ok())
        .map(|text| parse_ssh_hosts(&text))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_history_skips_bash_timestamps() {
        let parsed = parse_plain_history("#1700000000\nls -la\ngit status\n#not-a-stamp\n");
        assert_eq!(parsed, vec!["ls -la", "git status", "#not-a-stamp"]);
    }

    #[test]
    fn zsh_history_handles_extended_and_continued_lines() {
        let parsed = parse_zsh_history(": 1700000000:0;git status\nls\n: 1700000001:3;echo a \\\nb\n");
        assert_eq!(parsed, vec!["git status", "ls", "echo a \nb"]);
    }

    #[test]
    fn fish_history_reads_cmd_records() {
        let text = "- cmd: cargo build\n  when: 1700000000\n- cmd: echo a\\\\b\n  when: 1700000001\n";
        assert_eq!(parse_fish_history(text), vec!["cargo build", "echo a\\b"]);
    }

    #[test]
    fn merge_counts_and_orders_newest_first() {
        let merged = merge_history(vec![
            ("ls".to_string(), None),
            ("git status".to_string(), Some("/a".to_string())),
            ("ls".to_string(), Some("/b".to_string())),
            ("  ".to_string(), None),
            ("echo a\nb".to_string(), None),
        ]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].command, "ls");
        assert_eq!(merged[0].count, 2);
        assert_eq!(merged[0].cwds, vec!["/b"]);
        assert_eq!(merged[1].command, "git status");
        assert!(merged[0].last > merged[1].last);
    }

    #[test]
    fn ssh_hosts_skip_wildcards_and_duplicates() {
        let text = "Host *\n  User me\nHost web db\nhost web\nMatch all\nHost !bad prod-?\n";
        assert_eq!(parse_ssh_hosts(text), vec!["web", "db"]);
    }

    #[test]
    fn paths_match_prefix_and_mark_folders() {
        let root = std::env::temp_dir().join(format!("glyph-completion-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src/lib")).unwrap();
        fs::write(root.join("src/main.ts"), "").unwrap();
        fs::write(root.join("setup.sh"), "").unwrap();
        fs::write(root.join(".secret"), "").unwrap();

        let (dir, typed, prefix) = resolve_partial("s", &root, None).unwrap();
        assert_eq!(list_matches(&dir, &typed, &prefix, false), vec!["setup.sh", "src/"]);
        assert_eq!(list_matches(&dir, &typed, &prefix, true), vec!["src/"]);

        let (dir, typed, prefix) = resolve_partial("src/", &root, None).unwrap();
        assert_eq!(list_matches(&dir, &typed, &prefix, false), vec!["src/lib/", "src/main.ts"]);

        let (dir, typed, prefix) = resolve_partial("", &root, None).unwrap();
        assert!(!list_matches(&dir, &typed, &prefix, false).contains(&".secret".to_string()));
        let (dir, typed, prefix) = resolve_partial(".s", &root, None).unwrap();
        assert_eq!(list_matches(&dir, &typed, &prefix, false), vec![".secret"]);

        let (dir, typed, prefix) = resolve_partial("~/x", &root, Some(&root)).unwrap();
        assert_eq!((dir, typed.as_str(), prefix.as_str()), (root.clone(), "~/", "x"));

        let _ = fs::remove_dir_all(&root);
    }
}
