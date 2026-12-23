use std::collections::HashMap;

use strum::Display;

use super::{LEVELS, LearningModule, LearningPath, ModuleProgress, completed};

/// Why a module is locked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[strum(serialize_all = "lowercase")]
pub enum LockReason {
    /// A module of a lower level comes first.
    Level,
    /// An earlier module of the same level comes first.
    Sequential,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lock {
    /// The first incomplete module in learning order.
    pub blocked_by: String,
    pub reason: LockReason,
}

/// Whether a learner may start a module.
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleGate {
    pub module_slug: String,
    pub level: String,
    /// Index in the path as declared.
    pub position: usize,
    pub completed: bool,
    /// `None` when the module is open.
    pub lock: Option<Lock>,
}

/// Unknown levels come last, so that a mistagged module never locks the others.
fn rank(level: &str) -> usize {
    let known = LEVELS.iter().position(|known| *known == level);
    known.unwrap_or(LEVELS.len())
}

/// The gates of a path, in declared order.
///
/// Modules are learned by level, and within a level in declared order. The first incomplete one
/// locks all that follow. Modules that no longer exist are left out.
pub fn gates(
    path: &LearningPath,
    modules: &[LearningModule],
    progress: &[ModuleProgress],
) -> Vec<ModuleGate> {
    let modules: HashMap<_, _> = modules.iter().map(|m| (m.slug.as_str(), m)).collect();
    let declared: Vec<_> = path
        .module_slugs
        .iter()
        .enumerate()
        .filter_map(|(position, slug)| Some((position, *modules.get(slug.as_str())?)))
        .collect();
    let mut learning_order = declared.clone();
    learning_order.sort_by_key(|(position, module)| (rank(&module.level), *position));

    let mut blocker: Option<&LearningModule> = None;
    // A module declared twice has one gate, that of its last turn.
    let mut by_slug = HashMap::new();
    for (position, module) in learning_order {
        let gate = ModuleGate {
            module_slug: module.slug.clone(),
            level: module.level.clone(),
            position,
            completed: completed(progress, &module.slug),
            lock: blocker.map(|blocker| lock(blocker, module)),
        };
        if !gate.completed {
            blocker.get_or_insert(module);
        }
        by_slug.insert(module.slug.as_str(), gate);
    }
    declared
        .iter()
        .filter_map(|(_, module)| by_slug.get(module.slug.as_str()).cloned())
        .collect()
}

fn lock(blocker: &LearningModule, module: &LearningModule) -> Lock {
    let reason = if rank(&blocker.level) < rank(&module.level) {
        LockReason::Level
    } else {
        LockReason::Sequential
    };
    Lock {
        blocked_by: blocker.slug.clone(),
        reason,
    }
}

/// The module to work on next, or `None` when all are complete.
pub fn next_module(gates: &[ModuleGate]) -> Option<&str> {
    gates
        .iter()
        .filter(|gate| gate.lock.is_none() && !gate.completed)
        .min_by_key(|gate| (rank(&gate.level), gate.position))
        .map(|gate| gate.module_slug.as_str())
}
