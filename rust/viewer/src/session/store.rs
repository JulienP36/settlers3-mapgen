use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use super::snapshot::{Snapshot, THUMB_BYTES};

pub const MIB: u64 = 1 << 20;
pub const GIB: u64 = 1 << 30;
const HEADER: &str = "S3MAPGEN-SESSION\t1";

pub type Id = u128;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub persistent: bool,
    pub budget: u64,
    pub count: Option<usize>,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            persistent: true,
            budget: 2 * GIB,
            count: None,
        }
    }
}

#[derive(Clone)]
pub struct Entry {
    pub id: Id,
    pub name: String,
    pub recipe: String,
    pub side: usize,
    pub generated: bool,
    pub bytes: u64,
    pub touched: u64,
    pub pinned: bool,
    memory: Option<(Arc<Snapshot>, Arc<[u8]>)>,
}

impl Entry {
    pub fn new(
        name: String,
        recipe: String,
        side: usize,
        snapshot: Snapshot,
        preview: Vec<u8>,
    ) -> Self {
        let generated = matches!(snapshot, Snapshot::Generated(..));
        Self {
            id: nonce(),
            name,
            recipe,
            side,
            generated,
            bytes: 0,
            touched: now(),
            pinned: false,
            memory: Some((Arc::new(snapshot), preview.into())),
        }
    }
}

#[derive(Clone, Default)]
struct Index {
    limits: Limits,
    entries: Vec<Entry>,
    slots: [Option<Id>; 4],
}

#[derive(Default)]
pub struct Store {
    root: Option<PathBuf>,
    revision: u64,
    index: Index,
    pub status: Option<String>,
}

#[derive(PartialEq, Eq)]
pub struct Trim {
    pub ids: Vec<Id>,
    pub bytes: u64,
}

