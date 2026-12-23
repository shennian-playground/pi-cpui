//! Translated from pi-web hooks/useMathPlugins.ts (plugin core).

pub const MATH_PLUGINS_HOOK: &str = "useMathPlugins";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math_plugins_matches_source() {
        assert_eq!(MATH_PLUGINS_HOOK, "useMathPlugins");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct MathPluginsState { pub loaded: bool }
impl MathPluginsState {
    pub fn on_loaded(&mut self){ self.loaded=true; }
}
pub fn math_plugins_wrapped(loaded:bool,plugins:&[&str],rehype_math_name:&str)->Vec<String>{
    plugins.iter().map(|plugin|{
        if !loaded && *plugin==rehype_math_name { format!("{}+onLoaded",plugin) } else { plugin.to_string() }
    }).collect()
}
#[cfg(test)]
mod use_math_plugins_extra_tests {
    use super::*;
    #[test]
    fn wraps_only_until_loaded() {
        assert_eq!(math_plugins_wrapped(false,&["rehypeMath","other"],"rehypeMath"),vec!["rehypeMath+onLoaded","other"]);
        assert_eq!(math_plugins_wrapped(true,&["rehypeMath"],"rehypeMath"),vec!["rehypeMath"]);
    }
}
