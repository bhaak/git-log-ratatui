use std::rc::Rc;

use gleisbau::print::format::CommitFormat;
use gleisbau::settings::{
    BranchOrder, BranchSettings, BranchSettingsDef, Characters, MergePatterns, Settings,
};

use crate::domain::BranchScope;

fn base_settings(include_remote: bool) -> Settings {
    Settings {
        reverse_commit_order: false,
        debug: false,
        compact: false,
        colored: false,
        include_remote,
        format: CommitFormat::OneLine,
        wrapping: None,
        characters: Characters::thin(),
        branch_order: BranchOrder::ShortestFirst(true),
        branches: BranchSettings::from(BranchSettingsDef::simple())
            .expect("simple branching model is valid"),
        merge_patterns: MergePatterns::default(),
    }
}

thread_local! {
    /// Graph settings are built once per thread and then shared through an Rc,
    /// which is what gleisbau's builder requires. An Rc is not Sync, so a
    /// process wide static is not an option.
    static SETTINGS_WITH_REMOTE: Rc<Settings> = Rc::new(base_settings(true));
    static SETTINGS_LOCAL_ONLY: Rc<Settings> = Rc::new(base_settings(false));
}

/// Graph settings for the requested branch scope.
///
/// The returned `Rc` is a cheap reference count bump; the underlying settings
/// are immutable for the lifetime of the thread.
pub fn create_graph_settings(scope: BranchScope) -> Rc<Settings> {
    match scope {
        BranchScope::All | BranchScope::Remote | BranchScope::Tags | BranchScope::Stash => {
            SETTINGS_WITH_REMOTE.with(Rc::clone)
        }
        BranchScope::Local => SETTINGS_LOCAL_ONLY.with(Rc::clone),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_graph_settings_all_scope() {
        let settings = create_graph_settings(BranchScope::All);
        assert!(settings.include_remote);
        assert!(!settings.reverse_commit_order);
        assert!(!settings.debug);
        assert!(!settings.compact);
        assert!(!settings.colored);
    }

    #[test]
    fn test_create_graph_settings_local_scope() {
        let settings = create_graph_settings(BranchScope::Local);
        assert!(!settings.include_remote);
    }

    #[test]
    fn test_create_graph_settings_remote_scope() {
        let settings = create_graph_settings(BranchScope::Remote);
        assert!(settings.include_remote);
    }

    #[test]
    fn test_create_graph_settings_tags_scope() {
        let settings = create_graph_settings(BranchScope::Tags);
        assert!(settings.include_remote);
    }

    #[test]
    fn test_create_graph_settings_stash_scope() {
        let settings = create_graph_settings(BranchScope::Stash);
        assert!(settings.include_remote);
    }
}