impl Store {
    pub fn open() -> Self {
        let folder = if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA")
        } else {
            std::env::var_os("XDG_DATA_HOME").or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local/share").into_os_string())
            })
        };
        let Some(folder) = folder else {
            return Self {
                status: Some("Dossier de stockage indisponible. Historique en mémoire.".into()),
                ..Self::default()
            };
        };
        match Self::at(
            PathBuf::from(folder)
                .join("Settlers3MapGen")
                .join("session"),
        ) {
            Ok(store) => store,
            Err(error) => Self {
                status: Some(format!("Archive conservée sur le disque · {error}")),
                ..Self::default()
            },
        }
    }

    fn at(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&root)?;
        let revision = latest(&root)?;
        let index = if revision > 0 {
            read_index(&fs::read_to_string(index_path(&root, revision))?)?
        } else {
            Index::default()
        };
        Ok(Self {
            root: Some(root),
            revision,
            index,
            status: None,
        })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.index.entries
    }
    pub fn slots(&self) -> [Option<Id>; 4] {
        self.index.slots
    }
    pub fn limits(&self) -> Limits {
        self.index.limits
    }
    pub fn used(&self) -> u64 {
        self.entries().iter().map(|e| e.bytes).sum()
    }
    pub fn find(&self, id: Id) -> Option<&Entry> {
        self.entries().iter().find(|e| e.id == id)
    }

    pub fn source(&self, id: Id) -> io::Result<Source> {
        let entry = self.find(id).ok_or_else(missing)?;
        if let Some((snapshot, _)) = &entry.memory {
            return Ok(Source::Memory(Arc::clone(snapshot)));
        }
        Ok(Source::Disk(self.blob(id)?, entry.bytes))
    }

    pub fn load(&self, id: Id) -> io::Result<Arc<Snapshot>> {
        self.source(id)?.read()
    }

    pub fn preview(&self, id: Id) -> io::Result<Vec<u8>> {
        if let Some((_, preview)) = &self.find(id).ok_or_else(missing)?.memory {
            return Ok(preview.to_vec());
        }
        let mut file = File::open(self.blob(id)?)?;
        file.seek(SeekFrom::End(-(THUMB_BYTES as i64)))?;
        let mut result = vec![0; THUMB_BYTES];
        file.read_exact(&mut result)?;
        Ok(result)
    }

    pub fn insert(&mut self, mut entry: Entry) -> io::Result<Id> {
        let id = entry.id;
        let (snapshot, preview) = entry.memory.as_ref().expect("new entries have a snapshot");
        // Account for the exact encoded size even in memory-only mode.
        let mut size = Length(0);
        snapshot.write(&mut size, preview)?;
        entry.bytes = size.0;

        let mut next = self.index.clone();
        next.entries.push(entry);
        let plan = plan_trim(&next, next.limits, Some(id))?;
        next.entries.retain(|e| !plan.ids.contains(&e.id));
        self.commit(next)?;
        Ok(id)
    }

    pub fn touch(&mut self, id: Id) -> io::Result<()> {
        self.change_entry(id, |entry| entry.touched = now())
    }

    pub fn pin(&mut self, id: Id) -> io::Result<()> {
        self.change_entry(id, |entry| entry.pinned = !entry.pinned)
    }

    fn change_entry(&mut self, id: Id, set: impl FnOnce(&mut Entry)) -> io::Result<()> {
        let mut next = self.index.clone();
        set(next
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(missing)?);
        self.commit(next)
    }

    pub fn rename(&mut self, id: Id, name: String) -> io::Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(io::Error::other("Nom vide."));
        }
        self.change_entry(id, |entry| entry.name = name.to_owned())
    }

    pub fn set_pinned(&mut self, ids: &[Id], pinned: bool) -> io::Result<()> {
        let mut next = self.index.clone();
        for id in ids {
            next.entries
                .iter_mut()
                .find(|e| e.id == *id)
                .ok_or_else(missing)?
                .pinned = pinned;
        }
        self.commit(next)
    }

    pub fn assign(&mut self, slot: usize, id: Option<Id>) -> io::Result<()> {
        if slot >= 4 || id.is_some_and(|id| self.find(id).is_none()) {
            return Err(missing());
        }
        let mut next = self.index.clone();
        if let Some(id) = id {
            if let Some(other) = next.slots.iter().position(|s| *s == Some(id)) {
                next.slots.swap(other, slot);
            } else {
                next.slots[slot] = Some(id);
            }
        } else {
            next.slots[slot] = None;
        }
        self.commit(next)
    }

    pub fn clear_slots(&mut self) -> io::Result<()> {
        let mut next = self.index.clone();
        next.slots = [None; 4];
        self.commit(next)
    }

    pub fn remove_many(&mut self, ids: &[Id]) -> io::Result<()> {
        for id in ids {
            if self.find(*id).ok_or_else(missing)?.pinned || self.index.slots.contains(&Some(*id)) {
                return Err(io::Error::other(
                    "Désépingle la carte et retire-la de la comparaison avant de la retirer.",
                ));
            }
        }
        let mut next = self.index.clone();
        next.entries.retain(|entry| !ids.contains(&entry.id));
        self.commit(next)
    }

    #[cfg(test)]
    pub fn remove(&mut self, id: Id) -> io::Result<()> {
        self.remove_many(&[id])
    }

    pub fn plan(&self, limits: Limits, active: Option<Id>) -> io::Result<Trim> {
        plan_trim(&self.index, limits, active)
    }

    pub fn apply(&mut self, limits: Limits, expected: &Trim, active: Option<Id>) -> io::Result<()> {
        if self.plan(limits, active)? != *expected {
            return Err(io::Error::other(
                "L’historique a changé. Vérifie à nouveau la réduction.",
            ));
        }
        let mut next = self.index.clone();
        next.limits = limits;
        next.entries
            .retain(|entry| !expected.ids.contains(&entry.id));
        self.commit(next)
    }

    fn blob(&self, id: Id) -> io::Result<PathBuf> {
        Ok(blob_path(self.root.as_deref().ok_or_else(missing)?, id))
    }

    fn commit(&mut self, mut next: Index) -> io::Result<()> {
        if let Some(root) = &self.root {
            if latest(root)? != self.revision {
                return Err(io::Error::other(
                    "L’archive a changé dans une autre fenêtre. Redémarre MapGen.",
                ));
            }
            let mut blobs = Vec::new();
            let revision = self.revision.checked_add(1).ok_or_else(missing)?;
            let temp = root.join(format!("write-{}.tmp", nonce()));
            let published = (|| {
                if next.limits.persistent {
                    for entry in &mut next.entries {
                        let Some((snapshot, preview)) = entry.memory.as_ref() else {
                            continue;
                        };
                        let path = blob_path(root, entry.id);
                        let file = File::options().write(true).create_new(true).open(&path)?;
                        blobs.push(path);
                        let mut out = BufWriter::new(file);
                        snapshot.write(&mut out, preview)?;
                        out.flush()?;
                        out.get_ref().sync_all()?;
                        entry.memory = None;
                    }
                }
                let mut file = File::options().write(true).create_new(true).open(&temp)?;
                write_index(&mut file, &next)?;
                file.sync_all()?;
                // Install an immutable revision without overwriting a competing writer.
                fs::hard_link(&temp, index_path(root, revision))
            })();
            let _ = fs::remove_file(temp);
            if let Err(error) = published {
                for blob in blobs {
                    let _ = fs::remove_file(blob);
                }
                return Err(error);
            }
            for entry in &self.index.entries {
                if entry.memory.is_none() && !next.entries.iter().any(|e| e.id == entry.id) {
                    let _ = fs::remove_file(blob_path(root, entry.id));
                }
            }
            if self.revision > 0 {
                let _ = fs::remove_file(index_path(root, self.revision));
            }
            self.revision = revision;
        }
        self.index = next;
        Ok(())
    }
}

