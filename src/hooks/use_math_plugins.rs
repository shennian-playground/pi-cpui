//! Translated from pi-web hooks/useMathPlugins.ts, function by function:
//! `useMathPlugins(plugins)` — a `loaded` state starting false, and the
//! memoised list returned to one `ReactMarkdown`: while `loaded` is false the
//! `rehypeMath` entry is swapped for `[rehypeMath, { onLoaded: () =>
//! setLoaded(true) }]` so the renderer renders again once KaTeX has loaded for
//! a formula it shows; every other plugin is passed through unchanged. Once
//! `loaded` is true the original list is returned, and markdown without a
//! formula never loads KaTeX or renders twice.
//!
//! TODO(untranslated): `useState`/`useMemo` and `ReactMarkdown`'s rehype
//! pipeline — React; the swap rule and the "render again once loaded" latch
//! are below.

pub const MODULE: &str = "hooks/useMathPlugins.ts";

/// The plugin this hook instruments; every other entry passes through.
pub const MATH_PLUGIN_NAME: &str = "rehypeMath";
/// The option object the instrumented entry carries: `{ onLoaded: … }`.
pub const MATH_PLUGIN_OPTION_KEY: &str = "onLoaded";

/// One entry of a `rehypePlugins` list: a plugin with no options, a plugin
/// with options, or — the shape this hook produces — the math plugin carrying
/// `{ onLoaded }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RehypePlugin {
    /// `[rehypeMath, { onLoaded: … }]`.
    Math { instrumented: bool },
    /// Any other plugin, passed through untouched.
    Other(String),
}

/// Whether the entry is the math plugin that has to be instrumented: it is
/// `rehypeMath` and it has not been given the `onLoaded` option yet.
pub fn is_uninstrumented_math(plugin: &RehypePlugin) -> bool {
    matches!(plugin, RehypePlugin::Math { instrumented: false })
}

/// One pass of the `map`: `plugin === rehypeMath ? [rehypeMath, { onLoaded }] :
/// plugin`. When `loaded` is true the whole list is returned unchanged.
pub fn math_plugins_for(plugins: &[RehypePlugin], loaded: bool) -> Vec<RehypePlugin> {
    if loaded {
        return plugins.to_vec();
    }
    plugins
        .iter()
        .map(|plugin| {
            if is_uninstrumented_math(plugin) {
                RehypePlugin::Math { instrumented: true }
            } else {
                plugin.clone()
            }
        })
        .collect()
}

/// The `loaded` latch: `onLoaded` flips it once; a second call keeps it true
/// (React's `setLoaded(true)` is idempotent, so the second render's memo
/// already holds).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MathPluginsState {
    pub loaded: bool,
}

impl MathPluginsState {
    /// The `onLoaded` option's callback.
    pub fn on_loaded(&mut self) -> bool {
        let was = self.loaded;
        self.loaded = true;
        !was
    }

    /// The `plugins` argument handed to `ReactMarkdown`.
    pub fn plugins<'a>(&self, plugins: &'a [RehypePlugin]) -> Vec<RehypePlugin> {
        math_plugins_for(plugins, self.loaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(MATH_PLUGIN_NAME, "rehypeMath");
        assert_eq!(MATH_PLUGIN_OPTION_KEY, "onLoaded");
    }
}

#[cfg(test)]
mod use_math_plugins_extra_tests {
    use super::*;

    fn plugins() -> Vec<RehypePlugin> {
        vec![
            RehypePlugin::Other("rehypeRaw".into()),
            RehypePlugin::Math { instrumented: false },
        ]
    }

    #[test]
    fn before_loading_the_math_plugin_is_instrumented() {
        let list = plugins();
        assert!(is_uninstrumented_math(&list[1]));
        assert!(!is_uninstrumented_math(&list[0]));
        assert_eq!(
            math_plugins_for(&list, false),
            vec![
                RehypePlugin::Other("rehypeRaw".into()),
                RehypePlugin::Math { instrumented: true }
            ]
        );
    }

    #[test]
    fn after_loading_the_list_is_returned_as_it_came() {
        let list = plugins();
        assert_eq!(math_plugins_for(&list, true), list);
    }

    #[test]
    fn another_plugins_options_pass_through() {
        let list = vec![RehypePlugin::Other("rehypeKatex".into())];
        assert_eq!(math_plugins_for(&list, false), list);
    }

    #[test]
    fn markdown_without_math_still_renders_the_same_list() {
        let list = vec![RehypePlugin::Other("rehypeRaw".into())];
        let mut state = MathPluginsState::default();
        assert_eq!(state.plugins(&list), list);
        assert!(!state.loaded);
    }

    #[test]
    fn on_loaded_flips_the_latch_once() {
        let mut state = MathPluginsState::default();
        assert!(state.on_loaded());
        assert!(state.loaded);
        assert!(!state.on_loaded());
        // The memo now hands back the plain list.
        let list = plugins();
        assert_eq!(state.plugins(&list), list);
    }

    #[test]
    fn an_already_instrumented_entry_is_not_wrapped_again() {
        let list = vec![RehypePlugin::Math { instrumented: true }];
        assert_eq!(math_plugins_for(&list, false), list);
    }
}
