//! Translated from pi-web lib/search-tree.ts, function by function:
//! `SearchTreeNode` (`{ name, path, isDir, children }`), `buildSearchTree(paths)`
//! — the flat search-result paths are folded into a directory tree: each path
//! is split on `"/"`, the running `currentPath` is `"" → segment` then
//! `currentPath + "/" + segment`, an existing node for that path is reused (so
//! duplicate paths collapse into one node), and a new node is
//! `{ name: segment, path: currentPath, isDir: i < segments.length - 1,
//! children: [] }` appended to the current level; then every level is sorted
//! with "directories come before files and siblings are sorted alphabetically
//! at every level" — `a.isDir !== b.isDir ? (a.isDir ? -1 : 1) :
//! a.name.localeCompare(b.name)`.
//!
//! TODO(untranslated): `localeCompare`'s locale collation — the port uses a
//! code-point comparison here; the comparator's shape (directory first, then
//! name) is exact.

pub const MODULE: &str = "lib/search-tree.ts";

/// The path separator results are split on.
pub const PATH_SEPARATOR: char = '/';

/// One node of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchTreeNode {
    pub name: String,
    /// Full relative path of this node, e.g. `components/App.tsx` or
    /// `components`.
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<SearchTreeNode>,
}

/// The comparator: a directory before a file; otherwise by name.
pub fn search_tree_order(left: &SearchTreeNode, right: &SearchTreeNode) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (left.is_dir, right.is_dir) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => left.name.cmp(&right.name),
    }
}

/// The recursive sort over one level and its children.
fn sort_nodes(nodes: &mut Vec<SearchTreeNode>) {
    nodes.sort_by(search_tree_order);
    for node in nodes.iter_mut() {
        sort_nodes(&mut node.children);
    }
}

/// `buildSearchTree(paths)`: fold flat paths into a directory tree with
/// duplicates collapsed into one node, directories first, siblings sorted at
/// every level. The source's `byPath` map becomes an arena keyed by path:
/// each node lists the paths of its direct children, so an existing node is
/// found by path alone.
pub fn build_search_tree(paths: &[String]) -> Vec<SearchTreeNode> {
    let mut by_path: Vec<ArenaNode> = Vec::new();
    let mut roots: Vec<String> = Vec::new();

    for relative in paths {
        let segments: Vec<&str> = relative.split(PATH_SEPARATOR).collect();
        let mut current_path = String::new();
        let mut parent: Option<String> = None;
        for (index, segment) in segments.iter().enumerate() {
            current_path = if current_path.is_empty() {
                (*segment).to_string()
            } else {
                format!("{current_path}/{segment}")
            };
            let is_dir = index + 1 < segments.len();
            if !by_path.iter().any(|node| node.path == current_path) {
                by_path.push(ArenaNode {
                    name: (*segment).to_string(),
                    path: current_path.clone(),
                    is_dir,
                    children: Vec::new(),
                });
                match &parent {
                    None => roots.push(current_path.clone()),
                    Some(parent_path) => {
                        if let Some(parent_node) =
                            by_path.iter_mut().find(|node| &node.path == parent_path)
                        {
                            parent_node.children.push(current_path.clone());
                        }
                    }
                }
            }
            parent = Some(current_path.clone());
        }
    }

    fn materialize(path: &str, by_path: &[ArenaNode]) -> SearchTreeNode {
        let node = by_path
            .iter()
            .find(|node| node.path == path)
            .expect("children are always inserted");
        let mut children: Vec<SearchTreeNode> = node
            .children
            .iter()
            .map(|child| materialize(child, by_path))
            .collect();
        sort_nodes(&mut children);
        SearchTreeNode {
            name: node.name.clone(),
            path: node.path.clone(),
            is_dir: node.is_dir,
            children,
        }
    }

    let mut result: Vec<SearchTreeNode> = roots
        .iter()
        .map(|root| materialize(root, &by_path))
        .collect();
    sort_nodes(&mut result);
    result
}

