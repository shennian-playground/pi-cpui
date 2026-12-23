//! Translated from pi-web lib/tool-output-delta.ts (delta core).

#[derive(Clone, Debug, PartialEq)]
pub struct ToolOutputDelta {
    pub start: usize,
    pub end: usize,
    pub append: String,
}

const PROBE_CHARS: usize = 256;
const MAX_PROBES: usize = 16;

fn common_length(previous: &[char], start: usize, next: &[char]) -> usize {
    let limit = (previous.len() - start).min(next.len());
    let mut length = 0;
    while length < limit && previous[start + length] == next[length] {
        length += 1;
    }
    length
}

pub fn tool_output_delta(previous: &str, next: &str) -> Option<ToolOutputDelta> {
    let prev: Vec<char> = previous.chars().collect();
    let nxt: Vec<char> = next.chars().collect();
    let probe: String = nxt.iter().take(PROBE_CHARS).collect();
    let mut start = 0usize;
    let mut length = common_length(&prev, 0, &nxt);
    let mut at = 0usize;
    for _ in 0..MAX_PROBES {
        if start + length >= prev.len() {
            break;
        }
        let haystack: String = prev[at + 1..].iter().collect();
        match haystack.find(&probe) {
            None => break,
            Some(found_at) => {
                at = at + 1 + haystack[..found_at].chars().count();
                let found = common_length(&prev, at, &nxt);
                if found > length {
                    start = at;
                    length = found;
                }
            }
        }
    }
    if length * 2 > nxt.len() {
        Some(ToolOutputDelta {
            start,
            end: start + length,
            append: nxt[length..].iter().collect(),
        })
    } else {
        None
    }
}

pub fn apply_delta(previous: &str, delta: &ToolOutputDelta) -> String {
    let prev: Vec<char> = previous.chars().collect();
    let kept: String = prev[delta.start..delta.end].iter().collect();
    kept + &delta.append
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_matches_source() {
        let prev = "line one\nline two\n";
        let next = "line one\nline two\nline three\n";
        let delta = tool_output_delta(prev, next).unwrap();
        assert_eq!(apply_delta(prev, &delta), next);
        assert!(tool_output_delta("abc", "xyz completely different").is_none());
    }
}
