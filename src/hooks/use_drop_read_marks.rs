//! Translated from pi-web hooks/useDropReadMarks.ts (marks core).

pub const DROP_READ_MARKS_HOOK: &str = "useDropReadMarks";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drop_read_marks_matches_source() {
        assert_eq!(DROP_READ_MARKS_HOOK, "useDropReadMarks");
    }
}

pub fn without_read_marks(marks:&[(String,i64)],read_at:Option<&[(String,i64)]>)->Vec<(String,i64)>{
    let Some(read_at)=read_at else { return marks.to_vec() };
    marks.iter().filter(|(id,marked_at)|{
        match read_at.iter().find(|(read_id,_)|read_id==id) {
            Some((_,read_time))=>marked_at>read_time,
            None=>true,
        }
    }).cloned().collect()
}
#[cfg(test)]
mod use_drop_read_marks_extra_tests {
    use super::*;
    #[test]
    fn covered_marks_drop() {
        let marks=vec![("a".to_string(),10),("b".to_string(),20)];
        let reads=vec![("a".to_string(),10),("b".to_string(),15)];
        assert_eq!(without_read_marks(&marks,Some(&reads)),vec![("b".to_string(),20)]);
        assert_eq!(without_read_marks(&marks,None),marks);
    }
}
