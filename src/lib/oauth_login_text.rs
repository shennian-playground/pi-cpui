//! Translated from pi-web `lib/oauth-login-text.ts`: the English text pi's built-in sign-ins show
//! (prompts, choices, notices, progress, link labels) and the message each reads as in Pi Web. pi has
//! no translations of its own: text matched here is shown in the user's locale, anything else (an
//! extension provider's, or a line pi reworded) as pi sent it. `{name}` stands for a part pi fills in;
//! it matches any text and is passed to the message under the same name.

use crate::lib::lib_i18n_types::{MessageKey, Translate, TranslationParams};

pub const MODULE: &str = "lib/oauth-login-text.ts";

/// `OAUTH_LOGIN_TEXT`: each line pi sends and the message key it reads as. `{name}` marks a part pi
/// fills in.
pub const OAUTH_LOGIN_TEXT: [(&str, MessageKey); 24] = [
    // Choices of a sign-in method
    (
        "Select {provider} login method:",
        "models.oauthText.selectMethod",
    ),
    ("Sign in to {provider}:", "models.oauthText.signInTo"),
    ("Browser login (default)", "models.oauthText.browserLogin"),
    (
        "Copy code login (headless)",
        "models.oauthText.copyCodeLogin",
    ),
    (
        "Device code login (headless)",
        "models.oauthText.deviceCodeLogin",
    ),
    (
        "Sign in with browser (recommended)",
        "models.oauthText.browserSignIn",
    ),
    (
        "Sign in with device code (when signing in from another device)",
        "models.oauthText.deviceCodeSignIn",
    ),
    // What to paste
    (
        "Complete login in your browser, or paste the authorization code / redirect URL here:",
        "models.oauthText.pasteCodeOrRedirect",
    ),
    (
        "Complete sign-in in your browser, or paste the authorization code / redirect URL here:",
        "models.oauthText.pasteCodeOrRedirect",
    ),
    (
        "Complete login in your browser, or paste the final redirect URL here:",
        "models.oauthText.pasteRedirect",
    ),
    (
        "Paste the code Anthropic shows after you sign in:",
        "models.oauthText.pasteAnthropicCode",
    ),
    (
        "Continue with Google in your browser. If the browser is on another machine, paste the final URL from its address bar here:",
        "models.oauthText.pasteGoogleRedirect",
    ),
    (
        "Continue in your browser. If the browser is on another machine, paste the final address from its address bar here:",
        "models.oauthText.pasteFinalAddress",
    ),
    (
        "Paste the authorization code",
        "models.oauthText.pasteCode",
    ),
    (
        "GitHub Enterprise URL/domain (blank for github.com)",
        "models.oauthText.githubEnterprise",
    ),
    // Notices
    (
        "Requests on the Google AI Ultra plan follow Google's Unpaid Services terms: Google may log and review prompts and responses.",
        "models.oauthText.googleUnpaidTerms",
    ),
    (
        "Unpaid Services terms",
        "models.oauthText.googleUnpaidTermsLink",
    ),
    // Progress
    (
        "Listening for {provider} OAuth callback on {url}",
        "models.oauthText.listening",
    ),
    (
        "Listening for OAuth callback on {url}",
        "models.oauthText.listening",
    ),
    (
        "Exchanging authorization code for tokens...",
        "models.oauthText.exchangingTokens",
    ),
    (
        "Exchanging authorization code for an API key...",
        "models.oauthText.exchangingApiKey",
    ),
    ("Finishing sign-in...", "models.oauthText.finishing"),
    ("Enabling models...", "models.oauthText.enablingModels"),
    (
        "Enabling Meta Model API access...",
        "models.oauthText.enablingMeta",
    ),
];

/// The translations a match is rendered with: `t(key, params)`, i.e. `Translate` of
/// `lib/i18n/types.ts` (`lib_i18n_types::Translate`), whose params are the `{name}` parts pi filled
/// in. The source always passes an object, empty for a line without parts, so `Some(&params)`.

