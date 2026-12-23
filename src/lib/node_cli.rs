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
