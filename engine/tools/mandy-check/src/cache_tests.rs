//! Exercise the production storage modules with synthetic metadata and files.
//! Request is a metadata fixture, not an ABI replacement or a game request.

#![allow(dead_code)]

#[path = "../../../crates/ocean-bay-hle/src/modules/storage/dstorage/decoded_cache.rs"]
mod decoded_cache;
#[path = "../../../crates/ocean-bay-hle/src/modules/storage/dstorage/store_policy.rs"]
mod store_policy;
#[path = "../../../crates/ocean-bay-hle/src/modules/storage/dstorage/store_file.rs"]
mod store_file;

const OPT_ZLIB: u64 = 1;
const OPT_BCPACK: u64 = 0xf << 1;
const OPT_MEMORY_SOURCE: u64 = 1 << 22;

struct Request {
    options: u64,
    offset: u64,
    source_size: u32,
    intermediate_size: u32,
    destination_size: u32,
}

fn with_directory(f: impl FnOnce(&std::path::Path) + Send + 'static) {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = std::env::temp_dir().canonicalize().unwrap();
    let path = parent.join(format!("oceanbay-cache-check-{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed)));
    std::fs::create_dir(&path).unwrap();
    let worker = path.clone();
    // Per-thread cached file readers close before the owner removes its fixture.
    let result = std::thread::spawn(move || f(&worker)).join();
    let resolved = path.canonicalize().unwrap();
    assert!(resolved.starts_with(&parent));
    assert!(resolved.file_name().unwrap().to_string_lossy().starts_with("oceanbay-cache-check-"));
    std::fs::remove_dir_all(resolved).unwrap();
    if let Err(error) = result { std::panic::resume_unwind(error); }
}

mod store {
    const KIND: super::store_policy::Kind = super::store_policy::Kind::Zlib;
    include!("../../../crates/ocean-bay-hle/src/modules/storage/dstorage/store.rs");

    fn store_at(dir: &Path) -> Store {
        Store { data: dir.join("data.bin"), cap: 8 << 20, index: RwLock::new(HashMap::new()),
            queue: Mutex::new(VecDeque::new()), wake: Condvar::new(), no_writer: AtomicBool::new(false) }
    }

    fn space(_: &Path) -> Option<(u64,u64)> { Some((100 << 30, 1000 << 30)) }

    fn source(dir: &Path) -> FileFingerprint {
        let path = dir.join("original.bin");
        std::fs::write(&path, b"synthetic original, never a player file").unwrap();
        FileFingerprint::of(path.to_str().unwrap(), &std::fs::File::open(&path).unwrap()).unwrap()
    }

    fn request() -> Request {
        Request { options: OPT_ZLIB, offset: 0, source_size: 1024, intermediate_size: 0, destination_size: 32768 }
    }

    fn entry(file: &FileFingerprint, request: &Request, bytes: &[u8]) -> Entry {
        PENDING.fetch_add(bytes.len() as u64, Relaxed);
        Entry { key: Key::of(file, request), path: file.path.clone(), bytes: Kept::counted(bytes) }
    }

    #[test]
    fn persisted_result_is_verified_and_corruption_is_rejected() {
        super::with_directory(|dir| {
            let store = store_at(dir); let mut files = load(&store, dir, space).unwrap();
            let original = source(dir); let request = request();
            let data = vec![0x71; 32768]; let item = entry(&original, &request, &data);
            store_one(&store, &mut files, &item).unwrap();
            let query = StoreQuery { key: item.key, file: &original };
            let loc = *store.index.read().unwrap().get(&item.key.hash()).unwrap();
            let read = query.read(&store, loc).unwrap_or_else(|_| panic!("valid cache record rejected"));
            assert_eq!(read.bytes(), data);
            let at = loc.offset + DATA_HEAD_LEN as u64 + u64::from(loc.path_len);
            seek_write_all(&files.data, &[0xff], at).unwrap();
            assert!(matches!(query.read(&store, loc), Err(Unread::Bad)));
            assert_eq!(std::fs::read(dir.join("original.bin")).unwrap(), b"synthetic original, never a player file");
        });
    }

    #[test]
    fn torn_tail_is_recovered_without_exposing_uncommitted_data() {
        super::with_directory(|dir| {
            let store = store_at(dir); let mut files = load(&store, dir, space).unwrap();
            let original = source(dir); let request = request(); let data = vec![3; 32768];
            let item = entry(&original, &request, &data);
            store_one(&store, &mut files, &item).unwrap();
            let (data_end, index_end) = (files.data_end, files.index_end);
            seek_write_all(&files.data, b"uncommitted data", data_end).unwrap();
            seek_write_all(&files.index, b"torn index", index_end).unwrap();
            drop(files);
            let recovered = load(&store, dir, space).unwrap();
            assert_eq!(recovered.data.metadata().unwrap().len(), data_end);
            assert_eq!(recovered.index.metadata().unwrap().len(), index_end);
            assert_eq!(store.index.read().unwrap().len(), 1);
        });
    }

    #[test]
    fn unknown_volume_room_stops_write_batches() {
        super::with_directory(|dir| {
            let store = store_at(dir); let mut files = load(&store, dir, space).unwrap();
            let original = source(dir); let request = request(); let data = vec![9; 32768];
            let item = entry(&original, &request, &data);
            store_taken(&store, &mut files, &[item], true).unwrap();
            assert_eq!(files.data.metadata().unwrap().len(), HEADER);
            assert_eq!(files.index.metadata().unwrap().len(), HEADER);
            assert!(store.index.read().unwrap().is_empty());
        });
    }

    #[test]
    fn capacity_accounts_for_index_and_overflow() {
        super::with_directory(|dir| {
            let store = store_at(dir); let mut files = load(&store, dir, space).unwrap();
            files.cap = HEADER * 2 + (BATCH_ENTRIES * INDEX_ENTRY_LEN) as u64 + 100;
            assert!(files.fits(100));
            assert!(!files.fits(101));
            assert!(!files.fits_at(u64::MAX, 1));
        });
    }
}
