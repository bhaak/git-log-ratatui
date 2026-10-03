use crate::view::Panel;

/// Which of the toggleable panels (Branches, Commits, Diff) are currently shown.
///
/// Search and Scope are not toggled directly: they belong to the right column
/// and are visible as long as Commits or Diff is visible, because they only
/// filter the commit list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelVisibility {
    pub branches: bool,
    pub commits: bool,
    pub diff: bool,
}

impl Default for PanelVisibility {
    fn default() -> Self {
        PanelVisibility {
            branches: true,
            commits: true,
            diff: true,
        }
    }
}

impl PanelVisibility {
    /// Whether the right column (Search, Scope, Commits, Diff) is shown at all.
    pub fn right_column_visible(&self) -> bool {
        self.commits || self.diff
    }

    /// Whether the given panel is currently shown.
    pub fn is_visible(&self, panel: Panel) -> bool {
        match panel {
            Panel::Branches => self.branches,
            Panel::Commits => self.commits,
            Panel::Diff => self.diff,
            Panel::Search | Panel::Scope => self.right_column_visible(),
        }
    }

    /// Whether the given panel may be hidden. The last visible toggleable
    /// panel must stay, otherwise the screen would be empty. Search and
    /// Scope are never toggled directly.
    pub fn can_hide(&self, panel: Panel) -> bool {
        let visible_count = [self.branches, self.commits, self.diff]
            .iter()
            .filter(|&&v| v)
            .count();
        match panel {
            Panel::Search | Panel::Scope => false,
            _ => self.is_visible(panel) && visible_count > 1,
        }
    }

    /// Show or hide a toggleable panel. Search and Scope are ignored.
    pub fn set(&mut self, panel: Panel, visible: bool) {
        match panel {
            Panel::Branches => self.branches = visible,
            Panel::Commits => self.commits = visible,
            Panel::Diff => self.diff = visible,
            Panel::Search | Panel::Scope => {}
        }
    }
}