#[derive(Clone)]
pub enum Source {
    Memory(Arc<Snapshot>),
    Disk(PathBuf, u64),
}
impl Source {
    pub fn read(self) -> io::Result<Arc<Snapshot>> {
        match self {
            Self::Memory(snapshot) => Ok(snapshot),
            Self::Disk(path, expected) => {
                let file = File::open(path)?;
                let actual = file.metadata()?.len();
                if actual != expected {
                    return Err(io::Error::other("Taille de la carte archivée incorrecte."));
                }
                Snapshot::read(BufReader::new(file), actual).map(Arc::new)
            }
        }
    }
}

fn plan_trim(index: &Index, limits: Limits, active: Option<Id>) -> io::Result<Trim> {
    let mut total: u64 = index.entries.iter().map(|e| e.bytes).sum();
    let mut count = index.entries.len();
    let mut ordered: Vec<_> = index
        .entries
        .iter()
        .filter(|e| !e.pinned && active != Some(e.id) && !index.slots.contains(&Some(e.id)))
        .collect();
    ordered.sort_by_key(|e| (e.touched, e.id));
    let mut victims = ordered.into_iter();
    let mut plan = Trim {
        ids: Vec::new(),
        bytes: 0,
    };
    while total > limits.budget || limits.count.is_some_and(|limit| count > limit) {
        let next = victims.next().ok_or_else(|| {
            io::Error::other("Le budget est inférieur à la taille des cartes protégées.")
        })?;
        plan.ids.push(next.id);
        plan.bytes += next.bytes;
        total -= next.bytes;
        count -= 1;
    }
    Ok(plan)
}

fn latest(root: &Path) -> io::Result<u64> {
    Ok(fs::read_dir(root)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            entry
                .file_name()
                .to_str()?
                .strip_prefix("index-")?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0))
}
fn index_path(root: &Path, revision: u64) -> PathBuf {
    root.join(format!("index-{revision}"))
}
fn blob_path(root: &Path, id: Id) -> PathBuf {
    root.join(format!("{id}.s3cache"))
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn nonce() -> u128 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        << 64)
        | (u128::from(std::process::id()) << 32)
        | u128::from(NEXT.fetch_add(1, Ordering::Relaxed))
}
fn missing() -> io::Error {
    io::Error::other("Carte introuvable dans l’historique.")
}
struct Length(u64);
impl Write for Length {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0 += buf.len() as u64;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn write_index(out: &mut impl Write, index: &Index) -> io::Result<()> {
    writeln!(out, "{HEADER}")?;
    let l = index.limits;
    writeln!(
        out,
        "{}\t{}\t{}",
        u8::from(l.persistent),
        l.budget,
        l.count.unwrap_or(0)
    )?;
    let exists = |id| {
        index
            .entries
            .iter()
            .any(|e| e.id == id && e.memory.is_none())
    };
    writeln!(
        out,
        "{}\t{}\t{}\t{}",
        index.slots[0].filter(|&id| exists(id)).unwrap_or(0),
        index.slots[1].filter(|&id| exists(id)).unwrap_or(0),
        index.slots[2].filter(|&id| exists(id)).unwrap_or(0),
        index.slots[3].filter(|&id| exists(id)).unwrap_or(0)
    )?;
    for e in index.entries.iter().filter(|e| e.memory.is_none()) {
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            e.id,
            e.side,
            u8::from(e.generated),
            e.bytes,
            e.touched,
            u8::from(e.pinned),
            hex(&e.name),
            hex(&e.recipe)
        )?;
    }
    Ok(())
}

