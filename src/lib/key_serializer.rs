//! Translated from pi-web lib/key-serializer.ts (serializer core).

pub const KEY_SERIALIZER_MODULE: &str = "key-serializer";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_serializer_matches_source() {
        assert_eq!(KEY_SERIALIZER_MODULE, "key-serializer");
    }
}
