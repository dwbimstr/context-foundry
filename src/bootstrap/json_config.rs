//! Splice only the Foundry member into a JSON object. An adjacent receipt records
//! hashes and placement; unrelated host configuration never enters the receipt.
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, ops::Range};

const SERVER: &str = "context-foundry";
fn manual() -> AdapterError {
    AdapterError::named(
        "manual_integration_required",
        "expected a unique JSON object member and an intact Foundry ownership receipt",
    )
}
pub(super) fn receipt_path(path: &Path) -> AResult<PathBuf> {
    let mut name = path.file_name().ok_or_else(manual)?.to_owned();
    name.push(".context-foundry-owner.json");
    Ok(path.with_file_name(name))
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u8,
    section: String,
    created_section: bool,
    empty: bool,
    missing: bool,
    hash: String,
    previous: Option<String>,
}
fn trusted_file(path: &Path) -> AResult<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && m.len() <= 1024 * 1024 => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(manual()),
    }
}
fn load_receipt(path: &Path) -> AResult<Option<Receipt>> {
    if !trusted_file(path)? {
        return Ok(None);
    }
    let r: Receipt = serde_json::from_slice(&read_host_config(path)?).map_err(|_| manual())?;
    if r.version != 1
        || !["mcpServers", "mcp"].contains(&r.section.as_str())
        || !crate::is_lower_hex(&r.hash, 64)
        || r.previous
            .as_ref()
            .is_some_and(|p| !crate::is_lower_hex(p, 64))
    {
        return Err(manual());
    }
    Ok(Some(r))
}
fn skip(s: &str, i: &mut usize) {
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_whitespace) {
        *i += 1
    }
}
#[derive(Clone)]
struct Member {
    key: usize,
    value: Range<usize>,
}
fn members(s: &str, start: usize) -> AResult<BTreeMap<String, Member>> {
    let mut map = BTreeMap::new();
    if s.as_bytes().get(start) != Some(&b'{') {
        return Err(manual());
    }
    let mut i = start + 1;
    loop {
        skip(s, &mut i);
        if s.as_bytes().get(i) == Some(&b'}') {
            return Ok(map);
        }
        let key = i;
        let mut keys = serde_json::Deserializer::from_str(&s[i..]).into_iter::<String>();
        let name = keys.next().ok_or_else(manual)?.map_err(|_| manual())?;
        i += keys.byte_offset();
        skip(s, &mut i);
        if s.as_bytes().get(i) != Some(&b':') {
            return Err(manual());
        }
        i += 1;
        skip(s, &mut i);
        let value_start = i;
        let mut values = serde_json::Deserializer::from_str(&s[i..]).into_iter::<&RawValue>();
        values.next().ok_or_else(manual)?.map_err(|_| manual())?;
        i += values.byte_offset();
        if map
            .insert(
                name,
                Member {
                    key,
                    value: value_start..i,
                },
            )
            .is_some()
        {
            return Err(manual());
        }
        skip(s, &mut i);
        match s.as_bytes().get(i) {
            Some(b',') => i += 1,
            Some(b'}') => return Ok(map),
            _ => return Err(manual()),
        }
    }
}
fn start(s: &str) -> AResult<usize> {
    serde_json::from_str::<&RawValue>(s).map_err(|_| manual())?;
    let mut i = 0;
    skip(s, &mut i);
    Ok(i)
}
fn insert(s: &mut String, object: usize, key: &str, value: &str, comma: bool) {
    s.insert_str(
        object + 1,
        &format!("\"{key}\":{value}{}", if comma { "," } else { "" }),
    );
}
fn erase(s: &mut String, m: &Member) {
    let mut end = m.value.end;
    skip(s, &mut end);
    if s.as_bytes().get(end) == Some(&b',') {
        s.replace_range(m.key..end + 1, "");
        return;
    }
    let mut begin = m.key;
    while begin > 0 && s.as_bytes()[begin - 1].is_ascii_whitespace() {
        begin -= 1
    }
    if begin > 0 && s.as_bytes()[begin - 1] == b',' {
        s.replace_range(begin - 1..m.value.end, "")
    } else {
        s.replace_range(m.key..m.value.end, "")
    }
}
fn locked_dir(path: &Path) -> AResult<std::fs::File> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file = std::fs::File::open(dir).map_err(FoundryError::from)?;
    file.lock().map_err(FoundryError::from)?;
    Ok(file)
}
fn checked_write(path: &Path, original: Option<&[u8]>, new: &[u8]) -> AResult<()> {
    let current = if trusted_file(path)? {
        Some(read_host_config(path)?)
    } else {
        None
    };
    if current.as_deref() != original {
        return Err(manual());
    }
    write_atomically(path, new)
}
fn document(source: &[u8]) -> AResult<String> {
    if source.is_empty() {
        return Ok("{}".into());
    }
    String::from_utf8(source.to_vec()).map_err(|_| manual())
}
pub(super) fn apply(path: &Path, generated: &str) -> AResult<()> {
    let config: serde_json::Value = serde_json::from_str(generated).map_err(|_| manual())?;
    let (section, server) = ["mcpServers", "mcp"]
        .into_iter()
        .find_map(|s| config.get(s)?.get(SERVER).map(|v| (s, v)))
        .ok_or_else(manual)?;
    if !server.is_object() {
        return Err(manual());
    }
    let value = server.to_string();
    let hash = crate::digest(value.as_bytes());
    let _lock = locked_dir(path)?;
    let sidecar = receipt_path(path)?;
    let prior = load_receipt(&sidecar)?;
    let exists = trusted_file(path)?;
    let raw = if exists {
        read_host_config(path)?
    } else {
        Vec::new()
    };
    let mut s = document(&raw)?;
    let root = start(&s)?;
    let sections = members(&s, root)?;
    let section_member = sections.get(section);
    let mut receipt = prior.unwrap_or_else(|| Receipt {
        version: 1,
        section: section.into(),
        created_section: section_member.is_none(),
        empty: raw.is_empty(),
        missing: !exists,
        hash: String::new(),
        previous: None,
    });
    if receipt.section != section {
        return Err(manual());
    }
    if let Some(obj) = section_member {
        let children = members(&s, obj.value.start)?;
        if let Some(m) = children.get(SERVER) {
            let actual = crate::digest(s[m.value.clone()].as_bytes());
            if actual != receipt.hash && receipt.previous.as_ref() != Some(&actual) {
                return Err(manual());
            }
            if actual == hash {
                if receipt.previous.take().is_some() {
                    receipt.hash = hash;
                    write_atomically(
                        &sidecar,
                        &serde_json::to_vec(&receipt).map_err(|_| manual())?,
                    )?;
                }
                return Ok(());
            }
            receipt.previous = Some(actual);
            s.replace_range(m.value.clone(), &value);
        } else {
            insert(
                &mut s,
                obj.value.start,
                SERVER,
                &value,
                !children.is_empty(),
            );
        }
    } else {
        insert(
            &mut s,
            root,
            section,
            &format!("{{\"{SERVER}\":{value}}}"),
            !sections.is_empty(),
        );
    }
    receipt.hash = hash;
    // Persist the expected bytes first. Either digest can finish an interrupted update.
    write_atomically(
        &sidecar,
        &serde_json::to_vec(&receipt).map_err(|_| manual())?,
    )?;
    checked_write(path, exists.then_some(raw.as_slice()), s.as_bytes())?;
    if receipt.previous.take().is_some() {
        write_atomically(
            &sidecar,
            &serde_json::to_vec(&receipt).map_err(|_| manual())?,
        )?;
    }
    Ok(())
}
pub(super) fn remove(path: &Path) -> AResult<bool> {
    let _lock = locked_dir(path)?;
    let sidecar = receipt_path(path)?;
    let Some(receipt) = load_receipt(&sidecar)? else {
        return Ok(false);
    };
    if !trusted_file(path)? {
        std::fs::remove_file(sidecar).map_err(FoundryError::from)?;
        return Ok(false);
    }
    let raw = read_host_config(path)?;
    let mut s = document(&raw)?;
    let root = start(&s)?;
    let sections = members(&s, root)?;
    let mut changed = false;
    if let Some(obj) = sections.get(&receipt.section) {
        let children = members(&s, obj.value.start)?;
        if let Some(m) = children.get(SERVER) {
            let actual = crate::digest(s[m.value.clone()].as_bytes());
            if receipt.hash != actual && receipt.previous.as_ref() != Some(&actual) {
                return Err(manual());
            }
            if children.len() == 1 && receipt.created_section {
                erase(&mut s, obj)
            } else {
                erase(&mut s, m)
            }
            changed = true;
        }
    }
    if changed {
        if receipt.missing && s == "{}" {
            if read_host_config(path)? != raw {
                return Err(manual());
            }
            std::fs::remove_file(path).map_err(FoundryError::from)?;
        } else {
            if receipt.empty && s == "{}" {
                s.clear()
            }
            checked_write(path, Some(&raw), s.as_bytes())?;
        }
    }
    std::fs::remove_file(sidecar).map_err(FoundryError::from)?;
    Ok(changed)
}