/// One piece of a line: either text pi sends verbatim or a part pi fills in (`PARAM`, `{name}`).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Text(String),
    Param(String),
}

/// `PARAM`: `/\{(\w+)\}/g`, as a scanner. A `{` that is not followed by `\w+}` is literal text.
fn pieces(pi: &str) -> Vec<Piece> {
    let characters: Vec<char> = pi.chars().collect();
    let mut pieces = Vec::new();
    let mut text = String::new();
    let mut index = 0;
    while index < characters.len() {
        if characters[index] == '{' {
            let mut end = index + 1;
            while end < characters.len()
                && (characters[end].is_alphanumeric() || characters[end] == '_')
            {
                end += 1;
            }
            if end > index + 1 && end < characters.len() && characters[end] == '}' {
                if !text.is_empty() {
                    pieces.push(Piece::Text(std::mem::take(&mut text)));
                }
                pieces.push(Piece::Param(
                    characters[index + 1..end].iter().collect::<String>(),
                ));
                index = end + 1;
                continue;
            }
        }
        text.push(characters[index]);
        index += 1;
    }
    if !text.is_empty() {
        pieces.push(Piece::Text(text));
    }
    pieces
}

/// The text of a line with its parts left out, used only to keep the tests honest.
pub fn line_text_without_params(pi: &str) -> String {
    pieces(pi)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => text,
            Piece::Param(_) => String::new(),
        })
        .collect()
}

/// One line as a whole-text pattern: its literal pieces in order and, for each, the text `(.+?)`
/// matched. `(.+?)` is at least one character (a newline included, the `s` flag), so a match is
/// found by trying the shortest one that lets the rest of the line match.
fn match_pieces(
    pieces: &[Piece],
    text: &[char],
    piece_index: usize,
    position: usize,
    params: &mut Vec<(String, String)>,
) -> bool {
    if piece_index == pieces.len() {
        return position == text.len();
    }
    match &pieces[piece_index] {
        Piece::Text(literal) => {
            let literal: Vec<char> = literal.chars().collect();
            if position + literal.len() > text.len()
                || text[position..position + literal.len()] != literal[..]
            {
                return false;
            }
            match_pieces(
                pieces,
                text,
                piece_index + 1,
                position + literal.len(),
                params,
            )
        }
        Piece::Param(name) => {
            for end in position + 1..=text.len() {
                params.push((name.clone(), text[position..end].iter().collect::<String>()));
                if match_pieces(pieces, text, piece_index + 1, end, params) {
                    return true;
                }
                params.pop();
            }
            false
        }
    }
}

/// The params of `pi`'s pattern in `text`, or `None` when the line does not match whole.
pub fn match_line(pi: &str, text: &str) -> Option<Vec<(String, String)>> {
    let pieces = pieces(pi);
    let characters: Vec<char> = text.chars().collect();
    let mut params = Vec::new();
    if match_pieces(&pieces, &characters, 0, 0, &mut params) {
        Some(params)
    } else {
        None
    }
}

