//! Translated from pi-web lib/mcp-config-values.ts (mcp core).

pub const WEB_PASSWORD_VARIABLE: &str = "PI_WEB_PASSWORD";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_values_matches_source() {
        assert_eq!(WEB_PASSWORD_VARIABLE, "PI_WEB_PASSWORD");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct McpResolvedConfigValue {
    pub kind: &'static str,
    pub name: Option<String>,
    pub value: String,
}
pub fn resolved_config_values(has_url:bool,env:&[(String,String)],headers:&[(String,String)],oauth_client_secret:Option<&str>)->Vec<McpResolvedConfigValue>{
    if !has_url {
        return env.iter().map(|(name,value)|McpResolvedConfigValue{kind:"env",name:Some(name.clone()),value:value.clone()}).collect();
    }
    let mut values:Vec<McpResolvedConfigValue>=headers.iter().map(|(name,value)|McpResolvedConfigValue{kind:"header",name:Some(name.clone()),value:value.clone()}).collect();
    if let Some(secret)=oauth_client_secret {
        values.push(McpResolvedConfigValue{kind:"oauth-client-secret",name:None,value:secret.to_string()});
    }
    values
}
pub fn value_references_web_password(value:&str,is_command:bool,env_var_names:&[&str])->bool{
    if is_command {
        value.to_uppercase().contains(WEB_PASSWORD_VARIABLE)
    } else {
        env_var_names.iter().any(|name|name.to_uppercase()==WEB_PASSWORD_VARIABLE)
    }
}
#[cfg(test)]
mod mcp_config_values_extra_tests {
    use super::*;
    #[test]
    fn stdio_env_vs_http_headers() {
        let env=vec![("A".into(),"1".into())];
        assert_eq!(resolved_config_values(false,&env,&[],None)[0].kind,"env");
        let headers=vec![("H".into(),"v".into())];
        let values=resolved_config_values(true,&[],&headers,Some("s"));
        assert_eq!(values.len(),2);
        assert_eq!(values[1].kind,"oauth-client-secret");
        assert!(value_references_web_password("echo $pi_web_password",true,&[]));
        assert!(value_references_web_password("${PI_WEB_PASSWORD}",false,&["PI_WEB_PASSWORD"]));
    }
}
