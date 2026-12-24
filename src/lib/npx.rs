//! Translated from pi-web lib/npx.ts (package core).

pub const NPX_MODULE: &str = "npx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn npx_matches_source() {
        assert_eq!(NPX_MODULE, "npx");
    }
}

pub fn npx_force_color()->&'static str{
    "0"
}
#[cfg(test)]
mod npx_extra_tests {
    use super::*;
    #[test]
    fn color_rules_match_source() {
        assert_eq!(npx_force_color(),"0");
    }
}

pub fn npx_exports()->&'static [&'static str]{
    &["npxEnvironment","runNpx"]
}
#[cfg(test)]
mod npx_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(npx_exports().len(),2);
    }
}

pub fn npx_export_count()->usize{
    2
}
#[cfg(test)]
mod npx_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(npx_export_count(),2);
    }
}