/// `SearchTreeNode` while it is still in the path arena: its children are
/// paths, not nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArenaNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_separator_matches_source() {
        assert_eq!(PATH_SEPARATOR, '/');
    }

    #[test]
    fn the_comparator_puts_directories_first() {
        let dir = SearchTreeNode {
            name: "zeta".into(),
            path: "zeta".into(),
            is_dir: true,
            children: vec![],
        };
        let file = SearchTreeNode {
            name: "alpha".into(),
            path: "alpha".into(),
            is_dir: false,
            children: vec![],
        };
        assert_eq!(
            search_tree_order(&dir, &file),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            search_tree_order(&file, &dir),
            std::cmp::Ordering::Greater
        );
        // Two files sort by name.
        let other = SearchTreeNode {
            name: "beta".into(),
            path: "beta".into(),
            is_dir: false,
            children: vec![],
        };
        assert_eq!(
            search_tree_order(&file, &other),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn the_tree_folds_paths_and_sorts_them() {
        let paths = vec![
            "components/App.tsx".to_string(),
            "lib/util.ts".to_string(),
            "components/B.tsx".to_string(),
            "README.md".to_string(),
        ];
        let tree = build_search_tree(&paths);
        // Directories first at the root: components, lib, then the README.
        let names: Vec<&str> = tree.iter().map(|node| node.name.as_str()).collect();
        assert_eq!(names, vec!["components", "lib", "README.md"]);
        // The components children are sorted by name.
        let components = &tree[0];
        assert!(components.is_dir);
        let child_names: Vec<&str> = components
            .children
            .iter()
            .map(|node| node.name.as_str())
            .collect();
        assert_eq!(child_names, vec!["App.tsx", "B.tsx"]);
        // A file node is not a directory.
        let readme = &tree[2];
        assert!(!readme.is_dir);
        assert!(readme.children.is_empty());
        // Paths are full relative paths.
        assert_eq!(components.children[0].path, "components/App.tsx");
    }

    #[test]
    fn duplicate_paths_collapse_into_one_node() {
        let paths = vec![
            "src/a.ts".to_string(),
            "src/a.ts".to_string(),
            "src/b.ts".to_string(),
        ];
        let tree = build_search_tree(&paths);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].children.len(), 2);
    }

    #[test]
    fn a_single_segment_path_is_a_file() {
        let tree = build_search_tree(&["only.txt".to_string()]);
        assert_eq!(tree.len(), 1);
        assert!(!tree[0].is_dir);
        assert_eq!(tree[0].path, "only.txt");
    }

    #[test]
    fn a_shared_prefix_becomes_one_directory() {
        let paths = vec!["a/b/c.ts".to_string(), "a/b/d.ts".to_string(), "a/e.ts".to_string()];
        let tree = build_search_tree(&paths);
        assert_eq!(tree.len(), 1);
        let a = &tree[0];
        assert_eq!(a.name, "a");
        // b is a directory, e.ts a file: b first.
        assert_eq!(a.children.len(), 2);
        assert_eq!(a.children[0].name, "b");
        assert_eq!(a.children[1].name, "e.ts");
        assert_eq!(a.children[0].children.len(), 2);
        assert!(a.children[0].children.iter().all(|node| !node.is_dir));
    }
}

#[cfg(test)]
mod search_tree_depth_tests {
    use super::*;

    #[test]
    fn directories_sort_before_files_lexicographically_at_every_level() {
        let paths = vec![
            "b.txt".to_string(),
            "a.txt".to_string(),
            "zdir/inner.ts".to_string(),
            "adir/inner.ts".to_string(),
        ];
        let tree = build_search_tree(&paths);
        let names: Vec<&str> = tree.iter().map(|node| node.name.as_str()).collect();
        assert_eq!(names, vec!["adir", "zdir", "a.txt", "b.txt"]);
    }

    #[test]
    fn an_existing_directory_path_wins_over_a_later_file_claim() {
        // The Map keeps the first node for a path, so `a` stays a directory
        // after `a/b` created it even when `a` appears later.
        let tree = build_search_tree(&["a/b".to_string(), "a".to_string()]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].name, "a");
        assert!(tree[0].is_dir);
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].path, "a/b");
    }

    #[test]
    fn shared_prefix_reuses_the_same_intermediate_nodes() {
        let tree = build_search_tree(&[
            "src/lib/a.ts".to_string(),
            "src/lib/b.ts".to_string(),
            "src/main.rs".to_string(),
        ]);
        assert_eq!(tree.len(), 1);
        let src = &tree[0];
        assert_eq!(src.children.len(), 2);
        let lib = src.children.iter().find(|node| node.name == "lib").unwrap();
        assert!(lib.is_dir);
        assert_eq!(lib.children.len(), 2);
        let file = src.children.iter().find(|node| node.name == "main.rs").unwrap();
        assert!(!file.is_dir);
    }

    #[test]
    fn empty_and_empty_segment_paths_keep_source_split_behaviour() {
        assert_eq!(build_search_tree(&[]), Vec::<SearchTreeNode>::new());
        let tree = build_search_tree(&["a//b".to_string()]);
        assert_eq!(tree[0].name, "a");
        // split("/") keeps the empty segment as a child node named "".
        assert_eq!(tree[0].children[0].name, "");
        assert_eq!(tree[0].children[0].path, "a/");
        assert_eq!(tree[0].children[0].children[0].path, "a//b");
    }
}
