//! Translated from pi-web app/api/html-preview/[token]/[...path]/route.ts (route core).

pub const ROUTE: &str = "app/api/html-preview/[token]/[...path]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum HtmlPreviewDecision { NotFound, InlineHtml, Stream }
pub fn html_preview_decision(grant_found:bool,file_resolved:bool,is_file:bool,content_type:&str,size:usize)->HtmlPreviewDecision{
    if !grant_found || !file_resolved || !is_file { return HtmlPreviewDecision::NotFound; }
    if content_type=="text/html" && size<=10485760 { return HtmlPreviewDecision::InlineHtml; }
    HtmlPreviewDecision::Stream
}
#[cfg(test)]
mod api_html_preview_extra_tests {
    use super::*;
    #[test]
    fn decision_order_matches_source() {
        assert_eq!(html_preview_decision(false,true,true,"text/html",1),HtmlPreviewDecision::NotFound);
        assert_eq!(html_preview_decision(true,true,true,"text/html",10485760),HtmlPreviewDecision::InlineHtml);
        assert_eq!(html_preview_decision(true,true,true,"text/html",10485761),HtmlPreviewDecision::Stream);
    }
}
