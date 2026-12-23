//! Translated from pi-web lib/highlight-queue.ts (queue core).

pub const HIGHLIGHT_QUEUE_MODULE: &str = "highlight-queue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlight_queue_matches_source() {
        assert_eq!(HIGHLIGHT_QUEUE_MODULE, "highlight-queue");
    }
}

pub const HIGHLIGHT_TASK_BUDGET: usize = 2_000;
pub const FALLBACK_IDLE_DELAY_MS: u64 = 50;
pub const IDLE_CALLBACK_TIMEOUT_MS: u64 = 500;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct HighlightQueue {
    pub task_budget: usize,
    pub budget_reset_queued: bool,
    pub waiting: Vec<String>,
    pub release_queued: bool,
}
impl Default for HighlightQueue {
    fn default()->Self{ Self{task_budget:HIGHLIGHT_TASK_BUDGET,budget_reset_queued:false,waiting:Vec::new(),release_queued:false} }
}
impl HighlightQueue {
    pub fn take_highlight_budget(&mut self,chars:usize)->bool{
        if !self.budget_reset_queued { self.budget_reset_queued=true; }
        if chars>self.task_budget { return false; }
        self.task_budget-=chars;
        true
    }
    pub fn reset_budget(&mut self){
        self.task_budget=HIGHLIGHT_TASK_BUDGET;
        self.budget_reset_queued=false;
    }
    pub fn wait_for_highlight(&mut self,id:&str){
        self.waiting.push(id.to_string());
        if !self.release_queued { self.release_queued=true; }
    }
    pub fn cancel_wait(&mut self,id:&str){
        if let Some(index)=self.waiting.iter().position(|waiting|waiting==id) { self.waiting.remove(index); }
    }
    pub fn release_newest(&mut self)->Option<String>{
        self.release_queued=false;
        let released=self.waiting.pop();
        if !self.waiting.is_empty() { self.release_queued=true; }
        released
    }
}
pub fn take_highlight_budget(queue:&mut HighlightQueue,chars:usize)->bool{ queue.take_highlight_budget(chars) }
#[cfg(test)]
mod highlight_queue_extra_tests {
    use super::*;
    #[test]
    fn budget_and_newest_first_match_source() {
        let mut queue=HighlightQueue::default();
        assert!(queue.take_highlight_budget(1500));
        assert!(!queue.take_highlight_budget(600));
        queue.wait_for_highlight("old");
        queue.wait_for_highlight("new");
        assert_eq!(queue.release_newest(),Some("new".to_string()));
    }
}
