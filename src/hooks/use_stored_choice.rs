//! Translated from pi-web hooks/useStoredChoice.ts (state core).

#[derive(Clone, Debug)]
pub struct StoredChoice<T> {
    pub key: String,
    pub value: T,
    pub fallback: T,
}

impl<T: Clone> StoredChoice<T> {
    pub fn new(key: &str, fallback: T) -> Self {
        Self { key: key.to_string(), value: fallback.clone(), fallback }
    }

    pub fn set(&mut self, next: T) {
        self.value = next;
    }

    pub fn reset(&mut self) {
        self.value = self.fallback.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stored_choice_matches_source() {
        let mut choice = StoredChoice::new("k", "below");
        choice.set("tab");
        assert_eq!(choice.value, "tab");
        choice.reset();
        assert_eq!(choice.value, "below");
    }
}

pub fn stored_choice_on_storage(key:&str,event_key:Option<&str>,current:&str,next:&str)->Option<String>{
    if let Some(event_key)=event_key {
        if event_key!=key { return None; }
    }
    if next==current { None } else { Some(next.to_string()) }
}
pub fn stored_choice_set(current:&str,next:&str,save_ok:bool)->Option<(String,bool)>{
    if next==current { None } else { Some((next.to_string(),!save_ok)) }
}
pub fn stored_choice_resubscribe_value(unsaved:bool,current:&str,stored:&str)->String{
    if unsaved { current.to_string() } else { stored.to_string() }
}
#[cfg(test)]
mod use_stored_choice_extra_tests {
    use super::*;
    #[test]
    fn storage_event_rules() {
        assert_eq!(stored_choice_on_storage("k",Some("other"),"a","b"),None);
        assert_eq!(stored_choice_on_storage("k",None,"a","b"),Some("b".into()));
        assert_eq!(stored_choice_on_storage("k",Some("k"),"a","a"),None);
        assert_eq!(stored_choice_set("a","a",true),None);
        assert_eq!(stored_choice_set("a","b",false),Some(("b".into(),true)));
        assert_eq!(stored_choice_resubscribe_value(true,"page","old"),"page");
    }
}
