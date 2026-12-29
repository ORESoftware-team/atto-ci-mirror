//! Host-side planner for compiler-resolved scopes. No dependency completeness claim.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Scope {
    pub package: String,
    pub namespace: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Dimension {
    Source,
    Interface,
    Implementation,
    Diagnostics,
    Ownership,
    Effects,
    Lookup,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Dependency {
    pub provider: Scope,
    pub consumed: Dimension,
    pub consumer: Scope,
}

/// Select direct consumers of changed dimensions. Downstream propagation requires
/// recomputing their fingerprints; this function deliberately does not guess them.
/// Incomplete evidence conservatively selects every known scope.
pub fn plan(
    known: &BTreeSet<Scope>,
    changes: &BTreeMap<Scope, BTreeSet<Dimension>>,
    dependencies: &[Dependency],
    complete: bool,
) -> BTreeSet<Scope> {
    if changes.is_empty() {
        return BTreeSet::new();
    }
    if !complete {
        return known.iter().chain(changes.keys()).cloned().collect();
    }
    let mut selected: BTreeSet<_> = changes.keys().cloned().collect();
    for edge in dependencies {
        if changes.get(&edge.provider).is_some_and(|d| d.contains(&edge.consumed)) {
            selected.insert(edge.consumer.clone());
        }
    }
    selected
}

/// Conservative closure for cases where downstream fingerprints cannot yet be
/// recomputed. Cycles terminate and unrelated scopes remain untouched.
pub fn conservative_closure(
    seeds: &BTreeSet<Scope>,
    dependencies: &[Dependency],
) -> BTreeSet<Scope> {
    let mut reverse = BTreeMap::<&Scope, BTreeSet<&Scope>>::new();
    for edge in dependencies {
        reverse.entry(&edge.provider).or_default().insert(&edge.consumer);
    }
    let mut seen = seeds.clone();
    let mut queue: VecDeque<_> = seeds.iter().cloned().collect();
    while let Some(scope) = queue.pop_front() {
        if let Some(consumers) = reverse.get(&scope) {
            for consumer in consumers {
                if seen.insert((*consumer).clone()) {
                    queue.push_back((*consumer).clone());
                }
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scope(package: &str) -> Scope {
        Scope { package: package.into(), namespace: "worker".into() }
    }

    #[test]
    fn diagnostic_changes_do_not_select_interface_only_consumers() {
        let a = scope("a");
        let b = scope("b");
        let c = scope("c");
        let known = BTreeSet::from([a.clone(), b.clone(), c.clone()]);
        let edges = [
            Dependency { provider: a.clone(), consumed: Dimension::Interface, consumer: b.clone() },
            Dependency { provider: a.clone(), consumed: Dimension::Diagnostics, consumer: c.clone() },
        ];
        let changes = BTreeMap::from([(a.clone(), BTreeSet::from([Dimension::Diagnostics]))]);
        assert_eq!(plan(&known, &changes, &edges, true), BTreeSet::from([a, c]));
        assert_eq!(plan(&known, &changes, &edges, false), known);
        assert!(plan(&known, &BTreeMap::new(), &edges, false).is_empty());
    }
}
