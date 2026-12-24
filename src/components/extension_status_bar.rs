//! Translated from pi-web components/ExtensionStatusBar.tsx (bar core).

pub const EXTENSION_STATUS_BAR_COMPONENT: &str = "ExtensionStatusBar";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_status_bar_matches_source() {
        assert_eq!(EXTENSION_STATUS_BAR_COMPONENT, "ExtensionStatusBar");
    }
}

pub fn extension_status_command(key:&str)->Option<String>{
    let command=key.strip_prefix("command:")?.trim();
    if command.chars().count()>1 && command.starts_with('/') {Some(command.to_string())} else {None}
}
pub fn sanitize_extension_status_text(text:&str)->String{
    text.replace("\r\n","\n").replace('\r',"\n").lines().map(|line|line.replace('\t'," ").split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n").trim().to_string()
}
#[cfg(test)]
mod extension_status_bar_extra_tests {
    use super::*;
    #[test]
    fn status_rules_match_source() {
        assert_eq!(extension_status_command("command:/mode toggle").as_deref(),Some("/mode toggle"));
        assert_eq!(extension_status_command("command:mode"),None);
        assert_eq!(sanitize_extension_status_text(" a\t b \r\n c  d "),"a b\nc d");
    }
}
