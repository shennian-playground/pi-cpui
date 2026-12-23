//! Translated from pi-web lib/search-tree.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct SearchTreeNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<SearchTreeNode>,
}

fn insert(nodes: &mut Vec<SearchTreeNode>, segments: &[&str], prefix: &str) {
    if segments.is_empty() {
        return;
    }
    let path = if prefix.is_empty() { segments[0].to_string() } else { format!("{prefix}/{}", segments[0]) };
    let index = match nodes.iter().position(|node| node.path == path) {
        Some(index) => index,
        None => {
            nodes.push(SearchTreeNode {
                name: segments[0].to_string(),
                path: path.clone(),
                is_dir: segments.len() > 1,
                children: Vec::new(),
            });
            nodes.len() - 1
        }
    };
    insert(&mut nodes[index].children, &segments[1..], &path);
}

fn sort_nodes(nodes: &mut [SearchTreeNode]) {
    nodes.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.cmp(&b.name),
    });
    for node in nodes {
        sort_nodes(&mut node.children);
    }
}

pub fn build_search_tree(paths: &[String]) -> Vec<SearchTreeNode> {
    let mut roots = Vec::new();
    for path in paths {
        let segments: Vec<&str> = path.split('/').collect();
        insert(&mut roots, &segments, "");
    }
    sort_nodes(&mut roots);
    roots
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tree_matches_source() {
        let tree = build_search_tree(&["b.txt".into(), "a/c.txt".into(), "a/b.txt".into()]);
        assert_eq!(tree[0].name, "a");
        assert_eq!(tree[0].children[0].name, "b.txt");
        assert_eq!(tree[1].name, "b.txt");
    }
}
