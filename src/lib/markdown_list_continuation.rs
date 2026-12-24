//! Translated from pi-web lib/markdown-list-continuation.ts (list core).

pub const MAX_ORDERED_DIGITS: usize = 9;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_list_matches_source() {
        assert_eq!(MAX_ORDERED_DIGITS, 9);
    }
}

pub fn next_list_item_prefix(line:&str)->Option<String>{
    let indent_len=line.len()-line.trim_start_matches([' ','\t']).len();
    let indent=&line[..indent_len];
    let rest=&line[indent_len..];
    if rest.starts_with("---") || rest.starts_with("***") || rest.starts_with("___") {
        return None;
    }
    if let Some(marker)=rest.chars().next().filter(|ch|matches!(ch,'-'|'*'|'+')) {
        let after=&rest[marker.len_utf8()..];
        if !after.starts_with([' ','\t']) { return None; }
        let spacing_len=after.len()-after.trim_start_matches([' ','\t']).len();
        let spacing=&after[..spacing_len];
        let task=after[spacing_len..].starts_with("[ ]") || after[spacing_len..].starts_with("[x]") || after[spacing_len..].starts_with("[X]");
        return Some(format!("{indent}{marker}{spacing}{}",if task {"[ ] "} else {""}));
    }
    let digit_len=rest.chars().take_while(|ch|ch.is_ascii_digit()).map(|ch|ch.len_utf8()).sum::<usize>();
    if digit_len==0 || digit_len>9 { return None; }
    let number=&rest[..digit_len];
    let after_number=&rest[digit_len..];
    let delimiter=after_number.chars().next()?;
    if !matches!(delimiter,'.'|')'|'、') { return None; }
    if delimiter=='、' && digit_len>3 { return None; }
    let after=&after_number[delimiter.len_utf8()..];
    if delimiter!='、' && !after.starts_with([' ','\t']) { return None; }
    let spacing_len=after.len()-after.trim_start_matches([' ','\t']).len();
    let spacing=&after[..spacing_len];
    let task=after[spacing_len..].starts_with("[ ]") || after[spacing_len..].starts_with("[x]") || after[spacing_len..].starts_with("[X]");
    let next=number.parse::<u64>().ok()?+1;
    Some(format!("{indent}{:0width$}{delimiter}{spacing}{}",next,if task {"[ ] "} else {""},width=number.len()))
}
#[cfg(test)]
mod markdown_list_continuation_extra_tests {
    use super::*;
    #[test]
    fn continuation_rules_match_source() {
        assert_eq!(next_list_item_prefix("- item").as_deref(),Some("- "));
        assert_eq!(next_list_item_prefix("  - [x] done").as_deref(),Some("  - [ ] "));
        assert_eq!(next_list_item_prefix("09. item").as_deref(),Some("10. "));
        assert_eq!(next_list_item_prefix("2、item").as_deref(),Some("3、"));
        assert_eq!(next_list_item_prefix("---"),None);
    }
}