/// A line pi's sign-in sent, in the user's locale when Pi Web knows it, else as sent.
pub fn localize_oauth_text(text: &str, t: &Translate<'_>) -> String {
    for (pi, key) in OAUTH_LOGIN_TEXT {
        if let Some(params) = match_line(pi, text) {
            let params: TranslationParams = params.into_iter().collect();
            return t(key, Some(&params));
        }
    }
    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `Translate` that renders `key(params)`, so a test can see what was passed. A
    /// `TranslationParams` is a map, so the parts are sorted before they are joined.
    fn render(key: MessageKey, params: Option<&TranslationParams>) -> String {
        let mut params: Vec<String> = params
            .map(|params| {
                params
                    .iter()
                    .map(|(name, value)| format!("{name}={value}"))
                    .collect()
            })
            .unwrap_or_default();
        params.sort();
        if params.is_empty() {
            key.to_string()
        } else {
            format!("{key}({})", params.join(","))
        }
    }

    fn t(key: MessageKey, params: Option<&TranslationParams>) -> String {
        render(key, params)
    }

    #[test]
    fn a_line_pi_sends_is_shown_in_the_users_locale() {
        assert_eq!(
            localize_oauth_text("Select GitHub login method:", &t),
            "models.oauthText.selectMethod(provider=GitHub)"
        );
        assert_eq!(
            localize_oauth_text("Sign in to Anthropic:", &t),
            "models.oauthText.signInTo(provider=Anthropic)"
        );
        assert_eq!(
            localize_oauth_text("Browser login (default)", &t),
            "models.oauthText.browserLogin"
        );
        assert_eq!(
            localize_oauth_text("Finishing sign-in...", &t),
            "models.oauthText.finishing"
        );
    }

    #[test]
    fn a_line_with_two_parts_passes_both() {
        assert_eq!(
            localize_oauth_text(
                "Listening for GitHub OAuth callback on http://127.0.0.1:54545/",
                &t
            ),
            "models.oauthText.listening(provider=GitHub,url=http://127.0.0.1:54545/)"
        );
        // The line without a provider is a line of its own.
        assert_eq!(
            localize_oauth_text("Listening for OAuth callback on http://localhost:1455/", &t),
            "models.oauthText.listening(url=http://localhost:1455/)"
        );
    }

    #[test]
    fn a_part_matches_any_text_but_not_nothing() {
        assert_eq!(
            match_line("Select {provider} login method:", "Select  login method:"),
            None,
            "(.+?) is at least one character"
        );
        assert_eq!(
            match_line(
                "Select {provider} login method:",
                "Select a b login method:"
            ),
            Some(vec![("provider".to_string(), "a b".to_string())]),
            "the shortest part that lets the line match, newlines included"
        );
    }

    #[test]
    fn a_line_pi_reworded_is_shown_as_sent() {
        assert_eq!(
            localize_oauth_text("Select GitHub sign-in method:", &t),
            "Select GitHub sign-in method:"
        );
        // Whole text only.
        assert_eq!(
            localize_oauth_text("Browser login (default) now", &t),
            "Browser login (default) now"
        );
        assert_eq!(localize_oauth_text("", &t), "");
    }

    #[test]
    fn both_wordings_of_the_paste_prompt_read_the_same() {
        for text in [
            "Complete login in your browser, or paste the authorization code / redirect URL here:",
            "Complete sign-in in your browser, or paste the authorization code / redirect URL here:",
        ] {
            assert_eq!(
                localize_oauth_text(text, &t),
                "models.oauthText.pasteCodeOrRedirect"
            );
        }
    }

    #[test]
    fn a_brace_that_does_not_name_a_part_is_text() {
        assert_eq!(
            pieces("a {b} c"),
            vec![
                Piece::Text("a ".to_string()),
                Piece::Param("b".to_string()),
                Piece::Text(" c".to_string()),
            ]
        );
        assert_eq!(pieces("a { b"), vec![Piece::Text("a { b".to_string())]);
        assert_eq!(pieces("a {} b"), vec![Piece::Text("a {} b".to_string())]);
        assert_eq!(
            line_text_without_params("Sign in to {provider}:"),
            "Sign in to :"
        );
    }

    #[test]
    fn every_line_names_the_parts_it_fills_in() {
        let mut keys: Vec<&str> = OAUTH_LOGIN_TEXT.iter().map(|(_, key)| *key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(OAUTH_LOGIN_TEXT.len(), 24);
        assert_eq!(keys.len(), 22, "two wordings share a key");
        for (pi, key) in OAUTH_LOGIN_TEXT {
            assert!(key.starts_with("models.oauthText."), "{key}");
            // `lib/oauth-login-text.test.mjs` checks each line is still in pi's source.
            assert!(!pi.is_empty());
        }
    }
}

#[cfg(test)]
mod oauth_login_text_depth_tests {
    //! `OAUTH_LOGIN_TEXT`'s key for every line pi sends, and the params `localizeOAuthText()` passes
    //! under the names the line names them, from `oauth-login-text.ts`.
    use super::*;

    fn render(key: MessageKey, params: Option<&TranslationParams>) -> String {
        match params {
            Some(params) if !params.is_empty() => {
                let mut parts: Vec<String> = params
                    .iter()
                    .map(|(name, value)| format!("{name}={value}"))
                    .collect();
                parts.sort();
                format!("{key}[{}]", parts.join(","))
            }
            _ => key.to_string(),
        }
    }

    #[test]
    fn every_line_reads_as_its_message_key() {
        // The source's `{ pi, key }` table, in order.
        let keys: Vec<MessageKey> = OAUTH_LOGIN_TEXT.iter().map(|(_, key)| *key).collect();
        assert_eq!(
            keys,
            vec![
                "models.oauthText.selectMethod",
                "models.oauthText.signInTo",
                "models.oauthText.browserLogin",
                "models.oauthText.copyCodeLogin",
                "models.oauthText.deviceCodeLogin",
                "models.oauthText.browserSignIn",
                "models.oauthText.deviceCodeSignIn",
                "models.oauthText.pasteCodeOrRedirect",
                "models.oauthText.pasteCodeOrRedirect",
                "models.oauthText.pasteRedirect",
                "models.oauthText.pasteAnthropicCode",
                "models.oauthText.pasteGoogleRedirect",
                "models.oauthText.pasteFinalAddress",
                "models.oauthText.pasteCode",
                "models.oauthText.githubEnterprise",
                "models.oauthText.googleUnpaidTerms",
                "models.oauthText.googleUnpaidTermsLink",
                "models.oauthText.listening",
                "models.oauthText.listening",
                "models.oauthText.exchangingTokens",
                "models.oauthText.exchangingApiKey",
                "models.oauthText.finishing",
                "models.oauthText.enablingModels",
                "models.oauthText.enablingMeta",
            ]
        );
    }

    #[test]
    fn a_part_is_passed_under_the_name_the_line_gives_it() {
        // `{provider}` and `{url}` reach `t()` under the same names.
        assert_eq!(
            localize_oauth_text(
                "Listening for GitHub OAuth callback on http://localhost:1455/",
                &render
            ),
            "models.oauthText.listening[provider=GitHub,url=http://localhost:1455/]"
        );
        assert_eq!(
            localize_oauth_text("Select GitHub login method:", &render),
            "models.oauthText.selectMethod[provider=GitHub]"
        );
        // A line without a part passes an empty object.
        assert_eq!(
            localize_oauth_text("Enabling models...", &render),
            "models.oauthText.enablingModels"
        );
    }

    #[test]
    fn a_line_pi_reworded_or_an_extensions_is_shown_as_sent() {
        assert_eq!(
            localize_oauth_text("Sign in to Anthropic now:", &render),
            "models.oauthText.signInTo[provider=Anthropic now]"
        );
        assert_eq!(
            localize_oauth_text("Select login method:", &render),
            "Select login method:",
            "(.+?) is at least one character"
        );
        assert_eq!(
            localize_oauth_text("Listening for  OAuth callback on x", &render),
            "Listening for  OAuth callback on x"
        );
    }

    #[test]
    fn the_patterns_escape_regex_syntax_and_match_whole_text() {
        // `escapeRegExp()`: `(`, `)`, `.` and `-` are literal, so this line matches itself only.
        assert_eq!(
            localize_oauth_text("Browser login (default)", &render),
            "models.oauthText.browserLogin"
        );
        assert_eq!(
            localize_oauth_text("Browser login default", &render),
            "Browser login default",
            "the parentheses are literal"
        );
        assert_eq!(
            localize_oauth_text("Paste the code Anthropic shows after you sign in:", &render),
            "models.oauthText.pasteAnthropicCode"
        );
    }
}
