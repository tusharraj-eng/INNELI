//! Deterministic module graph and dependency validation primitives.
//! Parser-level `import`/`export` syntax is not part of the current grammar yet.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub type ModuleId = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleNode {
    pub id: ModuleId,
    pub path: PathBuf,
    pub dependencies: BTreeSet<ModuleId>,
}

impl ModuleNode {
    pub fn new(id: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            id: id.into(),
            path: path.into(),
            dependencies: BTreeSet::new(),
        }
    }
    pub fn depends_on(mut self, dependency: impl Into<String>) -> Self {
        self.dependencies.insert(dependency.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleGraphError {
    DuplicateModule(ModuleId),
    MissingDependency {
        module: ModuleId,
        dependency: ModuleId,
    },
    DependencyCycle(Vec<ModuleId>),
    PathOutsideRoot(PathBuf),
}

impl std::fmt::Display for ModuleGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateModule(id) => write!(f, "module '{id}' is already registered"),
            Self::MissingDependency { module, dependency } => write!(
                f,
                "module '{module}' depends on missing module '{dependency}'"
            ),
            Self::DependencyCycle(path) => {
                write!(f, "module dependency cycle: {}", path.join(" -> "))
            }
            Self::PathOutsideRoot(path) => write!(
                f,
                "module path '{}' is outside the project root",
                path.display()
            ),
        }
    }
}
impl std::error::Error for ModuleGraphError {}

#[derive(Debug, Clone, Default)]
pub struct ModuleGraph {
    nodes: BTreeMap<ModuleId, ModuleNode>,
}

impl ModuleGraph {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn insert(&mut self, node: ModuleNode) -> Result<(), ModuleGraphError> {
        if self.nodes.contains_key(&node.id) {
            return Err(ModuleGraphError::DuplicateModule(node.id));
        }
        self.nodes.insert(node.id.clone(), node);
        Ok(())
    }
    pub fn get(&self, id: &str) -> Option<&ModuleNode> {
        self.nodes.get(id)
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Return dependencies before dependants, rejecting missing modules and cycles.
    pub fn compilation_order(&self) -> Result<Vec<ModuleId>, ModuleGraphError> {
        fn visit(
            id: &str,
            graph: &ModuleGraph,
            temporary: &mut Vec<ModuleId>,
            permanent: &mut BTreeSet<ModuleId>,
            output: &mut Vec<ModuleId>,
        ) -> Result<(), ModuleGraphError> {
            if permanent.contains(id) {
                return Ok(());
            }
            if let Some(position) = temporary.iter().position(|item| item == id) {
                let mut cycle = temporary[position..].to_vec();
                cycle.push(id.to_owned());
                return Err(ModuleGraphError::DependencyCycle(cycle));
            }
            let node = graph
                .nodes
                .get(id)
                .ok_or_else(|| ModuleGraphError::MissingDependency {
                    module: temporary.last().cloned().unwrap_or_default(),
                    dependency: id.to_owned(),
                })?;
            temporary.push(id.to_owned());
            for dependency in &node.dependencies {
                visit(dependency, graph, temporary, permanent, output)?;
            }
            temporary.pop();
            permanent.insert(id.to_owned());
            output.push(id.to_owned());
            Ok(())
        }
        let mut output = Vec::with_capacity(self.nodes.len());
        let mut temporary = Vec::new();
        let mut permanent = BTreeSet::new();
        for id in self.nodes.keys() {
            visit(id, self, &mut temporary, &mut permanent, &mut output)?;
        }
        Ok(output)
    }

    /// Resolve a module file under `root`; absolute paths and parent traversal are rejected.
    pub fn resolve_path(root: &Path, relative: &Path) -> Result<PathBuf, ModuleGraphError> {
        if relative.is_absolute()
            || relative
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            return Err(ModuleGraphError::PathOutsideRoot(relative.to_path_buf()));
        }
        Ok(root.join(relative))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orders_dependencies_before_dependants() {
        let mut graph = ModuleGraph::new();
        graph
            .insert(ModuleNode::new("app", "src/main.inl").depends_on("util"))
            .unwrap();
        graph
            .insert(ModuleNode::new("util", "src/util.inl"))
            .unwrap();
        let order = graph.compilation_order().unwrap();
        assert!(
            order.iter().position(|x| x == "util").unwrap()
                < order.iter().position(|x| x == "app").unwrap()
        );
    }
    #[test]
    fn rejects_cycles_and_missing_dependencies() {
        let mut graph = ModuleGraph::new();
        graph
            .insert(ModuleNode::new("a", "a.inl").depends_on("b"))
            .unwrap();
        graph
            .insert(ModuleNode::new("b", "b.inl").depends_on("a"))
            .unwrap();
        assert!(matches!(
            graph.compilation_order(),
            Err(ModuleGraphError::DependencyCycle(_))
        ));
        let mut missing = ModuleGraph::new();
        missing
            .insert(ModuleNode::new("a", "a.inl").depends_on("absent"))
            .unwrap();
        assert!(matches!(
            missing.compilation_order(),
            Err(ModuleGraphError::MissingDependency { .. })
        ));
    }
    #[test]
    fn prevents_parent_path_traversal() {
        assert!(
            ModuleGraph::resolve_path(Path::new("project"), Path::new("../secret.inl")).is_err()
        );
    }
}
