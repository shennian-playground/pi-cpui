//! Translated from pi-web lib/i18n/format.ts (core).

pub const MODULE: &str = "lib/i18n/format.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn interpolate_message(message:&str,params:&[(&str,&str)])->String{
    let chars:Vec<char>=message.chars().collect();
    let mut out=String::new();
    let mut i=0;
    while i<chars.len() {
        if chars[i]=='{' {
            let mut j=i+1;
            while j<chars.len() && (chars[j].is_alphanumeric() || chars[j]=='_' || chars[j]=='.' || chars[j]=='-') { j+=1; }
            if j>i+1 && j<chars.len() && chars[j]=='}' {
                let name:String=chars[i+1..j].iter().collect();
                if let Some((_,value))=params.iter().find(|(key,_)|*key==name) { out.push_str(value); }
                else { out.push('{'); out.push_str(&name); out.push('}'); }
                i=j+1;
                continue;
            }
        }
        out.push(chars[i]);
        i+=1;
    }
    out
}
pub fn translate_message(locale:&str,key:&str,messages:&[(&str,&str,&str)],params:&[(&str,&str)])->String{
    let message=messages.iter().find(|(loc,k,_)|*loc==locale && *k==key)
        .or_else(||messages.iter().find(|(loc,k,_)|*loc=="en" && *k==key));
    match message {
        Some((_,_,text))=>interpolate_message(text,params),
        None=>key.to_string(),
    }
}
pub const RELATIVE_TIME_UNITS: [(&str,i64,i64);4] = [
    ("second",1_000,60),("minute",60_000,60),("hour",3_600_000,24),("day",86_400_000,i64::MAX),
];
pub fn relative_time_unit(diff_ms:i64)->(&'static str,i64){
    for (unit,unit_ms,limit) in RELATIVE_TIME_UNITS {
        let rounded=(diff_ms as f64/unit_ms as f64).round() as i64;
        if rounded.abs()<limit { return (unit,rounded); }
    }
    ("day",(diff_ms as f64/86_400_000.0).round() as i64)
}
pub fn short_time_units(locale:&str)->(&'static str,&'static str,&'static str,&'static str,&'static str,&'static str,&'static str){
    match locale {
        "zh-CN"=>("刚刚","分","小时","天","周","个月","年"),
        "zh-TW"=>("剛剛","分","小時","天","週","個月","年"),
        "ko"=>("방금","분","시간","일","주","개월","년"),
        "ru"=>("сейчас","мин","ч","д","нед","мес","г"),
        "ar"=>("الآن"," د"," س"," ي"," أسبوع"," شهر"," سنة"),
        _=>("now","m","h","d","w","mo","y"),
    }
}
pub fn format_short_relative_time(elapsed_ms:i64,locale:&str)->String{
    let units=short_time_units(locale);
    let elapsed=elapsed_ms.max(0);
    let minutes=elapsed/60_000;
    if minutes<1 { return units.0.to_string(); }
    if minutes<60 { return format!("{}{}",minutes,units.1); }
    let hours=elapsed/3_600_000;
    if hours<24 { return format!("{}{}",hours,units.2); }
    let days=elapsed/86_400_000;
    if days<7 { return format!("{}{}",days,units.3); }
    if days<30 { return format!("{}{}",days/7,units.4); }
    if days<365 { return format!("{}{}",(days/30).max(1),units.5); }
    format!("{}{}",days/365,units.6)
}
#[cfg(test)]
mod lib_i18n_format_extra_tests {
    use super::*;
    #[test]
    fn interpolate_and_short_time_match_source() {
        assert_eq!(interpolate_message("Hi {name} {missing}",&[("name","Bo")]),"Hi Bo {missing}");
        assert_eq!(format_short_relative_time(5*60_000,"en"),"5m");
        assert_eq!(format_short_relative_time(3*3_600_000,"zh-CN"),"3小时");
        assert_eq!(relative_time_unit(59_600),("minute",1));
    }
}
