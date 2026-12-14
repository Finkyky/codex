use super::Checkpoint;
use super::CheckpointError;
use super::Entry;
use super::Scope;
use pretty_assertions::assert_eq;

/// A scratch directory that removes itself, so a test leaves nothing behind.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("codex-checkpoint-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn scope(&self) -> Scope {
        Scope::new(&self.0)
    }

    fn write(&self, name: &str, content: &str) -> String {
        let path = self.0.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(&path, content).expect("write");
        path.to_string_lossy().into_owned()
    }

    fn read(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(name)).ok()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn an_edited_file_is_restored_to_its_earlier_content() {
    let dir = TempDir::new("edit");
    let scope = dir.scope();
    let path = dir.write("a.txt", "before");

    let mut checkpoint = Checkpoint::new();
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("capture");
    std::fs::write(&path, "after").expect("edit");

    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
    assert_eq!(dir.read("a.txt").as_deref(), Some("before"));
}

#[test]
fn a_file_the_turn_created_is_removed() {
    let dir = TempDir::new("created");
    let scope = dir.scope();
    let path = dir.0.join("new.txt").to_string_lossy().into_owned();

    let mut checkpoint = Checkpoint::new();
    // The file does not exist yet, so the capture records absence.
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("capture");
    std::fs::write(&path, "created by the turn").expect("create");

    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
    assert_eq!(dir.read("new.txt"), None);
}

#[test]
fn a_file_the_turn_deleted_comes_back() {
    let dir = TempDir::new("deleted");
    let scope = dir.scope();
    let path = dir.write("gone.txt", "still here");

    let mut checkpoint = Checkpoint::new();
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("capture");
    std::fs::remove_file(&path).expect("delete");

    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
    assert_eq!(dir.read("gone.txt").as_deref(), Some("still here"));
}

#[test]
fn a_path_is_captured_only_once() {
    let dir = TempDir::new("once");
    let scope = dir.scope();
    let path = dir.write("a.txt", "original");

    let mut checkpoint = Checkpoint::new();
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("first capture");
    std::fs::write(&path, "edited once").expect("edit");
    // A second capture must not record the edited state as the baseline.
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("second capture");
    std::fs::write(&path, "edited twice").expect("edit again");

    checkpoint.restore(&scope);
    assert_eq!(dir.read("a.txt").as_deref(), Some("original"));
}

#[test]
fn several_files_are_all_restored() {
    let dir = TempDir::new("several");
    let scope = dir.scope();
    let a = dir.write("a.txt", "a0");
    let b = dir.write("nested/b.txt", "b0");

    let mut checkpoint = Checkpoint::new();
    checkpoint.capture_from_disk(&scope, &a).expect("capture a");
    checkpoint.capture_from_disk(&scope, &b).expect("capture b");
    std::fs::write(&a, "a1").expect("edit a");
    std::fs::remove_file(&b).expect("delete b");

    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
    assert_eq!(restored.restored.len(), 2);
    assert_eq!(dir.read("a.txt").as_deref(), Some("a0"));
    assert_eq!(dir.read("nested/b.txt").as_deref(), Some("b0"));
}

#[test]
fn a_path_outside_the_scope_is_refused() {
    let dir = TempDir::new("scope");
    let scope = dir.scope();
    let mut checkpoint = Checkpoint::new();

    let error = checkpoint
        .capture_from_disk(&scope, "../outside.txt")
        .expect_err("must refuse");
    assert!(
        matches!(error, CheckpointError::OutsideScope { .. }),
        "{error:?}"
    );
}

#[test]
fn a_dot_dot_that_escapes_is_refused() {
    let dir = TempDir::new("escape");
    let scope = dir.scope();
    let mut checkpoint = Checkpoint::new();
    // A path that climbs out and back in is still inside, so it is allowed.
    assert!(
        checkpoint
            .capture_from_disk(&scope, "sub/../inside.txt")
            .is_ok()
    );
    // A path that climbs out and stays out is refused.
    assert!(
        checkpoint
            .capture_from_disk(&scope, "sub/../../outside.txt")
            .is_err()
    );
}

#[test]
fn an_absolute_path_inside_the_scope_is_allowed() {
    let dir = TempDir::new("absolute");
    let scope = dir.scope();
    let path = dir.write("a.txt", "content");
    let mut checkpoint = Checkpoint::new();
    assert!(checkpoint.capture_from_disk(&scope, &path).is_ok());
}

#[test]
fn a_snapshot_holds_what_the_turn_touched() {
    let dir = TempDir::new("snapshot");
    let scope = dir.scope();
    let a = dir.write("a.txt", "a");
    let b = dir.write("b.txt", "b");

    let mut checkpoint = Checkpoint::new();
    checkpoint.capture_from_disk(&scope, &a).expect("capture a");
    checkpoint.capture_from_disk(&scope, &b).expect("capture b");

    let snapshot = checkpoint.snapshot();
    assert_eq!(snapshot.len(), 2);
    assert!(!snapshot.is_empty());
    assert!(snapshot.paths().iter().any(|path| path.ends_with("a.txt")));
    assert!(matches!(
        snapshot.entry(&a),
        Some(Entry::Present(bytes)) if bytes == b"a"
    ));
}

#[test]
fn an_empty_checkpoint_restores_nothing() {
    let dir = TempDir::new("empty");
    let scope = dir.scope();
    let checkpoint = Checkpoint::new();
    assert!(checkpoint.is_empty());
    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete());
    assert!(restored.restored.is_empty());
}

#[test]
fn a_capture_with_explicit_content_needs_no_disk_read() {
    let dir = TempDir::new("explicit");
    let scope = dir.scope();
    let path = dir.0.join("x.txt").to_string_lossy().into_owned();

    let mut checkpoint = Checkpoint::new();
    checkpoint
        .capture(&scope, &path, Some(b"from memory".to_vec()))
        .expect("capture");
    std::fs::write(&path, "changed").expect("write");

    checkpoint.restore(&scope);
    assert_eq!(dir.read("x.txt").as_deref(), Some("from memory"));
}

#[test]
fn a_restore_recreates_a_missing_directory() {
    let dir = TempDir::new("mkdir");
    let scope = dir.scope();
    let path = dir.write("deep/nested/file.txt", "content");

    let mut checkpoint = Checkpoint::new();
    checkpoint
        .capture_from_disk(&scope, &path)
        .expect("capture");
    std::fs::remove_dir_all(dir.0.join("deep")).expect("remove tree");

    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
    assert_eq!(dir.read("deep/nested/file.txt").as_deref(), Some("content"));
}

#[test]
fn an_absent_entry_that_is_already_gone_is_not_a_failure() {
    let dir = TempDir::new("absent");
    let scope = dir.scope();
    let path = dir.0.join("never.txt").to_string_lossy().into_owned();

    let mut checkpoint = Checkpoint::new();
    checkpoint.capture(&scope, &path, None).expect("capture");
    // Nothing to remove, and that is the state a restore wants.
    let restored = checkpoint.restore(&scope);
    assert!(restored.is_complete(), "{restored:?}");
}
