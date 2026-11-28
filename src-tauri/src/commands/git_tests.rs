use super::git_ops::*;
use crate::git;
use std::fs;
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    git::run(root, &["init"]).unwrap();
    git::run(root, &["config", "core.autocrlf", "false"]).unwrap();
    git::run(root, &["config", "user.name", "GitDiff Test"]).unwrap();
    git::run(root, &["config", "user.email", "test@example.test"]).unwrap();
    dir
}
#[test]
fn real_git_stage_commit_diff_and_discard() {
    let dir = repo();
    let root = dir.path().to_str().unwrap().to_string();
    let file = "空 格.txt";
    fs::write(dir.path().join(file), "first\n").unwrap();
    assert_eq!(git_status(root.clone()).unwrap()[0].area, "untracked");
    git_action(root.clone(), "stage".into(), vec![file.into()], None).unwrap();
    git_action(
        root.clone(),
        "commit".into(),
        vec![],
        Some("initial".into()),
    )
    .unwrap();
    let hash = git::run(&root, &["rev-parse", "HEAD"])
        .unwrap()
        .trim()
        .to_string();
    let historical = git_diff(
        root.clone(),
        file.into(),
        "history".into(),
        Some(hash),
        false,
        None,
    )
    .unwrap();
    let historical = serde_json::to_value(historical).unwrap();
    assert!(historical["patch"].as_str().unwrap().contains("+first"));
    fs::write(dir.path().join(file), "second\n").unwrap();
    git_action(root.clone(), "stage".into(), vec![file.into()], None).unwrap();
    fs::write(dir.path().join(file), "third\n").unwrap();
    let rows = git_status(root.clone()).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].area, "staged");
    assert_eq!(rows[1].area, "unstaged");
    git_diff(
        root.clone(),
        file.into(),
        "staged".into(),
        None,
        false,
        None,
    )
    .unwrap();
    git_discard(root.clone(), file.into(), "unstaged".into()).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join(file)).unwrap(),
        "second\n"
    );
    git_action(root.clone(), "unstage".into(), vec![file.into()], None).unwrap();
    assert_eq!(git_status(root.clone()).unwrap()[0].area, "unstaged");
    assert_eq!(git_history(root).unwrap().len(), 1);
}
#[test]
fn unborn_unstage_keeps_worktree_and_discard_removes_added_file() {
    let dir = repo();
    let root = dir.path().to_str().unwrap().to_string();
    fs::write(dir.path().join("a.txt"), "staged").unwrap();
    git_action(root.clone(), "stage".into(), vec!["a.txt".into()], None).unwrap();
    fs::write(dir.path().join("a.txt"), "edited").unwrap();
    git_action(root.clone(), "unstage".into(), vec!["a.txt".into()], None).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "edited"
    );
    git_action(root.clone(), "stage".into(), vec!["a.txt".into()], None).unwrap();
    git_discard(root, "a.txt".into(), "staged".into()).unwrap();
    assert!(!dir.path().join("a.txt").exists());
}

#[test]
fn history_diff_rejects_empty_or_missing_commit_before_running_git() {
    let dir = repo();
    let root = dir.path().to_str().unwrap().to_string();
    for commit in [Some(String::new()), None, Some(" ".into())] {
        let error = git_diff(
            root.clone(),
            "a.txt".into(),
            "history".into(),
            commit,
            false,
            None,
        )
        .err()
        .expect("history diffs require a commit");
        assert_eq!(error, "请先选择有效的历史提交");
    }
}
