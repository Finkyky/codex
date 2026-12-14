use super::Kind;
use super::render;
use super::summary;
use pretty_assertions::assert_eq;

const ONE_FILE: &str = "\
diff --git a/src/main.rs b/src/main.rs
index 111..222 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    old();
+    new();
+    more();
 }
";

#[test]
fn one_modified_file_is_counted() {
    let s = summary(ONE_FILE);
    assert_eq!(s.files.len(), 1);
    assert_eq!(s.files[0].path, "src/main.rs");
    assert_eq!(s.files[0].kind, Kind::Modified);
    assert_eq!(s.files[0].insertions, 2);
    assert_eq!(s.files[0].deletions, 1);
    assert_eq!(s.insertions, 2);
    assert_eq!(s.deletions, 1);
}

#[test]
fn an_added_file_is_recognised() {
    let diff = "\
diff --git a/new.txt b/new.txt
new file mode 100644
index 000..111
--- /dev/null
+++ b/new.txt
@@ -0,0 +1,2 @@
+one
+two
";
    let s = summary(diff);
    assert_eq!(s.files[0].kind, Kind::Added);
    assert_eq!(s.files[0].path, "new.txt");
    assert_eq!(s.files[0].insertions, 2);
    assert_eq!(s.files[0].deletions, 0);
}

#[test]
fn a_deleted_file_is_recognised() {
    let diff = "\
diff --git a/gone.txt b/gone.txt
deleted file mode 100644
index 111..000
--- a/gone.txt
+++ /dev/null
@@ -1,2 +0,0 @@
-one
-two
";
    let s = summary(diff);
    assert_eq!(s.files[0].kind, Kind::Deleted);
    assert_eq!(s.files[0].deletions, 2);
    assert_eq!(s.files[0].insertions, 0);
}

#[test]
fn a_rename_keeps_both_paths() {
    let diff = "\
diff --git a/old/name.rs b/new/name.rs
similarity index 95%
rename from old/name.rs
rename to new/name.rs
";
    let s = summary(diff);
    assert_eq!(s.files[0].kind, Kind::Renamed);
    assert_eq!(s.files[0].path, "new/name.rs");
    assert_eq!(s.files[0].previous_path.as_deref(), Some("old/name.rs"));
    // A pure rename with no hunks still appears, with zero counts.
    assert_eq!(s.files[0].insertions, 0);
    assert_eq!(s.files[0].deletions, 0);
}

#[test]
fn several_files_are_all_counted() {
    let diff = format!("{ONE_FILE}{}", ONE_FILE.replace("main.rs", "lib.rs"));
    let s = summary(&diff);
    assert_eq!(s.files.len(), 2);
    assert_eq!(s.insertions, 4);
    assert_eq!(s.deletions, 2);
}

#[test]
fn a_binary_file_is_marked() {
    let diff = "\
diff --git a/logo.png b/logo.png
new file mode 100644
index 000..111
Binary files /dev/null and b/logo.png differ
";
    let s = summary(diff);
    assert!(s.files[0].binary);
    assert_eq!(s.files[0].insertions, 0);
}

#[test]
fn a_truncated_diff_reports_what_it_holds() {
    // The hunk header promises three lines but only one is present.
    let diff = "\
diff --git a/x.rs b/x.rs
--- a/x.rs
+++ b/x.rs
@@ -1,3 +1,3 @@
-old
+new
";
    let s = summary(diff);
    assert_eq!(s.files[0].insertions, 1);
    assert_eq!(s.files[0].deletions, 1);
}

#[test]
fn a_path_with_spaces_is_read_whole() {
    let diff = "\
diff --git a/my folder/file name.rs b/my folder/file name.rs
--- a/my folder/file name.rs
+++ b/my folder/file name.rs
@@ -1 +1 @@
-a
+b
";
    let s = summary(diff);
    assert_eq!(s.files[0].path, "my folder/file name.rs");
}

#[test]
fn an_empty_diff_summarises_to_nothing() {
    let s = summary("");
    assert!(s.is_empty());
    assert_eq!(s.insertions, 0);
    assert_eq!(s.deletions, 0);
}

#[test]
fn files_sort_by_size_then_path() {
    // Three files: one large, two the same size, so the tie-break is visible.
    let large = "\
diff --git a/big.rs b/big.rs
--- a/big.rs
+++ b/big.rs
@@ -1 +1,4 @@
-a
+b
+c
+d
";
    let small_one = ONE_FILE.replace("main.rs", "aaa.rs");
    let small_two = ONE_FILE.replace("main.rs", "zzz.rs");
    let diff = format!("{small_one}{small_two}{large}");
    let s = summary(&diff);
    let ordered = s.by_size();
    // The largest change comes first.
    assert_eq!(ordered[0].path, "big.rs");
    // Equal sizes fall back to path order, so the output is stable.
    assert_eq!(ordered[1].path, "src/aaa.rs");
    assert_eq!(ordered[2].path, "src/zzz.rs");
}

#[test]
fn rendering_names_the_totals_and_each_file() {
    let s = summary(ONE_FILE);
    let text = render(&s, 80);
    assert!(text.contains("1 file changed"), "{text}");
    assert!(text.contains("2 insertions(+)"), "{text}");
    assert!(text.contains("1 deletion(-)"), "{text}");
    assert!(text.contains("M src/main.rs"), "{text}");
}

#[test]
fn rendering_pluralises_correctly() {
    let diff = format!("{ONE_FILE}{}", ONE_FILE.replace("main.rs", "lib.rs"));
    let text = render(&summary(&diff), 80);
    assert!(text.contains("2 files changed"), "{text}");
    assert!(text.contains("4 insertions(+)"), "{text}");
    assert!(text.contains("2 deletions(-)"), "{text}");
}

#[test]
fn a_long_path_is_shortened_from_the_left() {
    let diff = "\
diff --git a/a/very/deep/nested/path/that/goes/on/file.rs b/a/very/deep/nested/path/that/goes/on/file.rs
--- a/a/very/deep/nested/path/that/goes/on/file.rs
+++ b/a/very/deep/nested/path/that/goes/on/file.rs
@@ -1 +1 @@
-a
+b
";
    let s = summary(diff);
    let text = render(&s, 40);
    // The file name survives; the front is elided.
    assert!(text.contains("file.rs"), "{text}");
    assert!(text.contains('…'), "{text}");
    for line in text.lines() {
        assert!(line.chars().count() <= 60, "too wide: {line:?}");
    }
}