/// Foundry's own member of a JSON host file, read without writing: its value
/// text when the receipt vouches for it. Nothing else in the file is kept.
pub(super) fn owned_entry(path: &Path) -> Owned {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && m.len() <= 1024 * 1024 => {}
        _ => return Owned::Unreadable,
    }
    let Ok(raw) = std::fs::read(path) else {
        return Owned::Unreadable;
    };
    let Ok(s) = document(&raw) else {
        return Owned::Unreadable;
    };
    let Ok(root) = start(&s) else {
        return Owned::Unreadable;
    };
    let Ok(sections) = members(&s, root) else {
        return Owned::Unreadable;
    };
    let receipt = match receipt_path(path).and_then(|sidecar| load_receipt(&sidecar)) {
        Ok(receipt) => receipt,
        // A receipt that exists but cannot be trusted vouches for nothing.
        Err(_) => return Owned::Edited,
    };
    // The Foundry member under either section, if any.
    let mut found = None;
    for section in ["mcpServers", "mcp"] {
        if receipt.as_ref().is_some_and(|r| r.section != section) {
            continue;
        }
        let Some(obj) = sections.get(section) else {
            continue;
        };
        let Ok(children) = members(&s, obj.value.start) else {
            return Owned::Unreadable;
        };
        if let Some(m) = children.get(SERVER) {
            found = Some(s[m.value.clone()].to_owned());
            break;
        }
    }
    match (receipt, found) {
        (_, None) => Owned::Missing,
        // A Foundry member Foundry never recorded is not its own entry.
        (None, Some(_)) => Owned::Edited,
        (Some(receipt), Some(value)) => {
            let actual = crate::digest(value.as_bytes());
            if actual == receipt.hash || receipt.previous.as_deref() == Some(actual.as_str()) {
                Owned::Present(value)
            } else {
                Owned::Edited
            }
        }
    }
}
