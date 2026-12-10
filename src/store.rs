use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::engine::DirEntry;

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn default_store_path() -> PathBuf {
    if let Ok(dir) = std::env::var("JKEY_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir).join("dirs.tsv");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("jkey").join("dirs.tsv");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/jkey/dirs.tsv")
}

pub fn load_entries(path: &Path) -> std::io::Result<Vec<DirEntry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(3, '\t');
        if let (Some(rank_s), Some(ts_s), Some(dir_path)) =
            (parts.next(), parts.next(), parts.next())
        {
            if let (Ok(rank), Ok(last_accessed)) = (rank_s.parse::<f64>(), ts_s.parse::<u64>()) {
                entries.push(DirEntry {
                    path: dir_path.to_string(),
                    rank,
                    last_accessed,
                });
            }
        }
    }
    Ok(entries)
}

pub fn save_entries(path: &Path, entries: &[DirEntry]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tsv.tmp");
    {
        let file = File::create(&tmp)?;
        let mut writer = BufWriter::new(file);
        for e in entries {
            writeln!(writer, "{:.4}\t{}\t{}", e.rank, e.last_accessed, e.path)?;
        }
        writer.flush()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn add_path(store_path: &Path, dir: &str, max_age: f64) -> std::io::Result<()> {
    let mut entries = load_entries(store_path)?;
    let now = now_secs();

    if let Some(existing) = entries.iter_mut().find(|e| e.path == dir) {
        existing.rank += 1.0;
        existing.last_accessed = now;
    } else {
        entries.push(DirEntry {
            path: dir.to_string(),
            rank: 1.0,
            last_accessed: now,
        });
    }

    let total_rank: f64 = entries.iter().map(|e| e.rank).sum();
    if total_rank > max_age && max_age > 0.0 {
        let factor = 0.9 * (max_age / total_rank);
        for e in &mut entries {
            e.rank *= factor;
        }
        entries.retain(|e| e.rank >= 1.0);
    }

    save_entries(store_path, &entries)
}

pub fn remove_path(store_path: &Path, dir: &str) -> std::io::Result<bool> {
    let mut entries = load_entries(store_path)?;
    let before = entries.len();
    entries.retain(|e| e.path != dir);
    if entries.len() != before {
        save_entries(store_path, &entries)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn parse_zoxide_bincode(raw: &[u8]) -> Option<Vec<DirEntry>> {
    if raw.len() < 12 {
        return None;
    }
    let version = u32::from_le_bytes(raw[0..4].try_into().ok()?);
    if version != 3 {
        return None;
    }
    let count = u64::from_le_bytes(raw[4..12].try_into().ok()?) as usize;
    let mut pos = 12usize;
    let mut out = Vec::with_capacity(count.min(10_000));

    for _ in 0..count {
        if pos + 8 > raw.len() {
            break;
        }
        let path_len = u64::from_le_bytes(raw[pos..pos + 8].try_into().ok()?) as usize;
        pos += 8;
        if pos + path_len + 16 > raw.len() {
            break;
        }
        let path = String::from_utf8_lossy(&raw[pos..pos + path_len]).into_owned();
        pos += path_len;
        let rank = f64::from_le_bytes(raw[pos..pos + 8].try_into().ok()?);
        pos += 8;
        let last_accessed = u64::from_le_bytes(raw[pos..pos + 8].try_into().ok()?);
        pos += 8;
        out.push(DirEntry {
            path,
            rank,
            last_accessed,
        });
    }
    Some(out)
}

/// Imports entries from zoxide (`db.zo` bincode v3), zsh-z (`path|rank|timestamp`), or TSV.
pub fn import_file(store_path: &Path, import_path: &Path) -> std::io::Result<usize> {
    let mut entries = load_entries(store_path)?;
    let raw = fs::read(import_path)?;
    let mut count = 0usize;

    if let Some(zox_entries) = parse_zoxide_bincode(&raw) {
        for ze in zox_entries {
            if let Some(existing) = entries.iter_mut().find(|e| e.path == ze.path) {
                existing.rank = existing.rank.max(ze.rank);
                existing.last_accessed = existing.last_accessed.max(ze.last_accessed);
            } else {
                entries.push(ze);
            }
            count += 1;
        }
        save_entries(store_path, &entries)?;
        return Ok(count);
    }

    for line_bytes in raw.split(|&b| b == b'\n') {
        let line_cow = String::from_utf8_lossy(line_bytes);
        let line = line_cow.trim();
        if line.is_empty() {
            continue;
        }
        let parsed = if line.contains('|') {
            let mut p = line.splitn(3, '|');
            match (p.next(), p.next(), p.next()) {
                (Some(path), Some(rank_s), Some(ts_s)) => {
                    match (rank_s.parse::<f64>(), ts_s.parse::<u64>()) {
                        (Ok(rank), Ok(ts)) => Some((path.to_string(), rank, ts)),
                        _ => None,
                    }
                }
                _ => None,
            }
        } else if line.contains('\t') {
            let mut p = line.splitn(3, '\t');
            match (p.next(), p.next(), p.next()) {
                (Some(rank_s), Some(ts_s), Some(path)) => {
                    match (rank_s.parse::<f64>(), ts_s.parse::<u64>()) {
                        (Ok(rank), Ok(ts)) => Some((path.to_string(), rank, ts)),
                        _ => None,
                    }
                }
                _ => None,
            }
        } else {
            None
        };

        if let Some((path, rank, ts)) = parsed {
            if let Some(existing) = entries.iter_mut().find(|e| e.path == path) {
                existing.rank = existing.rank.max(rank);
                existing.last_accessed = existing.last_accessed.max(ts);
            } else {
                entries.push(DirEntry {
                    path,
                    rank,
                    last_accessed: ts,
                });
            }
            count += 1;
        }
    }

    save_entries(store_path, &entries)?;
    Ok(count)
}
