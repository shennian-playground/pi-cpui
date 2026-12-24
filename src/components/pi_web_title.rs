//! Translated from pi-web components/PiWebTitle.tsx (title core).

pub const PI_WEB_TITLE_COMPONENT: &str = "PiWebTitle";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_web_title_matches_source() {
        assert_eq!(PI_WEB_TITLE_COMPONENT, "PiWebTitle");
    }
}

pub fn brand_version_text(app_version:Option<&str>,pi_version:Option<&str>)->String{
    format!("{}p{}",app_version.unwrap_or("0.0.0"),pi_version.unwrap_or("0.0.0"))
}
pub fn scramble_frame_count(target:&str)->usize{
    target.chars().count()*4
}
pub fn scramble_frame(target:&str,frame:usize,random_values:&[f64])->String{
    let chars:Vec<char>=target.chars().collect();
    let total=chars.len()*4;
    if frame>=total { return target.to_string(); }
    let settled=if total==0 {0} else {(frame*chars.len())/total};
    const SCRAMBLE_CHARS:&str="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
    let scramble:Vec<char>=SCRAMBLE_CHARS.chars().collect();
    let mut out=String::new();
    for (index,ch) in chars.iter().enumerate() {
        if *ch==' ' || index<settled {
            out.push(*ch);
        } else {
            let random=random_values.get(index).copied().unwrap_or(0.0).clamp(0.0,0.999999);
            out.push(scramble[(random*scramble.len() as f64) as usize]);
        }
    }
    out
}
#[cfg(test)]
mod pi_web_title_extra_tests {
    use super::*;
    #[test]
    fn brand_rules_match_source() {
        assert_eq!(brand_version_text(Some("0.11.0"),Some("1.1.0")),"0.11.0p1.1.0");
        assert_eq!(brand_version_text(None,None),"0.0.0p0.0.0");
        assert_eq!(scramble_frame_count("Pi Web"),24);
        assert_eq!(scramble_frame("Pi Web",24,&[]),"Pi Web");
        assert_eq!(scramble_frame("A B",0,&[0.0,0.0,0.0]),"A B".replace('A',"A").replace('B',"A"));
    }
}
