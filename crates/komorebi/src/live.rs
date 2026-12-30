//! Remembers what komorebi shows although it isn't saved, and how to go back.

use crate::direct::DirectCommand;
use crate::shown::Shown;

/// What komorebi shows only for now. The settings file has other values.
#[derive(Debug, Default)]
pub struct Live {
    /// The last step for each thing that differs from the file.
    steps: Vec<Step>,
}

/// One change, with the way back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Makes the change.
    command: DirectCommand,
    /// Brings back what the file says.
    back: DirectCommand,
}

impl Step {
    /// The command that makes the change.
    pub fn command(&self) -> &DirectCommand {
        &self.command
    }
}

impl Live {
    /// Whether komorebi shows what the file says.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Forgets everything, for example as komorebi was stopped.
    pub fn forget(&mut self) {
        self.steps.clear();
    }

    /// Whether something of a workspace is only shown for now.
    pub fn has_workspaces(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| step.command.workspace().is_some())
    }

    /// Adds the workspaces that show something for now. They need their way back, even if somebody goes to
    /// another workspace in the meantime.
    pub fn add_workspaces(&self, shown: &mut [Shown]) {
        let changed = self.steps.iter().filter_map(|it| it.command.workspace());
        for (monitor, workspace) in changed {
            if let Some(shown) = shown.get_mut(monitor)
                && !shown.workspaces.contains(&workspace)
            {
                shown.workspaces.push(workspace);
            }
        }
    }

    /// Whether something new has no known old value.
    pub fn lacks_way_back(&self, saved: &[DirectCommand], wanted: &[DirectCommand]) -> bool {
        let mut wanted = wanted.iter();
        wanted.any(|one| self.way_back(one, saved, &[]).is_none())
    }

    /// The steps from what komorebi shows now to the new settings.
    ///
    /// `in_use` has the values that komorebi uses for settings that aren't in the file. Whatever can't be
    /// taken back is left out.
    pub fn steps(
        &self,
        saved: &[DirectCommand],
        wanted: &[DirectCommand],
        in_use: &[DirectCommand],
    ) -> Vec<Step> {
        let new = wanted.iter().filter_map(|command| {
            let back = self.way_back(command, saved, in_use)?;
            let command = command.clone();
            Some(Step { command, back })
        });
        let gone = self.steps.iter().filter_map(|step| {
            let is_gone = find(wanted, &step.command).is_none();
            let back = find(saved, &step.back).unwrap_or(&step.back).clone();
            let command = back.clone();
            is_gone.then_some(Step { command, back })
        });
        new.chain(gone)
            .filter(|step| self.now(step) != &step.command)
            .collect()
    }

    /// Remembers a step that komorebi has taken.
    pub fn remember(&mut self, step: Step) {
        self.steps
            .retain(|one| !one.command.has_target_of(&step.command));
        if step.command != step.back {
            self.steps.push(step);
        }
    }

    /// Forgets what is in the file by now.
    pub fn forget_saved(&mut self, saved: &[DirectCommand]) {
        self.steps
            .retain(|step| find(saved, &step.command) != Some(&step.command));
    }

    /// What komorebi shows before this step.
    fn now<'a>(&'a self, step: &'a Step) -> &'a DirectCommand {
        let mut steps = self.steps.iter();
        steps
            .find(|one| one.command.has_target_of(&step.command))
            .map_or(&step.back, |one| &one.command)
    }

    /// The command that brings back the old value. The file knows it best, as it can be newer than the
    /// step.
    fn way_back(
        &self,
        command: &DirectCommand,
        saved: &[DirectCommand],
        in_use: &[DirectCommand],
    ) -> Option<DirectCommand> {
        let mut steps = self.steps.iter();
        find(saved, command)
            .or_else(|| {
                let step = steps.find(|one| one.command.has_target_of(command))?;
                Some(&step.back)
            })
            .or_else(|| find(in_use, command))
            .cloned()
            .or_else(|| command.without_offset())
    }
}

/// The command that changes the same thing.
fn find<'a>(commands: &'a [DirectCommand], wanted: &DirectCommand) -> Option<&'a DirectCommand> {
    commands.iter().find(|one| one.has_target_of(wanted))
}