fn read_index(contents: &str) -> io::Result<Index> {
    let bad = || io::Error::other("Index d’historique illisible ou incompatible.");
    let mut lines = contents.lines();
    if lines.next() != Some(HEADER) {
        return Err(bad());
    }
    let mut fields = lines.next().ok_or_else(bad)?.split('\t');
    let flag = |s| match s {
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        _ => Err(bad()),
    };
    let number = |s: Option<&str>| s.and_then(|s| s.parse::<u64>().ok()).ok_or_else(bad);
    let persistent = flag(fields.next())?;
    let budget = number(fields.next())?;
    let count = usize::try_from(number(fields.next())?).map_err(|_| bad())?;
    let mut fields = lines.next().ok_or_else(bad)?.split('\t');
    let mut slots = [None; 4];
    for slot in &mut slots {
        let id = fields
            .next()
            .and_then(|s| s.parse::<Id>().ok())
            .ok_or_else(bad)?;
        *slot = (id != 0).then_some(id);
    }
    let mut entries = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for line in lines {
        let mut f = line.split('\t');
        let id = f
            .next()
            .and_then(|s| s.parse::<Id>().ok())
            .filter(|id| *id != 0 && ids.insert(*id))
            .ok_or_else(bad)?;
        entries.push(Entry {
            id,
            side: usize::try_from(number(f.next())?).map_err(|_| bad())?,
            generated: flag(f.next())?,
            bytes: number(f.next())?,
            touched: number(f.next())?,
            pinned: flag(f.next())?,
            name: unhex(f.next().ok_or_else(bad)?).ok_or_else(bad)?,
            recipe: unhex(f.next().ok_or_else(bad)?).ok_or_else(bad)?,
            memory: None,
        });
    }
    for slot in &mut slots {
        *slot = slot.filter(|id| ids.contains(id));
    }
    Ok(Index {
        entries,
        slots,
        limits: Limits {
            persistent,
            budget,
            count: (count > 0).then_some(count),
        },
    })
}
fn hex(value: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for byte in value.bytes() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
fn unhex(value: &str) -> Option<String> {
    if value.len() % 2 != 0 || !value.is_ascii() {
        return None;
    }
    let decoded = (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(decoded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GeneratedData, GenerationCheck, REFERENCE};
    use mapgen_edm::{
        export::{ExportFormat, ExportGoods, ExportSlot},
        Map,
    };

    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("mapgen-session-test-{}", nonce())))
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn import(name: &str) -> Entry {
        Entry::new(
            name.into(),
            String::new(),
            768,
            Snapshot::Imported(ExportFormat::Edm, Arc::from(REFERENCE)),
            vec![97; THUMB_BYTES],
        )
    }

    #[test]
    fn history_reopens_exact_imports_and_four_comparison_slots() {
        let dir = Directory::new();
        let mut store = Store::at(dir.0.clone()).unwrap();
        let mut ids = [None; 4];
        for (i, slot) in ids.iter_mut().enumerate() {
            let id = store.insert(import(&format!("Échappée {i}"))).unwrap();
            store.assign(i, Some(id)).unwrap();
            *slot = Some(id);
        }
        let first = ids[0].unwrap();
        store.pin(first).unwrap();
        assert_eq!(store.preview(first).unwrap(), vec![97; THUMB_BYTES]);
        drop(store);

        let store = Store::at(dir.0.clone()).unwrap();
        assert_eq!(store.slots(), ids);
        assert!(store.find(first).unwrap().pinned);
        assert_eq!(store.find(first).unwrap().name, "Échappée 0");
        let archive = store.load(first).unwrap();
        let Snapshot::Imported(format, source) = archive.as_ref() else {
            panic!("import expected")
        };
        assert_eq!(format.extension(), "edm");
        assert_eq!(source.as_ref(), REFERENCE);
        assert_eq!(archive.map().unwrap().side(), 768);
    }

    #[test]
    fn rename_swap_and_group_actions_survive_restart() {
        let dir = Directory::new();
        let mut store = Store::at(dir.0.clone()).unwrap();
        let a = store.insert(import("original A")).unwrap();
        let b = store.insert(import("original B")).unwrap();
        let c = store.insert(import("original C")).unwrap();
        store.assign(0, Some(a)).unwrap();
        store.assign(1, Some(b)).unwrap();
        store.assign(1, Some(a)).unwrap();
        assert_eq!(store.slots(), [Some(b), Some(a), None, None]);
        store.assign(3, Some(a)).unwrap();
        assert_eq!(store.slots(), [Some(b), None, None, Some(a)]);
        store.rename(a, "  Archipel – test  ".into()).unwrap();
        assert!(store.rename(a, " ".into()).is_err());
        store.set_pinned(&[a, c], true).unwrap();
        assert!(store.remove_many(&[b, c]).is_err());
        assert!(store.find(b).is_some());
        drop(store);
        let mut store = Store::at(dir.0.clone()).unwrap();
        assert_eq!(store.find(a).unwrap().name, "Archipel – test");
        assert_eq!(store.slots(), [Some(b), None, None, Some(a)]);
        assert!(store.find(a).unwrap().pinned && store.find(c).unwrap().pinned);
        store.clear_slots().unwrap();
        store.set_pinned(&[a, c], false).unwrap();
        store.remove_many(&[a, c]).unwrap();
        assert_eq!(store.entries().len(), 1);
        assert!(store.find(b).is_some());
    }

    #[test]
    fn generated_snapshot_keeps_original_raster_slots_and_checks() {
        let dir = Directory::new();
        let mut store = Store::at(dir.0.clone()).unwrap();
        let front = (14, 25);
        let back = (200, 201);
        let slots = vec![
            ExportSlot {
                position: Some(front),
                nation: 1,
                team: 2,
            },
            ExportSlot {
                position: None,
                nation: 255,
                team: 0,
            },
            ExportSlot {
                position: Some(back),
                nation: 3,
                team: 1,
            },
        ];
        let bytes = vec![32; 256 * 256 * 6];
        let map = Arc::new(
            Map::from_session_area(11, 256, bytes.clone(), [(front, 1), (back, 3)]).unwrap(),
        );
        let meta = GeneratedData {
            slots,
            goods: ExportGoods::High,
            checks: vec![GenerationCheck {
                label: "Départs réservés".into(),
                passed: false,
            }],
        };
        let id = store
            .insert(Entry::new(
                "Générée".into(),
                "Seed 42\n1/2, 255/0, 3/1".into(),
                256,
                Snapshot::Generated(map, meta),
                vec![0; THUMB_BYTES],
            ))
            .unwrap();

        let reopened = Store::at(dir.0.clone()).unwrap();
        let saved = reopened.load(id).unwrap();
        let Snapshot::Generated(map, data) = saved.as_ref() else {
            panic!("generated snapshot expected")
        };
        assert_eq!(map.area(), bytes);
        assert_eq!(map.version(), 11);
        assert_eq!(map.starts(), &[front, back]);
        assert_eq!(data.goods as u8, 3);
        assert_eq!(data.slots[1].position, None);
        assert_eq!(data.slots[2].team, 1);
        assert_eq!(data.checks[0].label, "Départs réservés");
        assert!(!data.checks[0].passed);
        assert!(reopened.find(id).unwrap().recipe.contains("Seed 42"));
    }

    #[test]
    fn trimming_requires_same_plan_and_preserves_protected_entries() {
        let dir = Directory::new();
        let mut store = Store::at(dir.0.clone()).unwrap();
        let oldest = store.insert(import("old")).unwrap();
        let pinned = store.insert(import("pinned")).unwrap();
        let compared = store.insert(import("compared")).unwrap();
        store.pin(pinned).unwrap();
        store.assign(3, Some(compared)).unwrap();
        let limits = Limits {
            count: Some(2),
            ..store.limits()
        };
        let plan = store.plan(limits, None).unwrap();
        assert_eq!(plan.ids, vec![oldest]);
        assert_eq!(store.entries().len(), 3);
        assert!(store.apply(limits, &plan, Some(oldest)).is_err());
        assert!(store.remove(pinned).is_err());
        assert!(store.remove(compared).is_err());
        store.apply(limits, &plan, None).unwrap();
        assert!(!blob_path(&dir.0, oldest).exists());
        assert!(store.insert(import("over quota")).is_err());
        assert_eq!(store.entries().len(), 2);
    }

    #[test]
    fn memory_only_keeps_saved_entries_and_rejects_stale_writers() {
        let dir = Directory::new();
        let mut store = Store::at(dir.0.clone()).unwrap();
        let mut stale = Store::at(dir.0.clone()).unwrap();
        let kept = store.insert(import("persisted")).unwrap();
        assert!(stale.insert(import("stale")).is_err());
        let limits = Limits {
            persistent: false,
            ..store.limits()
        };
        let plan = store.plan(limits, None).unwrap();
        store.apply(limits, &plan, None).unwrap();
        let volatile = store.insert(import("volatile")).unwrap();
        store.assign(0, Some(volatile)).unwrap();
        let reopened = Store::at(dir.0.clone()).unwrap();
        assert!(!reopened.limits().persistent);
        assert_eq!(reopened.slots(), [None; 4]);
        assert!(reopened.find(kept).is_some());
        assert!(reopened.find(volatile).is_none());
        let enabled = Limits {
            persistent: true,
            ..store.limits()
        };
        let plan = store.plan(enabled, None).unwrap();
        store.apply(enabled, &plan, None).unwrap();
        let reopened = Store::at(dir.0.clone()).unwrap();
        assert_eq!(reopened.slots()[0], Some(volatile));
        assert!(reopened.load(volatile).is_ok());
    }
}
