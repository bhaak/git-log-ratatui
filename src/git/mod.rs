pub mod branches;
pub mod commits;
pub mod decorations;
pub mod diff;
pub mod graph_conv;

use std::path::Path;

use tracing::info;

use crate::error::AppError;

/// Commit subject as lossy UTF-8.
///
/// git2 0.21 reports the summary as a `Result<Option<&str>, Error>` because the
/// bytes may not be valid UTF-8. Invalid or missing subjects degrade to an empty
/// string instead of failing the whole commit listing.
pub fn commit_subject(commit: &git2::Commit<'_>) -> String {
    commit
        .summary_bytes()
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default()
}

/// Wrapper around git2 for core git operations with gleisbau integration.
pub struct GitRepository {
    repo: git2::Repository,
    repo_path: String,
}

impl GitRepository {
    /// Open a git repository at the given path.
    pub fn open(path: &str) -> Result<Self, AppError> {
        let repo = git2::Repository::open(Path::new(path))?;
        info!("Repository opened at {}", path);
        Ok(GitRepository {
            repo,
            repo_path: path.to_string(),
        })
    }

    /// Detect the repository's default branch by checking remote HEAD first,
    /// then falling back to the local HEAD.
    pub fn detect_default_branch(&self) -> Option<String> {
        if let Ok(r) = self.repo.find_reference("refs/remotes/origin/HEAD") {
            if let Ok(Some(target)) = r.symbolic_target() {
                if let Some(name) = target.strip_prefix("refs/remotes/origin/") {
                    return Some(name.to_string());
                }
            }
        }
        if let Ok(head) = self.repo.head() {
            if head.is_branch() {
                return head.shorthand().ok().map(|s| s.to_string());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetch_commits_on_current_repo() {
        let git = GitRepository::open(".").expect("failed to open repository");
        let commits = git
            .fetch_commits(None, crate::domain::BranchScope::All, None)
            .expect("fetch_commits failed");
        assert!(!commits.is_empty(), "expected at least one commit");

        let has_graph = commits.iter().any(|c| !c.graph.trim().is_empty());
        assert!(
            has_graph,
            "expected at least one commit with non-empty graph line"
        );

        let all_have_hashes = commits.iter().all(|c| !c.hash.is_empty());
        assert!(
            all_have_hashes,
            "expected all commits to have hashes in linear history"
        );
    }

    #[test]
    fn test_fetch_commits_for_branch_with_shorthand_name() {
        use std::process::Command;
        use std::sync::atomic::{AtomicUsize, Ordering};

        static CNT: AtomicUsize = AtomicUsize::new(0);
        let id = CNT.fetch_add(1, Ordering::SeqCst);
        let pid = std::process::id();
        let tmp = std::env::temp_dir().join(format!("git-test-branch-head-{pid}-{id}"));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let run = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(&tmp)
                .args(args)
                .output()
                .expect("git command failed")
        };

        run(&["init", "--initial-branch=main"]);
        run(&["config", "user.name", "Test"]);
        run(&["config", "user.email", "test@test.com"]);
        std::fs::write(tmp.join("file"), "content").unwrap();
        run(&["add", "."]);
        run(&["commit", "-m", "root"]);

        run(&["checkout", "-b", "feature/test"]);
        std::fs::write(tmp.join("file"), "feature").unwrap();
        run(&["add", "."]);
        run(&["commit", "-m", "feature commit"]);
        let feat_hash = String::from_utf8(run(&["rev-parse", "--short", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_string();

        run(&["checkout", "main"]);
        std::fs::write(tmp.join("file"), "main after branch").unwrap();
        run(&["add", "."]);
        run(&["commit", "-m", "main commit"]);

        let git = GitRepository::open(&tmp.to_string_lossy()).unwrap();
        let commits = git
            .fetch_commits(
                Some("feature/test"),
                crate::domain::BranchScope::Local,
                None,
            )
            .expect("fetch_commits for feature/test failed");

        assert!(!commits.is_empty(), "should have commits for feature/test");

        let has_feature_head = commits.iter().any(|c| {
            !c.hash.is_empty() && c.hash.len() >= feat_hash.len() && c.hash.starts_with(&feat_hash)
        });
        assert!(
            has_feature_head,
            "feature/test HEAD ({}) not found in fetched commits",
            feat_hash
        );

        let commits_simple = git
            .fetch_commits_simplified(
                Some("feature/test"),
                crate::domain::BranchScope::Local,
                None,
            )
            .expect("fetch_commits_simplified for feature/test failed");
        assert!(
            !commits_simple.is_empty(),
            "should have commits for feature/test (simplified)"
        );
        let has_feature_head_simple = commits_simple.iter().any(|c| {
            !c.hash.is_empty() && c.hash.len() >= feat_hash.len() && c.hash.starts_with(&feat_hash)
        });
        assert!(
            has_feature_head_simple,
            "feature/test HEAD ({}) not found in simplified commits",
            feat_hash
        );

        let main_commits = git
            .fetch_commits_simplified(Some("main"), crate::domain::BranchScope::Local, None)
            .expect("fetch_commits_simplified for main failed");
        assert!(
            !main_commits.is_empty(),
            "should have commits for main (simplified)"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
