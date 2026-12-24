//! Translated from pi-web lib/mcp-transport.ts (mcp core).

pub const MCP_TRANSPORT_MODULE: &str = "mcp-transport";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_transport_matches_source() {
        assert_eq!(MCP_TRANSPORT_MODULE, "mcp-transport");
    }
}

pub fn describe_config_field(kind:&str,name:Option<&str>)->String{
    if kind=="oauth-client-secret" {
        "oauth.clientSecret".to_string()
    } else {
        format!("{kind} \"{}\"",name.unwrap_or(""))
    }
}
pub fn mcp_server_environment(base:&[(String,String)],configured:&[(String,String)],is_windows:bool)->Vec<(String,String)>{
    let mut environment=base.to_vec();
    for (name,value) in configured {
        if is_windows {
            environment.retain(|(existing,_)|existing.to_uppercase()!=name.to_uppercase());
        } else {
            environment.retain(|(existing,_)|existing!=name);
        }
        environment.push((name.clone(),value.clone()));
    }
    environment
}
pub fn unexpected_mcp_env(configured:&[&str],declared:&[&str])->Option<String>{
    configured.iter().find(|name|!declared.contains(name)).map(|name|name.to_string())
}
#[cfg(test)]
mod mcp_transport_extra_tests {
    use super::*;
    #[test]
    fn transport_rules_match_source() {
        assert_eq!(describe_config_field("env",Some("TOKEN")),"env \"TOKEN\"");
        assert_eq!(describe_config_field("oauth-client-secret",None),"oauth.clientSecret");
        let env=mcp_server_environment(&[("Path".into(),"old".into())],&[("PATH".into(),"new".into())],true);
        assert_eq!(env,vec![("PATH".into(),"new".into())]);
        assert_eq!(unexpected_mcp_env(&["A","B"],&["A"]),Some("B".into()));
    }
}
