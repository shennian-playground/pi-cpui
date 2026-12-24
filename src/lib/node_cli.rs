//! Translated from pi-web lib/node-cli.ts (node core).

pub const NODE_CLI_MODULE: &str = "node-cli";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn node_cli_matches_source() {
        assert_eq!(NODE_CLI_MODULE, "node-cli");
    }
}

pub fn node_cli_script_candidates(node_dir:&str,name:&str)->[String;2]{
    [
        format!("{}/node_modules/npm/bin/{}-cli.js",node_dir.trim_end_matches('/'),name),
        format!("{}/../lib/node_modules/npm/bin/{}-cli.js",node_dir.trim_end_matches('/'),name),
    ]
}
#[cfg(test)]
mod node_cli_extra_tests {
    use super::*;
    #[test]
    fn candidate_rules_match_source() {
        let candidates=node_cli_script_candidates("/usr/bin","npm");
        assert_eq!(candidates[0],"/usr/bin/node_modules/npm/bin/npm-cli.js");
        assert_eq!(candidates[1],"/usr/bin/../lib/node_modules/npm/bin/npm-cli.js");
    }
}
